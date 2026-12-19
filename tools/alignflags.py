#!/usr/bin/env python3
"""alignflags.py - the --loop-align-off-from list of each kernel module, from
a SAU's image.

Within a map segment the original aligns loop heads in a leading run of
routines and not in the rest, and nothing in the source says where it stops
(codegen-patterns section 7; bead domain-pascal-vp7); dpc takes the routine
as an option.  This tool reads an SR10.2 image and its link map with
tools/loopalign.py's classes and prints, for each module of a directory of
dpc's assembly, the option that puts the switch where the image has it:

    MODULE --loop-align-off-from=ROUTINE[,ROUTINE]

one ROUTINE per code section.  The switch lies after the last routine with a
filler before a loop head and at or before the first later one with a head at
2 mod 4 and none; routines between them show nothing, and the switch is put
right after the last filler's routine.  A section without any such head
(aligned to its end, or nothing to see) is left out.

usage: tools/alignflags.py SAU ASMDIR [--src KERNELDIR] [--a5 FILE]
  SAU      sau2 .. sau9
  ASMDIR   dpc's output, MODULE.s (the kernel build's pascal/ directory)
  --src    warn about the kernel's modules that ASMDIR lacks
  --a5     tools/a5flags.py's output: its option is put on the module's line
"""
import argparse
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a5flags  # noqa: E402


def classes(sau):
    """(map, loopalign, per-routine classes) of a SAU's image."""
    os.environ["DOMAIN_OS_IMAGE"] = f"{a5flags.IMAGES}/{sau}/domain_os"
    os.environ["SAU2_MAP"] = f"{a5flags.IMAGES}/{sau}/domain_os.map"
    import loopalign as la

    b, syms, delta = a5flags.image(sau)
    la.OFF, la.LO, la.HI = delta, min(a for a, _ in syms if a >= delta), delta + len(b)
    la.CPU = "68020" if sau >= "sau6" else "68010"
    m, sites, _, routines = la.scan()
    return m, la, la.per_routine(sites, routines)


def asm_sections(path):
    """[[routine label]] of one assembly file, per code section, in order."""
    out, data = [], False
    with open(path) as f:
        for line in f:
            s = re.match(r'\t\.section\t"([^"]+)"', line)
            if s or line.startswith("\t.text"):
                data = bool(s) and not s[1].startswith(".text")
                if not data:
                    out.append([])
                continue
            m = re.match(r"([A-Z_$][\w$]*):", line)
            if m and not data:
                if not out:
                    out.append([])
                out[-1].append(m[1])
    return out


def switch(la, pr, seg):
    """(last, first, early) of a segment: loopalign.switch's pair, and the
    routines before `last` with an unaligned head and no filler (SAU2 has
    one, MMAP_$WS_SCAN 0xE0D364: a long loop's head may stay unaligned)."""
    rs = [(r0, la.rclass(c)) for sg, r0, _, c in pr if sg is seg]
    last = max((r for r, c in rs if c in "FX"), default=None)
    plain = [r for r, c in rs if c == "u"]
    first = next((r for r in plain if last is None or r > last), None)
    return last, first, [r for r in plain if last is not None and r < last]


def after(last, at, labels, starts):
    """The label of the routine after the image's routine at `last`, in
    dpc's order.  One the map does not name is found by counting from the
    named one before it (the section's start is its first routine), if dpc
    has as many routines up to the next named one as the image."""
    before = max((a for a in at if a <= last), default=None)
    i = 0 if before is None else labels.index(at[before])
    before = min(starts) if before is None else before
    k = sum(before < r <= last for r in starts)
    following = min((a for a in at if a > last), default=None)
    if k and (
        following is None
        or labels.index(at[following]) - i != sum(before < r <= following for r in starts)
    ):
        return None
    return labels[i + k + 1] if i + k + 1 < len(labels) else None


def main():
    ap = argparse.ArgumentParser(usage=__doc__.split("usage: ")[1])
    ap.add_argument("sau")
    ap.add_argument("asmdir")
    ap.add_argument("--src")
    ap.add_argument("--a5")
    args = ap.parse_args()
    m, la, pr = classes(args.sau)
    flags = collections.defaultdict(list)
    if args.a5:
        with open(args.a5) as f:
            for line in f:
                mod, rest = line.split(None, 1)
                flags[mod].append(rest.strip())
    if args.src:
        a5flags.warn_missing(args.src, args.asmdir)
    count = unclear = 0
    for module, path in a5flags.modules(args.asmdir):
        names = []
        for labels in asm_sections(path):
            known = [n for n in labels if n in m.by_name]
            segs = collections.Counter(
                id(s)
                for n in known
                for s in m.segments
                if s.kind == "I" and s.size and s.contains(m.by_name[n].addr)
            )
            if not segs:
                continue
            seg = next(s for s in m.segments if id(s) == segs.most_common(1)[0][0])
            last, first, early = switch(la, pr, seg)
            if early:
                print(f"{module}: no filler at {' '.join(f'0x{r:X}' for r in early)}, "
                      f"before the last one's routine 0x{last:X}", file=sys.stderr)
            if first is None:
                continue
            at = {m.by_name[n].addr: n for n in known}
            if last is None:
                names.append(labels[0])
                continue
            name = after(last, at, labels, [r0 for sg, r0, _, _ in pr if sg is seg])
            if name is None:  # the next one the map names, if it is in time
                name = next((at[a] for a in sorted(at) if last < a <= first), None)
            if name is None:
                print(f"{module}: the switch is after 0x{last:X}, at or before 0x{first:X}, "
                      "where the map names no routine", file=sys.stderr)
                unclear += 1
                continue
            names.append(name)
        if names:
            flags[module].append("--loop-align-off-from=" + ",".join(names))
            count += 1
    for mod in sorted(flags):
        print(mod, " ".join(flags[mod]))
    print(f"{args.sau}: {count} modules stop aligning, {unclear} sections unclear", file=sys.stderr)


if __name__ == "__main__":
    main()
