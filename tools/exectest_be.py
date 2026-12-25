#!/usr/bin/env python3
"""Execution tests on aarch64_be-apollo-domainos, under the SAU 31 PROM.

    exectest_be.py [-v] [--as dasm|clang|both] [--native-user] [tests/exec/NAME.pas ...]

The tests of tests/exec/ and tests/exec-a64/ (tests/exec/README.md),
compiled with `dpc --target=aarch64_be-apollo-domainos', assembled and
linked big-endian with Homebrew LLVM (clang, ld.lld) into programs the
SAU 31 PROM starts with EX (docs/aarch64.md, "aarch64_be-apollo-domainos";
bead domain-pascal-qz48).  Each test's `call:' lines become a C driver
(tools/exectest_a64.py's, the symbols without Mach-O's `_'); the stubs of
exec.ins.pas are tools/exectest/a64_stubs.c, compiled freestanding with
tools/sau31/rt.c (start code, printf over the PROM's puts).

All the programs go on one Apollo volume, which goes on an SD card image
with the PROM, and one QEMU raspi4b run EXes them in turn: a program's
output is what it prints between sysboot's `low: ... start: ...' line and
`PROGRAM RETURNED'.  An exception (the PROM's register dump) or a time-out
fails the test; QEMU is then started again for the rest.

The PROM, sysboot, apollofs, mksd.py and the Pi 4 device tree come from
the sau31-prom tree ($SAU31_PROM, default ../../project-phoebus/sau31-prom
from this repository), read only: the PROM and sysboot are built from its
sources into tmp/exectest_be/prom with its own Makefile (B= our
directory).

dpc's output is assembled with domain-assembler's dasm, as the SAU 31
kernel's is ($DASM, default ../../project-phoebus/domain-assembler's
release build), or with clang where there is none or with `--as clang'.
`--as both' assembles with each and fails a test whose two objects
differ in a section's bytes, its relocations or its symbols.

tests/exec/aarch64_be.txt lists the tests that do not apply, are known
to fail, or whose output differs by design (`skip'/`xfail'/`expect'
REASON, the last with tests/exec/aarch64_be/NAME.expect); otherwise the
expected output is the test's own, the m68k's, since data is big-endian
as there.

`--native-user' compiles them, and those of tests/exec-user/, as Domain/OS
user code and runs them with the MMU on (docs/aarch64.md, "User code").

Needs Homebrew llvm and lld, QEMU 9.2+, dtc (fdtput).  Work files go to
tmp/exectest_be/.  A QEMU log is kept in tmp/exectest_be/qemu.log.
"""

import argparse
import os
import re
import select
import shutil
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import exectest  # noqa: E402
import exectest_a64  # noqa: E402

ROOT = exectest.ROOT
TESTDIR = exectest.TESTDIR
A64DIR = exectest_a64.A64DIR
USERDIR = os.path.join(ROOT, 'tests', 'exec-user')
INCDIR = exectest_a64.INCDIR
WORK = os.path.join(ROOT, 'tmp', 'exectest_be')
DPC = exectest.DPC
TRIPLE = 'aarch64_be-apollo-domainos'
SAU31 = os.environ.get('SAU31_PROM') or os.path.normpath(
    os.path.join(ROOT, '..', '..', 'project-phoebus', 'sau31-prom'))
LLVM = os.environ.get('LLVM', '/opt/homebrew/opt/llvm/bin')
CC = os.path.join(LLVM, 'clang')
DASM = os.environ.get('DASM') or os.path.normpath(os.path.join(
    ROOT, '..', '..', 'project-phoebus', 'domain-assembler', 'target', 'release', 'dasm'))
READELF = os.path.join(LLVM, 'llvm-readelf')
OBJCOPY = os.path.join(LLVM, 'llvm-objcopy')
LD = shutil.which('ld.lld') or os.path.join(LLVM, 'ld.lld')
HERE = os.path.join(exectest.ROOT, 'tools', 'sau31')
STUBS = exectest_a64.STUBS
LIST = os.path.join(TESTDIR, 'aarch64_be.txt')
# As the PROM's own programs are built (sau31-prom Makefile): MMU off,
# so no unaligned access; x18 left alone.
CFLAGS = ['--target=aarch64_be-none-elf', '-std=c11', '-ffreestanding', '-fno-builtin',
          '-nostdlib', '-mstrict-align', '-ffixed-x18', '-fno-pic', '-mcmodel=small', '-O1',
          '-I', os.path.join(HERE, 'include'), '-I', os.path.join(SAU31, 'include'),
          '-Wno-dollar-in-identifier-extension']
