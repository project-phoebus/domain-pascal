#!/usr/bin/env python3
"""DWARF line information on aarch64 (`dpc -g'; docs/aarch64.md, "Debug
information").

    debugtest_a64.py [-v]

1. Same instructions: every test of tests/exec/, tests/exec-a64/ and
   tests/debug-a64/ that dpc compiles for aarch64 is compiled with and
   without -g; the -g output, its `.file'/`.loc' directives, its labels
   for the debug information and its __DWARF sections taken out, must be
   the output without -g, line for line.  Each -g output is assembled
   (clang -c), so the assembler takes the debug directives.
2. Line rows: tests/debug-a64/lines.pas (with its %include
   square.ins.pas) is assembled and `dwarfdump --debug-line' must list
   the rows of LINE_ROWS (file, line, flags), and `dwarfdump
   --debug-info' a compile unit with a subprogram per routine.
3. dSYM: `clang -g' links the -g output in one step and runs dsymutil;
   the dSYM must hold the same rows.
4. lldb (when it runs here; skipped with a notice otherwise, e.g. when
   the debugger may not attach): break at lines.pas:26, step over to the
   loop's step at line 25, and read lines.pas in the backtrace.

Needs an arm64 macOS host with clang and dwarfdump; elsewhere the test is
skipped with a notice.  Work files go to tmp/debugtest_a64/.
"""

import argparse
import concurrent.futures
import glob
import os
import platform
import re
import shutil
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import exectest  # noqa: E402

ROOT = exectest.ROOT
DPC = exectest.DPC
TRIPLE = 'aarch64-apple-darwin'
DEBUGDIR = os.path.join(ROOT, 'tests', 'debug-a64')
INCDIR = os.path.join(ROOT, 'include')
WORK = os.path.join(ROOT, 'tmp', 'debugtest_a64')
CC = os.environ.get('CC', 'clang')

# The rows of lines.pas's line table, in address order: (file, line,
# flags).  Each routine: its heading (the prologue), its first statement
# (prologue_end), its statements, a loop's line again where its step or
# test follows the body, and its `end' (epilogue_begin).  The main
# program's epilogue stays with its last statement; the `_main' stub
# takes the program heading's line.
LINE_ROWS = [
    ('square.ins.pas', 4, ''),
    ('square.ins.pas', 6, 'prologue_end'),
    ('square.ins.pas', 7, 'epilogue_begin'),
    ('lines.pas', 18, ''),
    ('lines.pas', 20, 'prologue_end'),
    ('lines.pas', 21, 'epilogue_begin'),
    ('lines.pas', 13, ''),
    ('lines.pas', 24, 'prologue_end'),
    ('lines.pas', 25, ''),
    ('lines.pas', 26, ''),
    ('lines.pas', 25, ''),
    ('lines.pas', 27, ''),
    ('lines.pas', 28, 'epilogue_begin'),
    ('lines.pas', 5, ''),
    ('lines.pas', 31, 'prologue_end'),
    ('lines.pas', 32, ''),
    ('lines.pas', 33, ''),
    ('lines.pas', 32, ''),
    ('lines.pas', 34, ''),
    ('lines.pas', 35, ''),
    ('lines.pas', 5, ''),
]

# The subprograms of lines.pas's compile unit, in order.
SUBPROGRAMS = ['SQUARE', 'ADD', 'SUM_TO', 'LINES', 'main']

DEBUG_LINE = re.compile(
    r'\t\.(loc|file)\t|L\d+_(begin|end):$|Lmain_(begin|end):$|Ldpc_text_(begin|end):$')


def strip_debug(text):
    """The -g output `text' without what -g adds."""
    out = []
    for line in text.split('\n'):
        if line.startswith('\t.section\t__DWARF,'):
            break
        if DEBUG_LINE.match(line):
            continue
        out.append(line)
    # The blank line before the first __DWARF section.
    while out and out[-1] == '':
        out.pop()
    return '\n'.join(out)


def dpc(src, asm, debug, opts):
    cmd = [DPC, '--target=' + TRIPLE, '-I', os.path.dirname(src), '-I', INCDIR] + opts
    if debug:
        cmd.append('-g')
    return exectest.run(cmd + ['-o', asm, src])


