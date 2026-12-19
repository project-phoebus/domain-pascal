#!/usr/bin/env python3
"""popad.py: Rev 8.89's pop after a call and the 2-byte pad of the next one
(codegen-patterns 3, bead domain-pascal-djlu), in DOMAIN C 6.9's images.

`fold': the pop is 2 mod 4, the pad taken in; `apart': `subq.l #2,SP' follows
the pop before any push or branch.  Sorted by what stands between."""
import collections
import os
import re
import struct
import subprocess
import tempfile

D = os.path.expanduser('~/src/project-phoebus/domain-c/ctape/install/ri.apollo.cc.v.6.9.')


def dis(p):
    """The instructions of every code section of a COFF image."""
    b = open(p if p.startswith('/') else D + p, 'rb').read()
    n, opt = struct.unpack('>H', b[2:4])[0], struct.unpack('>H', b[16:18])[0]
    out = []
    for k in range(n):
        h = b[20 + opt + 40 * k:60 + opt + 40 * k]
        _, v, sz, ptr = struct.unpack('>4I', h[8:24])
        if not ptr or not struct.unpack('>I', h[36:40])[0] & 0x20:
            continue
        with tempfile.NamedTemporaryFile() as t:
            t.write(b[ptr:ptr + sz])
            t.flush()
            o = subprocess.run(['m68k-elf-objdump', '-D', '-b', 'binary', '-m', 'm68k:68020', '--no-show-raw-insn',
                                '--adjust-vma=%#x' % v, t.name], capture_output=True, text=True).stdout
        for l in o.splitlines():
            m = re.match(r'\s*([0-9a-f]+):\t(.*)$', l)
            if m:
                out.append((int(m[1], 16), ' '.join(m[2].split('\t')).split(' ;')[0].strip()))
    return out


def main():
    for p in ('m/cc.m68k', 'mpx/cc.a88k'):
        ins = dis(p)
        targets = {int(m[1], 16) for _, t in ins if t[:1] in 'bdj' for m in [re.search(r'0x([0-9a-f]+)$', t)] if m}
        count = collections.defaultdict(collections.Counter)
        where = collections.defaultdict(list)
        for i, (a, t) in enumerate(ins[:-1]):
            q = ins[i + 1][1]
            m = re.match(r'addq[wl] #(\d),%sp$', q) or re.match(r'lea %sp@\((\d+)\),%sp$', q)
            if not t.startswith(('jsr', 'bsr')) or not m:
                continue
            kind, gap, label = 'fold' if int(m[1]) % 4 == 2 else None, [], False
            for a2, u in ins[i + 2:i + 30]:
                label |= a2 in targets
                if u == 'subql #2,%sp':
                    kind = kind or 'apart'
                    break
                if '%sp@-' in u or u.startswith('pea') or re.match(r'(b(?!tst|f|set|clr)|j|rts|unlk|db)', u):
                    break
                gap.append(u)
            if kind:
                g = 'label' if label else 'nothing' if not gap else 'code'
                count[g][kind] += 1
                where[g, kind].append('%#X' % a)
        print(p)
        for g, c in sorted(count.items()):
            print('  between: %-8s' % g, dict(c), 'apart:', *where[g, 'apart'][:3], ' fold:', *where[g, 'fold'][:3])


if __name__ == '__main__':
    main()