LDFLAGS = ['-EB', '--no-pie', '--image-base=0', '-z', 'max-page-size=4096',
           '--no-dynamic-linker', '--build-id=none']
# The monitor's prompt (sau31-prom MD9: `>' alone, as the DN2500's).
PROMPT = r'\n>$'


# Tests that do not apply to user code: name: (how, why).
USER_SKIP = {
    'aapcs_args': ('skip', 'its C passes and returns doubles in v registers; user code passes '
                   "Pascal's by address (../source docs/sau31-native-format.md, 4.1, 4.2)"),
}
# Tests that apply to user code only.
KERNEL_SKIP = {
    'nested_params': ('skip', "a nested routine as an argument: the kernel's routine pointers "
                      'are plain addresses'),
    'abnormal_registers': ('skip', 'a call that comes back twice: user code only (docs/aarch64.md)'),
    'abnormal_loops': ('skip', 'as abnormal_registers'),
}


def read_list():
    out = {}
    if not os.path.exists(LIST):
        return out
    with open(LIST) as f:
        for n, line in enumerate(f, 1):
            line = line.split('#', 1)[0].strip()
            if not line:
                continue
            m = re.match(r'(\S+)\s+(skip|xfail|expect)\s+(.+)$', line)
            if not m:
                raise SystemExit('%s:%d: want NAME skip|xfail|expect REASON' % (LIST, n))
            out[m.group(1)] = (m.group(2), m.group(3))
    return out


def c_driver(spec):
    """tools/exectest_a64.py's driver, for ELF names and the freestanding
    <stdio.h> of tools/sau31/include."""
    text = exectest_a64.c_driver(spec)
    return re.sub(r'__asm__\("_', '__asm__("', text)


def build_prom():
    """The PROM and sysboot from sau31-prom's sources, into our work
    directory (its Makefile's B)."""
    b = os.path.join(WORK, 'prom')
    p = exectest.run(['make', '-s', '-C', SAU31, 'B=' + b,
                      os.path.join(b, 'kernel8.img'), os.path.join(b, 'sysboot.bin')])
    if p.returncode:
        raise SystemExit('exectest_be: building the PROM failed:\n' + p.stdout + p.stderr)
    return os.path.join(b, 'kernel8.img'), os.path.join(b, 'sysboot.bin')


def build_rt(user):
    """The objects every program links: head, rt and the stubs.  `user':
    for user code, rt.c turning the MMU on."""
    d = os.path.join(WORK, 'rt_user' if user else 'rt')
    os.makedirs(d, exist_ok=True)
    objs = []
    for src in [os.path.join(HERE, 'head.S'), os.path.join(HERE, 'rt.c'), STUBS]:
        obj = os.path.join(d, os.path.basename(src).rsplit('.', 1)[0] + '.o')
        p = exectest.run([CC] + CFLAGS + (['-DMMU'] if user else []) + ['-c', '-o', obj, src])
        if p.returncode:
            raise SystemExit('exectest_be: %s:\n%s' % (src, p.stderr))
        objs.append(obj)
    return objs


def contents(obj):
    """What an object holds, for comparing two assemblers' output."""
    p = exectest.run([READELF, '-S', '-r', '-s', '-W', obj])
    names = re.findall(r'^ *\[ *\d+\] (\.\S+) +PROGBITS', p.stdout, re.M)
    if p.returncode:
        raise SystemExit('exectest_be: %s: %s' % (obj, p.stderr))
    hexes = [exectest.run([READELF, '-x', n, obj]).stdout for n in sorted(set(names))]
    # The tables' own offsets and sizes follow the string table's order.
    rest = p.stdout.split('Relocation section', 1)[-1]
    return hexes, sorted(re.findall(r'^[0-9a-f]{8,} .*$', rest, re.M)), sorted(
        re.sub(r'^ *\d+: ', '', l) for l in re.findall(r'^ *\d+: [0-9a-f]{16}.*$', rest, re.M))


def assemble(how, asm, obj):
    """Assemble dpc's output: why not, or None."""
    for tool in ['dasm', 'clang'] if how == 'both' else [how]:
        out = obj if tool == how or tool == 'dasm' else obj + '.clang'
        p = exectest.run([DASM, '--target=' + TRIPLE, asm, '-o', out] if tool == 'dasm' else
                         [CC, '--target=aarch64_be-none-elf', '-c', '-o', out, asm])
        if p.returncode:
            return '%s failed:\n%s%s' % (tool, p.stdout, p.stderr)
    if how == 'both' and contents(obj) != contents(obj + '.clang'):
        return 'dasm and clang give different objects: %s' % obj
    return None


