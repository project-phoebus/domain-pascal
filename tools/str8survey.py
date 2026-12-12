#!/usr/bin/env python3
"""str8survey.py - string constants stored into whole 8-byte arrays of char.

Scans every COFF binary in SR10.2's /com and /lib for:

  IMM    two `move.l #imm` stores of printable text at adjacent
         displacements from one register (an 8-byte array by immediates);
  BLANK  the same with both longwords blanks;
  CELL8  exactly two `move.l (Am)+,(An)+` copies after a `lea (d,PC)`,
         not followed by a blank fill (an 8-byte array from a cell);
  RUN    runs of 10 bytes or more of printable immediates at adjacent
         displacements.

Evidence for docs/codegen-patterns.md 5.2, "String constants" (bead
domain-pascal-6sdq, ../source's gap 49).  Reads the install, writes nothing.
"""
import os
import re
import struct
import subprocess
import tempfile

ROOT = os.path.expanduser('~/src/domainos-archeology/sr10.2-install/install/ri.apollo.os.v.10.2/')
BLANKS = 0x20202020


def printable(v, n):
    return all(0x20 <= b < 0x7f for b in (v & ((1 << (8 * n)) - 1)).to_bytes(n, 'big'))


def disassemble(path):
    d = open(path, 'rb').read()
    if len(d) < 48 or d[:2] != b'\x01\x97':
        return []
    nscns, _, _, _, opt, _ = struct.unpack('>HIIIHH', d[2:20])
    off = 20 + opt
    secs = {}
    for _ in range(nscns):
        nm = d[off:off + 8].rstrip(b'\0').decode('latin1')
        _, va, sz, sc = struct.unpack('>IIII', d[off + 8:off + 24])
        secs[nm] = (va, sz, sc)
        off += 40
    if '.text' not in secs:
        return []
    va, sz, sc = secs['.text']
    with tempfile.NamedTemporaryFile(suffix='.text') as tf:
        tf.write(d[sc:sc + sz])
        tf.flush()
        t = subprocess.run(['m68k-elf-objdump', '-D', '-b', 'binary', '-m', 'm68k:68020',
                            '--adjust-vma=%#x' % va, tf.name], capture_output=True, text=True).stdout
    seq = []
    for line in t.split('\n'):
        x = line.split('\t')
        if len(x) >= 3:
            m = re.match(r'\s*([0-9a-f]+):', x[0])
            if m:
                seq.append((int(m.group(1), 16), x[2].strip()))
    return seq


IMM = re.compile(r'move([lw]) #(-?\d+),(%\w+)@\((-?\d+)\)$')
COPY = re.compile(r'movel %a\d@\+,%a\d@\+$')


def text_store(seq, k):
    """A `move.l`/`move.w` of printable text by displacement."""
    if k < 0 or k >= len(seq):
        return False
    m = IMM.match(seq[k][1])
    return bool(m) and printable(int(m.group(2)), 4 if m.group(1) == 'l' else 2)


def continues(seq, j, k):
    """Text store k follows text store j at the next displacement."""
    if not (text_store(seq, j) and text_store(seq, k)):
        return False
    a, b = IMM.match(seq[j][1]), IMM.match(seq[k][1])
    size = 4 if a.group(1) == 'l' else 2
    return a.group(3) == b.group(3) and int(a.group(4)) + size == int(b.group(4))


def scan(where, name, seq):
    for i, (a, t) in enumerate(seq):
        if text_store(seq, i) and not continues(seq, i - 1, i):
            run = [i]
            while run[-1] + 1 < len(seq) and text_store(seq, run[-1] + 1) \
                    and continues(seq, run[-1], run[-1] + 1):
                run.append(run[-1] + 1)
            ms = [IMM.match(seq[k][1]) for k in run]
            sizes = [4 if m.group(1) == 'l' else 2 for m in ms]
            total = sum(sizes)
            text = b''.join((int(m.group(2)) & ((1 << (8 * n)) - 1)).to_bytes(n, 'big')
                            for m, n in zip(ms, sizes))
            if total == 8 and sizes == [4, 4]:
                kind = 'BLANK' if text == b' ' * 8 else 'IMM'
                print(kind, where, name, hex(a), text)
            elif total >= 10:
                print('RUN', total, where, name, hex(a), text)
        if COPY.match(t) and i + 1 < len(seq) and COPY.match(seq[i + 1][1]) \
                and not COPY.match(seq[i - 1][1]) \
                and (i + 2 >= len(seq) or not re.match(r'move[lwb] %a\d@\+', seq[i + 2][1])):
            before = [s for _, s in seq[max(0, i - 3):i]]
            after = [s for _, s in seq[i + 2:i + 4]]
            if any('%pc@' in s for s in before) \
                    and not any(str(BLANKS) in s or 'moveq #32' in s for s in after):
                print('CELL8', where, name, hex(a), '|', ' ; '.join(before))


def main():
    for where in ('com', 'lib'):
        for name in sorted(os.listdir(ROOT + where)):
            path = ROOT + where + '/' + name
            if os.path.isfile(path):
                scan(where, name, disassemble(path))


if __name__ == '__main__':
    main()
