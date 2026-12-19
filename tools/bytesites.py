#!/usr/bin/env python3
"""Where a compiled kernel compares a one-byte integer, and how.

    tools/bytesites.py > sites.txt

For each compare of a byte in memory in the SAU2 image (codegen-patterns
7.1, "A one-byte integer in memory against a constant"; bead
domain-pascal-j1uy), one line:

    ADDRESS  ROUTINE  FORM  OPERAND  AGAINST  BASE

FORM is `place` (`tst.b M` before `beq`/`bne`/`seq`/`sne`, `cmpi.b #k,M`,
`move.b M,Dn; cmp.b M,Dn`) or `wide` (`clr.w Dn; move.b M,Dn`, then `tst.w`,
`cmpi.w` or `cmp.w` of Dn).  BASE is the instruction that last set the
operand's address register, up to 40 instructions before, in address order:
a lead to the record, not a proof.  A `char` is compared in place too.
Hand assembly is not told apart.
"""
import bisect
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import a5flags  # noqa: E402

MEM = r"(%a\d@|%fp@|%a5@|%pc@|0x[0-9a-f]+)"


def lines(image, base):
    with tempfile.NamedTemporaryFile(suffix=".bin") as t:
        t.write(image)
        t.flush()
        out = subprocess.run(
            ["m68k-elf-objdump", "-D", "-b", "binary", "-m", "m68k:68010",
             f"--adjust-vma={base}", t.name],
            capture_output=True, text=True, check=True).stdout
    res = []
    for line in out.split("\n"):
        if re.match(r"\s*[0-9a-f]+:\t", line):
            f = line.split("\t", 2)
            res.append((int(f[0].strip()[:-1], 16), f[-1].strip()))
    return res


def split(ops):
    depth = 0
    for i, c in enumerate(ops):
        depth += (c == "(") - (c == ")")
        if c == "," and depth == 0:
            return ops[:i], ops[i + 1:]
    return ops, None


def main():
    image, syms, base = a5flags.image("sau2")
    syms = sorted(syms)
    addrs = [a for a, _ in syms]
    code = lines(image, base)

    def routine(a):
        i = bisect.bisect(addrs, a) - 1
        return syms[i][1] if i >= 0 else "?"

    def base_of(i, operand):
        m = re.match(r"(%a[0-4])@", operand)
        if not m:
            return ""
        for a, t in reversed(code[max(0, i - 40):i]):
            if re.match(r"(rts|unlk)", t):
                return ""
            if re.match(r"(moveal|lea|addal|movel|addql|addqw) .*," + m[1] + "$", t):
                return f"{a:X} {t}"
        return ""

    for i in range(len(code) - 3):
        (a, t), (_, u), (_, v) = code[i:i + 3]
        form = operand = against = None
        m = re.match(r"tstb (" + MEM + ".*)$", t)
        if m and re.match(r"[bs](eq|ne)[sw]? ", u):
            form, operand, against = "place", m[1], "0"
        m = re.match(r"cmpib #(-?\d+),(" + MEM + ".*)$", t)
        if m:
            form, operand, against = "place", m[2], m[1]
        m = re.match(r"moveb (.*),(%d\d)$", t)
        if m and re.match(MEM, m[1]) and re.match("cmpb ", u):
            x, y = split(u[5:])
            if y == m[2] and re.match(MEM, x):
                form, operand, against = "place", m[1], x
        m = re.match(r"clrw (%d\d)$", t)
        if m:
            d = m[1]
            for k in range(i + 1, min(i + 4, len(code) - 2)):
                q = re.match(r"moveb (.*)," + d + "$", code[k][1])
                if not q:
                    continue
                for w in (code[k + 1][1], code[k + 2][1]):
                    n = re.match(r"(tstw |cmpiw #(-?\d+),|cmpw (\S+),)" + d + "$", w)
                    n = n or re.match(r"cmpw " + d + r",(%d\d)()()$", w)
                    if n and re.match(MEM, q[1]):
                        a, form, operand = code[k][0], "wide", q[1]
                        against = ("0" if w.startswith("tst") else n[2] or n[3] or n[1])
                        break
                break
        if form:
            print(f"{a:X}  {routine(a):32} {form:5} {operand:20} {against:14} {base_of(i, operand)}")


if __name__ == "__main__":
    main()