def symbols(objs):
    """The objects' global symbols: {name: type letter}, the defined ones
    and the undefined."""
    p = exectest.run([os.path.join(LLVM, 'llvm-nm'), '-g'] + objs)
    names = re.findall(r'^[0-9a-f ]{16} ([A-Za-z]) (\S+)$', p.stdout, re.M)
    return ({n: t for t, n in names if t != 'U'}, {n for t, n in names if t == 'U'})


def user_glue(work, pascal, c):
    """User code names a routine by its descriptor, in lower case
    (../source docs/sau31-native-format.md, 2); the C driver and stubs by
    its code, in upper case.  An object that joins them, and the linker's
    options that give a variable its other name."""
    pdef, pund = symbols(pascal)
    cdef, cund = symbols(c)
    upper = {n.lower(): n for n in cdef}
    text, same = '', []
    for n in sorted(pund):
        if n not in pdef and n in upper and upper[n] != n:
            if cdef[upper[n]] in 'Tt':
                text += ('\t.data\n\t.p2align 2\n\t.globl "%s"\n"%s":\n\t.hword 0xa31f, 0\n'
                         '\t.word "%s", 0, 0\n' % (n, n, upper[n]))
            else:
                same.append('--defsym=%s=%s' % (n, upper[n]))
    for n in sorted(cund):
        low = n.lower()
        if n not in cdef and n != low and low in pdef:
            if low + '.entry' in pdef:
                text += '\t.text\n\t.globl "%s"\n"%s":\tb "%s.entry"\n' % (n, n, low)
            else:
                same.append('--defsym=%s=%s' % (n, low))
    s = os.path.join(work, 'glue.s')
    with open(s, 'w') as f:
        f.write(text)
    p = exectest.run([CC, '--target=aarch64_be-none-elf', '-c', '-o', s[:-1] + 'o', s])
    if p.returncode:
        raise SystemExit('exectest_be: %s:\n%s' % (s, p.stderr))
    return s[:-1] + 'o', same


def build_test(spec, rt, how, user):
    """Compile, assemble and link one test: (path of its binary, None) or
    (None, why not)."""
    work = os.path.join(WORK, spec.name)
    os.makedirs(work, exist_ok=True)
    objs = []
    for src in [spec.path] + spec.links:
        stem = os.path.basename(src)[:-len('.pas')]
        asm = os.path.join(work, stem + '.s')
        obj = os.path.join(work, stem + '.o')
        p = exectest.run([DPC, '--target=' + TRIPLE, '-I', TESTDIR, '-I', INCDIR] +
                         (['--native-user'] if user else []) + spec.dpc_opts + ['-o', asm, src])
        if p.returncode:
            return None, 'dpc failed:\n' + p.stderr
        err = assemble(how, asm, obj)
        if err:
            return None, err
        objs.append(obj)
    drv = os.path.join(work, 'driver.c')
    with open(drv, 'w') as f:
        f.write(c_driver(spec))
    dobj = os.path.join(work, 'driver.o')
    p = exectest.run([CC] + CFLAGS + ['-c', '-o', dobj, drv])
    if p.returncode:
        return None, 'driver failed:\n' + p.stderr
    same = []
    if user:
        glue, same = user_glue(work, objs, rt + [dobj])
        objs.append(glue)
    elf = os.path.join(work, spec.name + '.elf')
    p = exectest.run([LD] + LDFLAGS + same + ['-T', os.path.join(HERE, 'prog.ld'), '-o', elf] + rt +
                     [dobj] + objs)
    if p.returncode:
        return None, 'link failed:\n' + p.stderr
    binf = os.path.join(work, spec.name + '.bin')
    p = exectest.run([OBJCOPY, '-O', 'binary', elf, binf])
    if p.returncode:
        return None, 'objcopy failed:\n' + p.stderr
    return binf, None


def apollofs():
    p = exectest.run([os.path.join(SAU31, 'scripts', 'install-apollofs.sh')])
    if p.returncode:
        raise SystemExit('exectest_be: apollofs:\n' + p.stderr)
    return p.stdout.strip()