SKIPPED = 'skipped'


def same_instructions(src):
    """None when `src' keeps its instructions under -g, SKIPPED when it
    does not compile for aarch64; else what went wrong."""
    stem = os.path.relpath(src, ROOT).replace('/', '_')[:-len('.pas')]
    plain = os.path.join(WORK, stem + '.s')
    withg = os.path.join(WORK, stem + '-g.s')
    try:
        opts = exectest.parse_spec(src).dpc_opts
    except Exception:
        opts = []
    p = dpc(src, plain, False, opts)
    if p.returncode:
        return SKIPPED
    p = dpc(src, withg, True, opts)
    if p.returncode:
        return 'dpc -g failed:\n' + p.stderr
    with open(plain) as f:
        a = f.read().rstrip('\n')
    with open(withg) as f:
        b = strip_debug(f.read())
    if a != b:
        return 'instructions differ under -g: diff %s %s' % (plain, withg)
    p = exectest.run([CC, '-arch', 'arm64', '-c', '-o', withg[:-2] + '.o', withg])
    if p.returncode:
        return 'as failed on the -g output:\n' + p.stderr
    return None


def line_rows(obj):
    """[(file, line, flags)] from `dwarfdump --debug-line obj'."""
    out = exectest.run(['dwarfdump', '--debug-line', obj]).stdout
    names = {}
    cur = None
    rows = []
    for line in out.splitlines():
        m = re.match(r'file_names\[\s*(\d+)\]:', line)
        if m:
            cur = int(m.group(1))
            continue
        m = re.match(r'\s+name: "(.*)"', line)
        if m and cur is not None:
            names[cur] = os.path.basename(m.group(1))
            continue
        m = re.match(r'0x[0-9a-f]+\s+(\d+)\s+(\d+)\s+(\d+)\s+\d+\s+\d+\s+\d+\s+(.*)$', line)
        if m:
            flags = m.group(4).split()
            if 'end_sequence' in flags:
                continue
            extra = ' '.join(f for f in flags if f in ('prologue_end', 'epilogue_begin'))
            rows.append((names.get(int(m.group(3)), '?'), int(m.group(1)), extra))
    return rows


def check_lines(verbose):
    """The line rows and compile unit of lines.pas; [] or the failures."""
    src = os.path.join(DEBUGDIR, 'lines.pas')
    asm = os.path.join(WORK, 'lines-g.s')
    obj = os.path.join(WORK, 'lines-g.o')
    p = dpc(src, asm, True, [])
    if p.returncode:
        return ['dpc -g failed:\n' + p.stderr]
    p = exectest.run([CC, '-arch', 'arm64', '-c', '-o', obj, asm])
    if p.returncode:
        return ['as failed:\n' + p.stderr]
    fails = []
    rows = line_rows(obj)
    if rows != LINE_ROWS:
        fails.append('line rows differ:\n  expected %s\n  actual   %s' % (LINE_ROWS, rows))
    elif verbose:
        print('  line rows: %d as expected' % len(rows))
    info = exectest.run(['dwarfdump', '--debug-info', obj]).stdout
    if 'DW_TAG_compile_unit' not in info or 'DW_LANG_Pascal83' not in info:
        fails.append('no Pascal compile unit in --debug-info:\n' + info)
    subs = re.findall(r'DW_TAG_subprogram\s+DW_AT_name\s+\("([^"]*)"\)', info)
    if subs != SUBPROGRAMS:
        fails.append('subprograms %s, expected %s' % (subs, SUBPROGRAMS))
    return fails


def check_dsym(runtime, verbose):
    """`clang -g' from the .s to a program in one step (the object is a
    temporary file, so clang runs dsymutil): the dSYM must hold the line
    rows.  [] or the failures; None without dsymutil."""
    if not shutil.which('dsymutil'):
        return None
    asm = os.path.join(WORK, 'lines-g.s')
    exe = os.path.join(WORK, 'lines-dsym')
    shutil.rmtree(exe + '.dSYM', ignore_errors=True)
    p = exectest.run([CC, '-g', '-arch', 'arm64', '-o', exe, asm, runtime])
    if p.returncode:
        return ['clang -g failed:\n' + p.stderr]
    rows = line_rows(exe + '.dSYM')
    if rows != LINE_ROWS:
        return ['dSYM line rows differ:\n  expected %s\n  actual   %s' % (LINE_ROWS, rows)]
    if verbose:
        print('  dSYM line rows: %d as expected' % len(rows))
    return []


