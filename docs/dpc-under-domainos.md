# dpc under Domain/OS on SAU 31

2026-12-20.  The owner asked that the compiler technology we use runs both
inside Domain/OS and outside.  This note costs three ways to bring dpc's
binary there.  Nothing here is started: the owner decides first.  SAU 31's
native user code is described in `../source/docs/sau31-native-user.md`.

**In short.**

- Recommended: **(a)**, dpc stays in Rust and is cross-compiled on the Mac.
- A Rust routine, built by the installed rustc 1.83 for big-endian data and
  4-byte pointers, was called from Pascal and ran on the emulated Pi 4 of our
  tests.  It gave the Mac's results.
- A full port of Rust's standard library is not needed.  dpc uses little of it.
- Native libc does not have to come first.  Source's steps 1 to 3 do.
- dpc alone is not enough: the assembler and a linker have to come along.

## What dpc is

| | |
|---|---|
| size | about 80,000 lines without comments and tests, 45,000 of them the m68k back end |
| other people's code | none: no crate from outside |
| `unsafe` code | none |
| memory for a unit of the kernel | 17 MB in all, measured on one |
| program file | 5 MB on the Mac |

From the system it needs:

- the arguments, two environment variables, the working directory, the path of
  its own program;
- reading whole files, finding whether two paths are one file, writing one
  output file;
- messages to the error stream, an exit status;
- one thread.  It is there only to get a stack of 64 MB.

`HashMap` is used in many places.  The order of its entries already differs from
run to run, so nothing in the output may depend on it.

## (a) Cross-compiled from the Mac

### What was tried

In scratch, with the stock compiler (which needs `RUSTC_BOOTSTRAP=1` for
this):

1. `core` and `alloc`, Rust's library without an operating system, compile for
   `aarch64_be-unknown-linux-gnu_ilp32`.
2. A small program with strings, formatting, vectors, an ordered map, shared
   pointers and 64-bit arithmetic compiles with them.  Its relocations are
   those that our own code has already.
3. `rustc`'s objects for this target are ELF32.  Ours are ELF64, and `ld.lld`
   refuses the ELF32 one.  Writing assembly text and assembling that as ELF64
   works.  clang did it; `dasm` was not tried.
4. Linked with a Pascal module from dpc, it ran under the SAU 31 PROM in QEMU
   and printed what the same source prints on the Mac.

Not tried: dpc itself, anything under Domain/OS, the loader.

### The design

**Do not port `std`.**  A port means a fork of its system layer, carried along
with every Rust version, for a dozen functions.  Instead:

1. **A crate for the system** holds the dozen functions.  On the Mac they call
   `std`.  The rest of dpc uses only `core` and `alloc`, with paths as plain
   strings and ordered maps in place of `HashMap`.
2. **On Domain/OS a small Pascal module supplies them**, compiled by dpc:
   `ios_$`, `name_$`, `rws_$alloc_heap`, `pgm_$get_args`, `ev_$get_var` and the
   like.  dpc then writes the import cells and descriptors, and Rust calls plain
   routines in the same image.  Rust needs to know nothing of section 6 of
   source's note.
3. **The main program is Pascal**, and calls Rust.  This was the form of the
   trial.
4. **Errors inside the compiler** end with a message and a status.  Today they
   are caught and reported; without unwinding, the report has to be made before
   the program ends.
5. **The target**: `aarch64_be`, ILP32, `x18` reserved, static.

### What has to come first

```
source: EL0 and system calls  ->  descriptors  ->  the loader takes an element
                                                       |
dpc: descriptors, cells, program  ---------------------+--> dpc runs there
```

While the libraries are still 68k code, native dpc can call them through the
change of kind.  So neither native libc nor the C compiler is needed first.

Two points that source's lead answered (2026-12-20, from reading; not tried):

- **The stack** is no obstacle.  A first stack has 256 KB, but an image can say
  how much it wants: the COFF element carries the size (`coff_$sri_stack_size`),
  and `pgm` maps an area of that size, with a guard at each end, and calls the
  program on it.  Faults, cleanup handlers and tracebacks work there.  The
  element tool writes dpc's 64 MB; dpc does nothing.
- **The size** is no obstacle either: a process has 948 MB for programs, data
  and stacks.  Open: how well 17 MB of data and a deep stack do in the memory
  the system gets, and what backs the pages on the disk.

### Steps

1. The system crate, on the Mac.  The kernel's output must not change.
2. `core` and `alloc` only, in all other crates.
3. Build for the Pi; run dpc in the PROM with a file held in memory, and
   compare its output with the Mac's for all test programs.  This needs nothing
   from anyone.
