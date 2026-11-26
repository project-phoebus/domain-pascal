#!/usr/bin/env python3
"""fppsurvey.py - the floating point interpreter's calls in an Apollo COFF binary.

    tools/fppsurvey.py [--source DIR] BINARY [ROUTINE...]

Disassembles the routines of an Apollo m68k COFF executable (an SR10.2
/com program) that call the Pascal run time's floating point interpreter
(fpp_$, fpp_$esla, fpp_$eslv, fpp_$eslc), or the ROUTINEs named, with the
operation words after each call decoded by ../source's table
(evidence/lib/syslib/fpp_ops.tsv) and the disassembly resumed after them.
A call is `jsr (slot).l` through the transfer vector .aptv, or `movea.l
(cell,A5),A0; jsr (A0)` through a unit's .rwdi cell (db, prf).  The
routine names, the .aptv and the cells come from ../source's
domain_os/tools/coff_compare.py (read only).  codegen-patterns 8.9; bead
domain-pascal-m1i5.
"""
import argparse
import bisect
import os
import re
import struct
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENTRY_INLINE = {'fpp_$': 0, 'fpp_$eslv': 0, 'fpp_$esla': 0, 'fpp_$eslc': 4}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--source', default=os.path.join(ROOT, '..', 'source'))
    ap.add_argument('binary')
    ap.add_argument('routines', nargs='*')
    a = ap.parse_args()
    sys.path.insert(0, os.path.join(a.source, 'domain_os', 'tools'))
    import coff_compare as cc
    from coff_dis import hexindex

    ops = {}
    tsv = os.path.join(a.source, 'evidence', 'lib', 'syslib', 'fpp_ops.tsv')
    for line in open(tsv).read().splitlines()[1:]:
        op, _, _, name, _, ib, _, cont, _, _ = line.split('\t')
        ops.setdefault(int(op, 16), (name, int(ib), cont))

    coff = cc.Coff(a.binary)
    img = cc.CoffImage(coff)
    units = coff.units()
    routines = sorted((st, ln, nm, u['source']) for u in units for nm, _, st, ln in u['blocks'])
    a5_of = {st: u['a5'] for u in units for _, _, st, _ in u['blocks']}
    cells = {c: s.lower() for c, s in coff.cells().items() if s.lower() in ENTRY_INLINE}
    starts = [r[0] for r in routines]
    names = {}
    for st, _, nm, _ in routines:
        names.setdefault(st, nm)
    slots = {}
    for va, sym, _ in coff.relocations('.aptv'):
        if sym:
            names.setdefault(va - 2, sym)
            if sym.lower() in ENTRY_INLINE:
                slots[va - 2] = sym.lower()

    def objdump(lo, hi):
        with tempfile.NamedTemporaryFile(suffix='.bin') as f:
            f.write(img.read(lo, hi - lo))
            f.flush()
            out = subprocess.run(['m68k-elf-objdump', '-D', '-b', 'binary', '-m', 'm68k:68010',
                                  '--adjust-vma=0x%x' % lo, f.name],
                                 capture_output=True, text=True).stdout
        for line in out.splitlines():
            m = re.match(r'\s*([0-9a-f]+):\t([0-9a-f ]+)\t(.*)', line)
            if m:
                yield int(m.group(1), 16), len(m.group(2).split()) * 2, hexindex(m.group(3))

    def words(t, entry):
        """Print the words after a call at t; the address after them."""
        if ENTRY_INLINE[entry]:
            print('%06x:     .long 0x%s  (fpp_$eslc inline)' % (t, img.read(t, 4).hex()))
            t += 4
        for _ in range(80):
            op = int.from_bytes(img.read(t, 2), 'big')
            if op not in ops:
                print('%06x:     ?0x%04x' % (t, op))
                return t + 2
            name, ib, cont = ops[op]
            s = '%06x:     fpp %-14s' % (t, name)
            if ib:
                s += ' 0x' + img.read(t + 2, ib).hex()
            print(s)
            t += 2 + ib
            if cont in ('ret', 'pop'):
                break
        return t

    def dis(start, end):
        a5 = a5_of.get(start) or 0
        at = start
        while at < end:
            resume, cell = None, None
            for addr, n, ins in objdump(at, end):
                t = re.search(r'(jsr|jmp|bsr\w*|pea|lea)\s.*?0x([0-9a-f]+)', ins)
                tgt = int(t.group(2), 16) if t else None
                print('%06x: %s%s' % (addr, ins, '    ; ' + names[tgt] if tgt in names else ''))
                cm = re.match(r'moveal %a5@\((-?\d+)\),%a0', ins)
                if cm and a5 + int(cm.group(1)) in cells:
                    cell = cells[a5 + int(cm.group(1))]
                    print('        ; cell ' + cell)
                    continue
                entry = None
                if ins.startswith('jsr %a0@') and cell:
                    entry = cell
                elif ins.startswith('jsr') and tgt in slots:
                    entry = slots[tgt]
                cell = None
                if entry:
                    resume = words(addr + n, entry)
                    break
            if resume is None:
                return
            at = resume

    for st, _, nm, src in routines:
        sec = coff.code_section_at(st)
        j = bisect.bisect_right(starts, st)
        end = starts[j] if j < len(starts) and starts[j] < sec[1] + sec[2] else sec[1] + sec[2]
        if a.routines:
            if nm not in a.routines:
                continue
        else:
            code = img.read(st, end - st)
            a5 = a5_of.get(st) or 0
            hit = any(b'\x20\x6d' + struct.pack('>h', c - a5) in code
                      for c in cells if -32768 <= c - a5 < 32768)
            hit |= any(b'\x4e\xb9' + struct.pack('>I', s) in code for s in slots)
            if not hit:
                continue
        print('==== %s 0x%x..0x%x (%s)' % (nm, st, end, src))
        dis(st, end)


if __name__ == '__main__':
    main()
