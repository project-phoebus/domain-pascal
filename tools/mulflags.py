#!/usr/bin/env python3
"""mulflags.py - the --signed-index-products list of each kernel module, from
a SAU's image.

A word index scaled by a multiply is `muls.w #c' with the 32-bit product as
a `.l' index where the index's type is `integer', and `mulu.w #c' with a
`.w' index where its range times the element size fits in 16 bits
(codegen-patterns section 5.2, "The form is chosen per index expression";
bead domain-pascal-7c6g).  The sources' declarations do not always say
which; dpc takes the routines as an option.  This tool reads an SR10.2 image
and its link map and prints, for each module of a directory of dpc's
assembly, the routines where the image has `muls.w #c' for a `mulu.w #c' of
dpc's, and where dpc's multiplies by c with the option would be nearer:

    MODULE --signed-index-products=ROUTINE,...

Routines the map does not name are found by counting the `link's between
named ones, where dpc has as many.

usage: tools/mulflags.py SAU ASMDIR [--flags FILE]
  SAU      sau2 .. sau9
  ASMDIR   dpc's output without the option, MODULE.s (the kernel build's
           pascal/ directory)
  --flags  the modules' other options (tools/a5flags.py's or
           tools/alignflags.py's output): the list is put on their lines
"""
import argparse
import bisect
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a5flags  # noqa: E402

LINK = b"\x4e\x56"


def products(b, lo, hi):
    """Counter of (signed, c) of the `mul<s>.w #c,Dn' in the bytes lo..hi."""
    out = collections.Counter()
    for o in range(lo, hi - 3, 2):
        w = int.from_bytes(b[o : o + 2], "big")
        if w & 0xF0FF == 0xC0FC:
            out[w >> 8 & 1, int.from_bytes(b[o + 2 : o + 4], "big")] += 1
    return out


def asm_products(path):
    """[(NAME, Counter of (signed, c))] of one assembly file's routines, in
    order; a routine begins with a label before a `link'."""
    out, label = [], None
    with open(path) as f:
        for line in f:
            m = re.match(r"([A-Za-z_$][\w$]*):", line)
            if m:
                label = m[1].upper()
            elif line.startswith("\tlink.w\t") and label:
                out.append((label, collections.Counter()))
                label = None
            else:
                m = re.match(r"\tmul([su])\.w\t#(0x[0-9a-f]+|\d+),%d", line)
                if m and out:
                    out[-1][1][int(m[1] == "s"), int(m[2], 0)] += 1
    return out


def main():
    ap = argparse.ArgumentParser(usage=__doc__.split("usage: ")[1])
    ap.add_argument("sau")
    ap.add_argument("asmdir")
    ap.add_argument("--flags")
    args = ap.parse_args()
    b, syms, delta = a5flags.image(args.sau)
    links = [m.start() for m in re.finditer(LINK, b) if m.start() % 2 == 0]
    at = {n: a - delta for a, n in syms if b[a - delta : a - delta + 2] == LINK}
    flags = collections.defaultdict(list)
    if args.flags:
        with open(args.flags) as f:
            for line in f:
                mod, rest = line.split(None, 1)
                flags[mod].append(rest.strip())
    total = 0
    for module, path in a5flags.modules(args.asmdir):
        ours = asm_products(path)
        named = [i for i, (n, _) in enumerate(ours) if n in at]
        place = {i: at[ours[i][0]] for i in named}
        for i, j in zip(named, named[1:]):
            p, q = (bisect.bisect(links, place[k]) for k in (i, j))
            if place[i] < place[j] and q - p == j - i:
                for k in range(1, j - i):
                    place[i + k] = links[p + k - 1]
        names = []
        for i, o in sorted(place.items()):
            k = bisect.bisect(links, o)
            image = products(b, o, links[k] if k < len(links) else len(b))
            mine = ours[i][1]
            gain = 0
            for c in {c for s, c in mine if not s}:
                n, want = mine[0, c], image[1, c] - mine[1, c]
                # With the option all of them turn: wrong before, after.
                gain += min(n, max(want, 0)) - (n - min(n, max(want, 0)))
            if gain > 0:
                names.append(ours[i][0])
        if names:
            flags[module].append("--signed-index-products=" + ",".join(names))
            total += len(names)
    for mod in sorted(flags):
        print(mod, " ".join(flags[mod]))
    print(f"{args.sau}: {total} routines", file=sys.stderr)


if __name__ == "__main__":
    main()