def build_sd(kernel, sysboot, progs):
    """An Apollo volume holding sysboot and the programs as /t/<file>, as
    a raw partition of an SD card image with the PROM."""
    a = apollofs()
    vol = os.path.join(WORK, 'apollo.vol')
    if os.path.exists(vol):
        os.remove(vol)
    # 40 cylinders x 16 heads x 63 sectors, as sau31-prom's volume.
    steps = [['invol', '--scsi', '40/16/63', '--name', 'DPCBE', '--paging-file', '0',
              '--cpboot', sysboot], ['mkdir', '/t']]
    steps += [['copyin', '-t', 'unstruct', path, '/t/' + name] for name, path in progs]
    for s in steps:
        p = exectest.run([a, '-i', vol] + s)
        if p.returncode:
            raise SystemExit('exectest_be: apollofs %s:\n%s' % (' '.join(s), p.stderr))
    sd = os.path.join(WORK, 'sd.img')
    p = exectest.run([sys.executable, os.path.join(SAU31, 'scripts', 'mksd.py'), '-o', sd,
                      '--raw-volume', vol, 'KERNEL8.IMG=' + kernel])
    if p.returncode:
        raise SystemExit('exectest_be: mksd:\n' + p.stderr)
    dtb = os.path.join(WORK, 'qemu.dtb')
    src = os.path.join(SAU31, 'build', 'dl', 'bcm2711-rpi-4-b.dtb')
    if not os.path.exists(src):
        raise SystemExit('exectest_be: no %s (run sau31-prom scripts/run-qemu.sh once)' % src)
    shutil.copyfile(src, dtb)
    # QEMU attaches the card to the legacy EMMC controller (sau31-prom
    # scripts/run-qemu.sh).
    p = exectest.run(['fdtput', '-t', 's', dtb, '/aliases', 'mmc0', '/soc/mmc@7e300000'])
    if p.returncode:
        raise SystemExit('exectest_be: fdtput:\n' + p.stderr)
    return sd, dtb


class Qemu:
    def __init__(self, kernel, dtb, sd, log):
        self.cmd = ['qemu-system-aarch64', '-M', 'raspi4b', '-kernel', kernel, '-dtb', dtb,
                    '-drive', 'if=sd,format=raw,file=' + sd,
                    '-serial', 'stdio', '-display', 'none', '-monitor', 'none']
        self.log = log
        self.q = None
        self.seen = ''

    def start(self):
        self.log.write('$ ' + ' '.join(self.cmd) + '\n')
        self.q = subprocess.Popen(self.cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL)
        self.seen = ''
        return self.expect(PROMPT, 20) is not None

    def stop(self):
        if self.q:
            self.q.kill()
            self.q.wait()
            self.q = None

    def expect(self, pattern, limit):
        """Wait for `pattern' in the output; the text before its end, or
        None on a time-out."""
        end = time.time() + limit
        rx = re.compile(pattern)
        while True:
            m = rx.search(self.seen)
            if m:
                text = self.seen[:m.end()]
                self.seen = self.seen[m.end():]
                return text
            left = end - time.time()
            if left <= 0:
                return None
            r, _, _ = select.select([self.q.stdout], [], [], left)
            if not r:
                continue
            chunk = os.read(self.q.stdout.fileno(), 4096)
            if not chunk:
                return None
            text = chunk.decode('latin-1').replace('\r', '')
            self.log.write(text)
            self.log.flush()
            self.seen += text

    def line(self, s):
        for ch in s + '\r':
            self.q.stdin.write(ch.encode())
            self.q.stdin.flush()
            time.sleep(0.002)


