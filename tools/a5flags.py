#!/usr/bin/env python3
"""a5flags.py - the --a5-always list of each kernel module, from a SAU's image.

In "always mode" the original loads A5 in exported routines that do not use
it, and nothing in the source says where (codegen-patterns section 4, beads
domain-pascal-acw, domain-pascal-3m1s); dpc takes the routines as an option.
This tool reads an SR10.2 image and its link map, finds the named routines
that load A5 (`link; [register save]; lea abs.l,A5'), and prints, for each
module of a directory of dpc's assembly, the list dpc needs:

    MODULE --a5-always=ROUTINE,...

A module is left out when dpc already loads A5 in all of its routines.  With
--src, every list is tried with dpc, and routines it refuses (before bead
domain-pascal-yoaq, a data section in which the unit has no static data) are
dropped and counted.

usage: tools/a5flags.py SAU ASMDIR [--src KERNELDIR --dpc DPC]
  SAU      sau2 .. sau9
  ASMDIR   dpc's output without the option, MODULE.s (e.g. the kernel
           build's pascal/ directory for that SAU)
"""
import argparse
import collections
import os
import re
import subprocess
import sys

IMAGES = os.path.expanduser(
    "~/src/domainos-archeology/sr10.2-install/install/ri.apollo.os.v.10.2"
)


def image_routines(sau):
    """{name: loads A5} of the map's routines that start with `link A6'."""
    with open(f"{IMAGES}/{sau}/domain_os", "rb") as f:
        b = f.read()
    with open(f"{IMAGES}/{sau}/domain_os.map", errors="replace") as f:
        text = f.read()
    syms = [
        (int(a, 16), n)
        for a, n in re.findall(r"^\s+([0-9A-F]{6,8})\s+([A-Z][A-Z0-9_$]+)\s*$", text, re.M)
    ]
    # The file offset of the image: the difference that puts most symbols on
    # a `link' word.
    links = [m.start() for m in re.finditer(b"\x4e\x56", b)]
    count = collections.Counter()
    for a, _ in syms[::7]:
        for o in links:
            if (a - o) & 0x3FF == 0:
                count[a - o] += 1
    delta = count.most_common(1)[0][0]
    out = {}
    for a, n in syms:
        o = a - delta
        if not 0 <= o < len(b) - 20 or b[o : o + 2] != b"\x4e\x56":
            continue
        o += 4
        w = int.from_bytes(b[o : o + 2], "big")
        if w == 0x48E7:  # movem.l regs,-(SP)
            o += 4
        elif w == 0x4855 or w & 0xFFF0 == 0x2F00:  # pea (A5); move.l Rn,-(SP)
            o += 2
        out[n] = b[o : o + 2] == b"\x4b\xf9"  # lea abs.l,A5
    return out


def asm_routines(path):
    """{NAME: loads A5} of one assembly file's global routines."""
    with open(path) as f:
        text = f.read()
    names = {n.upper() for n in re.findall(r"^\t\.globl\t(\S+)", text, re.M)}
    out, cur, k = {}, None, 0
    for line in text.split("\n"):
        m = re.match(r"([A-Za-z_$][\w$]*):", line)
        if m and m[1].upper() in names:
            cur, k = m[1].upper(), 0
            out[cur] = False
        elif cur and re.match(r"\t[a-z]", line):
            k += 1
            if k <= 3 and re.match(r"\tlea\t\(\.Ldata.*\)\.l,%a5$", line):
                out[cur] = True
    return out


def accepted(args, module, names):
    """The names of the list dpc accepts."""
    flags = ["-config", args.sau, "--compiler-date=1989-10-13"]
    if args.sau >= "sau6":
        flags += ["-cpu", "mathchip"]
    while names:
        e = subprocess.run(
            [args.dpc, *flags, "--a5-always=" + ",".join(names), "-o", os.devnull, module + ".pas"],
            cwd=args.src,
            capture_output=True,
            text=True,
        )
        if e.returncode == 0:
            return names
        bad = {
            m[1].upper()
            for m in re.finditer(r"error: --a5-always: [^`\n]*`([^`]+)`", e.stderr)
        }
        if not bad & set(names):
            sys.exit(f"{module}: {e.stderr[-400:]}")
        names = [n for n in names if n not in bad]
    return names


def main():
    ap = argparse.ArgumentParser(usage=__doc__.split("usage: ")[1])
    ap.add_argument("sau")
    ap.add_argument("asmdir")
    ap.add_argument("--src")
    ap.add_argument("--dpc")
    args = ap.parse_args()
    if args.dpc:
        args.dpc = os.path.abspath(args.dpc)
    image = image_routines(args.sau)
    total = refused = modules = 0
    for d, dirs, files in sorted(os.walk(args.asmdir)):
        dirs.sort()
        for f in sorted(files):
            if not f.endswith(".s"):
                continue
            path = os.path.join(d, f)
            ours = asm_routines(path)
            if not any(image.get(n) and not loads for n, loads in ours.items()):
                continue
            # Every routine that loads it: a call to a listed routine is no
            # use, so its callers must be listed too.
            names = [n for n in ours if image.get(n)]
            module = os.path.relpath(path, args.asmdir)[:-2]
            if args.src:
                kept = accepted(args, module, names)
                refused += len(names) - len(kept)
                names = kept
            if any(not ours[n] for n in names):
                print(module, "--a5-always=" + ",".join(names))
                modules += 1
                total += sum(not ours[n] for n in names)
    print(
        f"{args.sau}: {modules} modules, {total} routines more load A5, {refused} refused",
        file=sys.stderr,
    )


main()