def check_lldb(runtime, verbose):
    """Break, step and backtrace under lldb: [] or the failures; None when
    lldb does not run here."""
    if not shutil.which('lldb'):
        return None
    obj = os.path.join(WORK, 'lines-g.o')
    exe = os.path.join(WORK, 'lines')
    p = exectest.run([CC, '-arch', 'arm64', '-o', exe, obj, runtime])
    if p.returncode:
        return ['link failed:\n' + p.stderr]
    cmd = ['lldb', '--batch', '-o', 'b lines.pas:26', '-o', 'run', '-o', 'thread step-over',
           '-o', 'bt', '-o', 'kill', exe]
    try:
        p = exectest.run(cmd, timeout=120)
    except subprocess.TimeoutExpired:
        return None
    out = p.stdout + p.stderr
    if verbose:
        print('  ' + out.replace('\n', '\n  '))
    # Placing the breakpoint needs only the debug information.
    if 'Breakpoint 1: where = lines`SUM_TO' not in out:
        return ['lldb did not place the breakpoint by line:\n' + out]
    if 'stop reason = breakpoint 1.1' not in out:
        # The program did not run under the debugger (no permission to
        # attach, a headless session): not a failure of dpc's.
        return None
    fails = []
    for want in ['lines`SUM_TO at lines.pas:26',
                 'stop reason = step over',
                 'lines`SUM_TO at lines.pas:25',
                 'lines`LINES at lines.pas:34',
                 'lines`main at lines.pas:5']:
        if want not in out:
            fails.append('lldb: no `%s` in:\n%s' % (want, out))
            break
    return fails


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('-v', '--verbose', action='store_true')
    a = ap.parse_args(argv)
    if platform.system() != 'Darwin' or platform.machine() != 'arm64':
        print('debugtest_a64: skipped: not an arm64 macOS host')
        return 0
    if not shutil.which('dwarfdump') or not shutil.which(CC):
        print('debugtest_a64: skipped: no dwarfdump or %s' % CC)
        return 0
    os.makedirs(WORK, exist_ok=True)
    srcs = sorted(glob.glob(os.path.join(ROOT, 'tests', 'exec', '*.pas')) +
                  glob.glob(os.path.join(ROOT, 'tests', 'exec-a64', '*.pas')) +
                  [os.path.join(DEBUGDIR, 'lines.pas')])
    fails = skipped = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as ex:
        for src, why in zip(srcs, ex.map(same_instructions, srcs)):
            if why == SKIPPED:
                skipped += 1
            elif why:
                fails += 1
                print('FAIL %s: %s' % (os.path.relpath(src, ROOT), why))
    print('debugtest_a64: same instructions with -g: %d sources, %d failed '
          '(%d do not compile for aarch64)' % (len(srcs) - skipped, fails, skipped))
    for f in check_lines(a.verbose):
        fails += 1
        print('FAIL lines.pas: ' + f)
    p = exectest.run([DPC, '--print-runtime=' + TRIPLE])
    if p.returncode:
        print('debugtest_a64: dSYM and lldb skipped: no aarch64 run time (make build)')
    else:
        r = check_dsym(p.stdout.strip(), a.verbose)
        if r is None:
            print('debugtest_a64: dSYM skipped: no dsymutil')
        for f in r or []:
            fails += 1
            print('FAIL dSYM: ' + f)
        r = check_lldb(p.stdout.strip(), a.verbose)
        if r is None:
            print('debugtest_a64: lldb skipped: the debugger did not run the program here')
        else:
            for f in r:
                fails += 1
                print('FAIL lldb: ' + f)
            if not r:
                print('debugtest_a64: lldb: break at lines.pas:26, step to 25, backtrace OK')
    print('debugtest_a64: %s' % ('FAILED' if fails else 'OK'))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())