def run_one(qemu, fname):
    """EX /t/fname: (output lines, None) or (output so far, why it failed)."""
    qemu.line('EX /t/' + fname)
    head = qemu.expect(r'\nlow: .*start: [0-9A-F]{8} *\n', 15)
    if head is None:
        return [], 'not loaded: ' + qemu.seen[-300:]
    # The newline just read starts the next line too, when nothing is printed.
    qemu.seen = '\n' + qemu.seen
    body = qemu.expect(PROMPT, 60)
    if body is None:
        return [], 'timed out'
    m = re.search(r'\nPROGRAM RETURNED ([0-9A-F]+)\n+>$', body)
    if not m:
        return [l.strip() for l in body.splitlines()], 'no return (an exception?)'
    out = body[:m.start()]
    return [l.strip() for l in out.splitlines() if l.strip()], None


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('tests', nargs='*')
    ap.add_argument('-v', '--verbose', action='store_true')
    ap.add_argument('--as', dest='assembler', choices=['dasm', 'clang', 'both'],
                    help='what assembles dpc\'s output (default dasm if it is there)')
    ap.add_argument('--native-user', dest='user', action='store_true',
                    help='as user code: dpc --native-user, the MMU on')
    a = ap.parse_args(argv)
    tool = a.assembler or ('dasm' if os.path.exists(DASM) else 'clang')
    if tool != 'clang' and not os.path.exists(DASM):
        print('exectest_be: no %s' % DASM)
        return 1
    for need in [CC, LD, OBJCOPY]:
        if not os.path.exists(need):
            print('exectest_be: skipped: no %s (Homebrew llvm and lld)' % need)
            return 0
    if not shutil.which('qemu-system-aarch64') or not shutil.which('fdtput'):
        print('exectest_be: skipped: no qemu-system-aarch64 or fdtput')
        return 0
    if not os.path.isdir(SAU31):
        print('exectest_be: skipped: no sau31-prom tree at %s' % SAU31)
        return 0
    os.makedirs(WORK, exist_ok=True)
    listed = read_list()
    if a.user:
        listed.update(USER_SKIP)
    else:
        listed.update(KERNEL_SKIP)
    paths = a.tests or sorted(
        os.path.join(d, f) for d in (TESTDIR, A64DIR) + ((USERDIR,) if a.user else ())
        for f in os.listdir(d)
        if f.endswith('.pas') and not f.endswith(('.mod.pas', '.ins.pas')))
    kernel, sysboot = build_prom()
    rt = build_rt(a.user)
    counts = {'pass': 0, 'fail': 0, 'xfail': 0, 'skip': 0}
    results = {}
    to_run = []
    specs = {}
    for path in paths:
        spec = exectest.parse_spec(path)
        specs[spec.name] = spec
        how, why = listed.get(spec.name, (None, None))
        if how == 'expect':
            with open(os.path.join(TESTDIR, 'aarch64_be', spec.name + '.expect')) as f:
                spec.expect = [l.strip() for l in f if l.strip()]
        if how == 'skip' and not a.tests:
            counts['skip'] += 1
            if a.verbose:
                print('SKIP %s (%s)' % (os.path.relpath(path, ROOT), why))
            continue
        if spec.input:
            results[spec.name] = ([], 'reads input: not supported under the PROM')
            continue
        binf, err = build_test(spec, rt, tool, a.user)
        if err:
            results[spec.name] = ([], err)
        else:
            to_run.append((spec.name, 't%03d' % len(to_run), binf))
    if to_run:
        sd, dtb = build_sd(kernel, sysboot, [(f, b) for _, f, b in to_run])
        with open(os.path.join(WORK, 'qemu.log'), 'w') as log:
            qemu = Qemu(kernel, dtb, sd, log)
            up = qemu.start()
            for name, fname, _ in to_run:
                if not up:
                    results[name] = ([], 'QEMU did not reach the prompt')
                    qemu.stop()
                    up = qemu.start()
                    continue
                out, err = run_one(qemu, fname)
                results[name] = (out, err)
                if err:
                    qemu.stop()
                    up = qemu.start()
            qemu.stop()
    for path in paths:
        spec = specs[exectest.parse_spec(path).name]
        if spec.name not in results:
            continue
        out, err = results[spec.name]
        ok = err is None and out == spec.expect
        how, why = listed.get(spec.name, (None, None))
        expect_fail = how == 'xfail' or spec.xfail is not None
        rel = os.path.relpath(path, ROOT)
        if ok and not expect_fail:
            counts['pass'] += 1
            if a.verbose:
                print('ok   %s' % rel)
        elif not ok and expect_fail:
            counts['xfail'] += 1
            if a.verbose:
                print('xfail %s (%s)' % (rel, why or spec.xfail))
        elif ok:
            counts['fail'] += 1
            print('XPASS %s (remove its xfail: %s)' % (rel, why or spec.xfail))
        else:
            counts['fail'] += 1
            print('FAIL %s' % rel)
            if err and not out:
                print('      ' + err.rstrip().replace('\n', '\n      ')[:2000])
            else:
                for l in exectest.difflib.unified_diff(spec.expect, out, 'expected', 'actual',
                                                       lineterm='', n=2):
                    print('      ' + l)
                if err:
                    print('      ' + err)
    print('exectest_be: %(pass)d passed, %(fail)d failed, %(xfail)d xfail, '
          '%(skip)d skipped' % counts + ' (assembled with %s)' % ('dasm and clang' if tool == 'both' else tool))
    print('exectest_be: QEMU log %s' % os.path.relpath(os.path.join(WORK, 'qemu.log'), ROOT))
    return 1 if counts['fail'] else 0


if __name__ == '__main__':
    sys.exit(main())