4. The Pascal module for Domain/OS, and the main program.
5. The element, the loader, the first compilation in a shell.
6. The assembler and the linker.

Steps 1 to 3 are the bulk of the work in dpc, and most of it is mechanical.

### The rest of the chain

dpc writes assembly text.  To make a program inside, one also needs:

- **`dasm`**, the assembler: Rust too, 18,000 lines with comments, and from its
  manifests no outside crates.  The same way serves, with the same system
  crate.
- **a linker**: we use `ld.lld` and `m68k-elf-ld`.  They will not come along.
  The program that makes the element reads relocations already and could link,
  but it would have to take several objects and resolve names between them; not
  to be counted on yet.  For m68k programs Apollo's `bind` is there, but it
  wants Apollo's objects, not ELF.  Open, and shared with source.

### Needs, risk

- **source**: its steps 1 to 3, the native form of the call that changes the
  stack, the element tool with the stack size.
- **domain-assembler**: the same change for `dasm`.
- **domain-c**: nothing.
- **sau31-prom**: nothing new; its test machine as today.
- **Main risk**: the target is little used.  Rust gives no guarantee for it, and
  a wrong instruction would be ours to find.  Step 3 shows this early and at a
  large scale.

## (b) Rewritten in Domain Pascal

### What it means

1. Freeze dpc's behaviour, or make every change twice.
2. Containers, strings, formatting and memory by hand: growing arrays, maps,
   text buffers, regions that are freed at once.
3. Lexer, parser, semantic phase: about 13,500 lines of Rust.
4. The intermediate form and its lowering: about 18,000.
5. The aarch64 back end: 3,300.  This much would compile for SAU 31 on SAU 31.
6. The m68k back end: 45,000.
7. The driver.

**Bootstrap.**  The Rust dpc compiles the Pascal one; that one compiles itself;
the second and the third must be identical.  The Rust dpc stays as the
reference, and every unit of the kernel and every test must give the same text
from both.  That gate is strong and cheap to run.

### What Domain Pascal lacks

| dpc's Rust uses | in Domain Pascal |
|---|---|
| 121 types that are one of several shapes, 2,000 `match`es, checked to be complete | variant records and `case`, with nothing checked |
| growing arrays, maps, strings of any length | to be written; a map once for each type of key |
| `map`, `filter` and the like, 3,000 times | loops |
| memory freed by itself | `new` and `dispose` by hand |
| 64-bit integers for constants | only dpc's own `integer64`, and not on the m68k |
| errors as values that cannot be forgotten | status parameters |

### Effect, needs, risk

- It would take the whole of the queue for as long as it lasts.  The m68k back
  end still changes daily to follow the image; this would have to stop, or be
  done twice.
- It does run on every Apollo, not only on SAU 31, except for 64-bit integers.
- It needs native Pascal programs, as (a) does, and nothing more from others.
- **Main risk**: the rewrite brings errors into code that is right today, above
  all where Rust checks and Pascal does not.

It has a charm of its own, a Pascal compiler in its own language.  As a way to
the owner's aim it costs far more than (a) and gives the same.

## (c) The m68k target of rustc

`m68k-unknown-linux-gnu` is in the same list, and `core` and `alloc` compile
for the 68010 and the 68020.  The small program compiles too.  **It did not
link.**  LLVM writes 131 references relative to the program counter with a reach
of 32 KB, data included, and its `code-model` option does not change that.
Even the small program was too far apart for it; dpc is megabytes.

- **What it would take**: correct LLVM's m68k back end, or rewrite its assembly
  text: long branches and absolute addresses.  Then the system crate with a
  Pascal module for the m68k, and Apollo's object format.
- **What it would give**: dpc on real Apollos (68020 and up), and on SAU 31
  before native programs exist, interpreted and slow.
- **Main risk**: LLVM's youngest back end.  Nothing of its code has run here.

Not worth it for SAU 31.  For real Apollos it is a small project of its own,
which can wait until (a) has made the system crate.

## Bearing on C

- A C front end in Rust on dpc's form goes the same way as dpc.
- domain-c's front end is Pascal and C.  Inside Domain/OS it can run as 68k code
  at once, and natively when its target has a run time.  Outside it needs the
  emulator.  Either answer fits the owner's aim.
- The tree reader and the lowering are Rust in dpc in both cases.

## Recommendation

**(a)**, with steps 1 to 3 first: they depend on nobody, keep the Mac's dpc as it
is, and end with dpc's own output from the emulated Pi compared byte for byte.
Not (b).  (c) only if dpc on real Apollos is wanted for its own sake.
