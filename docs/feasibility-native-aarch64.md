# Feasibility: booting Domain/OS natively on aarch64, the compiler section

Written for the feasibility study the owner asked for on 2026-12-12
(orchestrator epic phoebus-e0i; this section is the compiler's part, bead
domain-pascal-3t4v; ../source leads the study).  It is analysis only:
nothing here is implemented, and every size is a rough estimate.

The question is what dpc would need to compile the Domain/OS kernel,
which ../source has reconstructed as 2529 Pascal units plus hand
assembly, for an aarch64 machine such as a Raspberry Pi, either as a
program hosted on Linux or on the bare machine.

Where this document counts kernel code, it counts ../source's
`domain_os/**/*.pas` as of 2026-12-12, with `{...}` comments removed.
The counts are by pattern and approximate.

## Where dpc stands

dpc has two backends (`docs/aarch64.md`):

- **m68k** reproduces Apollo's compiler.
- **aarch64** compiles correct code for **macOS user mode only**, with
  Mach-O output.  The owner's choices for it (2026-11-12):
  - pointers are 8 bytes, native addresses;
  - data is little-endian;
  - calls follow Apple's arm64 ABI.

  It passes the 283 exec tests.  It refuses `disable`, `enable` and
  `set_sr`, and transfers between pointers and `integer32`.

The front end and the IR are target-independent: the layout rules are
the language's, and the target supplies the pointer size, the
argument-slot rules and the byte order.

## 1. What the aarch64 backend lacks beyond macOS user mode

### 1.1 ELF output

The Mach-O-specific parts of `crates/dpc-aarch64/src/emit.rs` (2938
lines) are few and local:

- the section names (`__TEXT,__text`, `__DATA,__data`, `__DATA,__const`);
- the leading underscore on symbols (`sym()`);
- six `@PAGE`/`@PAGEOFF`/`@GOTPAGE` relocation spellings, which become
  `:lo12:` and `:got:` in GNU as;
- the DWARF section names in `dwarf.rs`;
- the `_main` wrapper.

**Size: small**, a few days with tests.  This is a target-description
switch, not new code generation.

### 1.2 A Linux user-mode triple (`aarch64-unknown-linux-gnu`)

This is for a kernel hosted as a Linux process.  It needs ELF (1.1),
plus the places where Apple's ABI differs from standard AAPCS64:

- **Stack arguments** go in 8-byte slots, not Apple's packed ones.  This
  is the existing `Target::packed_stack_args` switch.
- **Narrow arguments:** AAPCS64 does not make the caller extend them.
  dpc's callee extends anyway, so only calls from C need checking.
- **x18** is free on Linux.  dpc never uses it, which stays correct.

The run time (`runtime/aarch64/dpcrt.c`, 361 lines of C over libc) builds
unchanged for Linux.

**Size: small to medium**, about a week with the exec tests running on
Linux.

The hosting layer itself is not compiler work: the MMU becomes `mmap`,
interrupts become signals, and devices become files.

**Linux allows mappings below 4 GB, macOS does not.**  This matters for
section 2.3: 4-byte pointers work in a Linux process, as they do on bare
metal.

### 1.3 A bare-metal, freestanding target (`aarch64-none-elf`)

Compiler work:

- **No libc.**  The kernel needs none of the run time's I/O.  What it
  needs is small:
  - the non-local `goto` (`PAS_$NLG2`).

  It does not need `PAS_$NEW`/`PAS_$DISPOSE`: the kernel's Pascal never
  calls `new` or `dispose` (checked by ../source, 2026-12-12).

  The run time would split into a freestanding core (assembly or
  freestanding C) and the hosted part over libc.  The m68k kernel's
  M$ARITH has no counterpart, because aarch64 multiplies and divides
  natively.
- **Privileged built-ins.**  `disable` and `enable` lower naturally to
  `msr daifset, #2` and `msr daifclr, #2`.  `set_sr` cannot be lowered
  faithfully (section 4).
- **Addressing.**
  - Code is already position-independent: data is reached with
    `adrp`/`add`, PC-relative within ±4 GB.
  - Other units' data goes through the GOT, which a static bare-metal
    link resolves.  A switch to address every symbol directly would
    drop the GOT (small).
  - Absolute objects (`[device]` records at fixed addresses) are placed
    by the linker script, as on the m68k.
- **Exception vectors, boot entry, MMU set-up, context switch** are
  hand assembly, not compiler work (section 4).

**Size: medium** for the compiler part, one to two weeks.  The assembly
and the board support are the larger part of the project, and belong to
../source.

### 1.4 Position independence

Nothing extra is needed for a kernel.  Code is PC-relative already.  A
kernel linked at a fixed address (the m68k kernel is) needs no GOT
indirection at all.  User-mode programs relocated at load would keep
dpc's GOT form.

### 1.5 How the run time would split

| Part | Hosted (Linux, macOS) | Bare metal |
|---|---|---|
| text I/O, files (`PAS_$WRITE`, `PAS_$OPEN`, ...) | libdpcrt over libc | not needed by the kernel |
| `new`/`dispose` | malloc | not needed: the kernel never calls them |
| non-local `goto` (`PAS_$NLG2`) | libdpcrt | the same few instructions, in assembly |
| reals (libm calls) | libm | not needed by the kernel |
| integer arithmetic | inline | inline (no M$ARITH) |

## 2. Layout and byte order

### 2.1 What the kernel's data assumes

- **Big-endian bytes.**  This covers integers in records, and records
  whose variants overlay an integer with smaller fields.
  `status_$t` is the pervasive case (2988 references in 1506 units):
  - code compares `st.all` with constants written as one 32-bit image;
  - other code reads and writes `fail`, `subsys`, `modc` and `code`
    separately.

  On a little-endian target the two views disagree.  `docs/aarch64.md`
  records this: there, `code` is the high half of `all`.
- **External formats** fixed by data that outlives the machine:
  - disk structures: VTOCEs, directories, volume labels, the BAT;
  - network headers.

  These must keep the m68k bytes to read existing volumes and to talk to
  other Apollo nodes.
- **Sets** are big-endian bit strings (ref 3.9.3).  The aarch64 backend
  keeps that image for sets larger than 4 bytes, but treats 1-, 2- and
  4-byte sets as native integers.  Their bytes differ from the m68k's
  on disk and on the wire, though their members read the same in memory.
- **Packed records** (236 declarations in 85 units).  The aarch64
  backend already keeps the reference's byte image of packed fields,
  swapping each field's unit around the access (`rev16`, `rev`).
- **Word alignment** (ref 3.10.5): 16-bit alignment for fields, with
  1988-era record sizes.  dpc keeps this on every target, so offsets
  match the m68k's except where a pointer's size differs (2.3).

### 2.2 The options

**(a) Byte-order attributes, swapping at access.**

The idea is a type or field attribute (e.g. `[big_endian]`) that makes
loads and stores of an integer, set or pointer field swap bytes.  dpc
already swaps for packed fields, so the IR and backend support is
partly there.

Pros:
- native order everywhere else;
- devices, firmware and C code stay little-endian;
- the toolchain and Linux are unaffected.

Cons:
- every external-format type, and every in-memory overlay type such as
  `status_$t`, must be found and annotated;
- a missed one is a silent bug, which a dpc check can mitigate (section 3);
- it is a language extension, which needs the owner's approval
  (CLAUDE.md 2.2).

Size: **medium to large**, two to four weeks for the front end, IR,
aarch64 backend and tests, plus the source audit.

**(b) A big-endian aarch64 target (`aarch64_be`).**

ARMv8 cores can run data big-endian (SCTLR_ELx.EE/E0E).  The Raspberry
Pi 4's and 5's cores (Cortex-A72, A76) implement it.  GNU binutils and
GCC and LLVM support `aarch64_be-none-elf`, and QEMU emulates it.

Pros:
- every record, overlay, set and disk or network format means what it
  does on the m68k, with no source change for byte order.

Cons:
- firmware and devices are little-endian, so every device access swaps
  (drivers are new for the Pi anyway);
- Linux user mode is effectively unavailable (big-endian userland is
  rare), so this suits bare metal only;
- the toolchain path is less travelled.

Compiler size: **medium**, one to two weeks.  The backend's byte-order
assumptions (register-sized sets as little-endian integers, the packed
field swaps, constant emission) become a target parameter.

**(c) 4-byte pointers in records.**

This is independent of (a) and (b), and is covered under section 2.3.

### 2.3 Pointer size

Domain/OS is a 32-bit system: its address space, its records and its
code all assume 4-byte addresses (section 3).  dpc's front end already
takes the pointer size from the target (4 on the m68k, 8 on aarch64).
An aarch64 target with **4-byte pointers** would:

- keep every record's layout and size as on the m68k;
- make the 609 `integer32(...)` and 166 `univ_ptr(...)` transfers legal
  again (ref p. 4-197 needs equal sizes);
- need the kernel and its data mapped below 4 GB.  That holds on bare
  metal, where the kernel builds its own page tables, and in a Linux
  process (1.2), but not on macOS, which is why the owner chose 8 bytes
  there.

In the backend, a pointer is loaded with `ldr w` and zero-extended, and
stored with `str w`.  Registers still hold 64-bit addresses.  Calls to C
pass them zero-extended.

Size: **medium**, one to two weeks, mostly tests.

### 2.4 Recommendation

**For a native boot: 4-byte pointers (2.3) together with a big-endian
data target (2.2 b).**

- This reproduces the m68k's data model exactly: layouts, overlays,
  sets, and disk and network bytes.
- The kernel's source changes are limited to what is truly
  machine-specific (section 4).
- The cost is confined to new code that has to be written anyway:
  - device access in the new drivers swaps bytes;
  - the boot code switches the core to big-endian before any Pascal
    runs.

**If a Linux-hosted kernel is the first step,** big-endian is not
available there.  Use 4-byte pointers with (a), limiting the attribute
to the external-format and overlay types that dpc's check (section 3)
finds.  The same annotated source would also build for a big-endian
bare-metal target later, where the attribute does nothing.

Either way, keep 8-byte pointers only for code that must share memory
with a 64-bit C world.  The kernel does not.

## 3. Type sizes: what kernel code assumes, and what dpc can flag

What the kernel assumes:

- **`integer` is 16 bits and `integer32` is 32 bits** on every target
  (ref 3.2.1).  dpc never changes that.
- **Addresses fit in an `integer32`.**  The kernel's Pascal has 609
  `integer32(...)` transfers (262 units) and 166 `univ_ptr(...)`
  transfers (89 units).  These do arithmetic on addresses, hash them,
  and store them in integer fields.
- **A pointer field is 4 bytes in record sizes** that other code or data
  depends on: page-sized tables, arrays sized by division, and layouts
  shared with hand assembly.
- **Shifts and masks of addresses** (637 `lshft`/`rshft`/`arshft` in 223
  units, not all on addresses) assume 32-bit values.

With 4-byte pointers (2.3), all of this compiles as it is.  With 8-byte
pointers, each transfer needs `PtrInt` (dpc's `include/ptrint.ins.pas`)
and each pointer-sized record needs review.

What dpc can check, for either choice:

- **Unequal-size transfers.**  dpc already refuses a type transfer
  between types of unequal size, which lists every pointer-to-integer
  site for a target with 8-byte pointers.
- **A portability report** (a new check option, small: a few days),
  listing per unit:
  - transfers between pointers and integers;
  - variant records whose variants overlay an integer with smaller
    fields (the byte-order hazards of 2.1);
  - integer and set fields of types used in disk or network I/O, by
    name or by an attribute (feeding 2.2 a);
  - `[device]` records and fixed addresses;
  - `disable`, `enable` and `set_sr` sites with their constants;
  - `sizeof` of types that contain pointers.

## 4. 68k-specific constructs: compiler work or source change

Domain Pascal has no inline assembly.  The kernel's machine-specific
code is either hand assembly or a few built-ins.

| Construct | Where | Compiler or source |
|---|---|---|
| Hand assembly: trap and interrupt entry, context switch, MMU, `ML_$` locks, FIM, M$ARITH | 53 `.s` files, about 70,000 lines, in SAU2 alone | **Source**: rewritten for aarch64 (M$ARITH dropped) |
| Traps (`trap #n`, the SVC calls into the kernel) | the hand-written stubs and the FIM | **Source**: `svc #n` and a new system-call convention |
| A5 module data | a codegen convention, not in the Pascal (5 mentions in 3 units, comments) | **Neither**: aarch64 addresses module data with `adrp` |
| Register-held globals | none known in the Pascal; only the hand assembly keeps state in registers | **Source**, with the assembly |
| `disable` / `enable` | 16 and about 334 sites (34 units) | **Compiler**, small: `msr daifset`/`daifclr` |
| `set_sr(new)` | 30 sites (13 units), taking 68k SR images (`16#2700`) | **Source** (recommended): an interrupt-level API in assembly, e.g. over the GIC's priority mask.  A compiler mapping of SR images to DAIF/PMR is possible, but would hide a policy in the compiler |
| `[device]` records at fixed addresses | 107 references (42 units) | **Source**: the Pi's peripherals differ; the new drivers declare their own |
| Cleanup handlers (`pfm_$cleanup`, `fim_$cleanup`), non-local `goto` | the FIM in assembly; `options(abnormal)` | **Source** for the handler's register save and restore (assembly).  The compiler side exists: the aarch64 backend keeps every frame object in memory, and the non-local `goto` works |
| Memory ordering for devices | none on the m68k | **Source**, through barrier routines in assembly, unless the owner approves barrier built-ins |
| Bit numbering of sets and packed fields | everywhere | **Neither**, if big-endian data is chosen (2.4); otherwise covered by (a) |

## 5. Rough sizes

These are estimates for the compiler only, in working weeks of one
agent, with tests:

| Item | Size |
|---|---|
| ELF output (1.1) | small: under 1 week |
| Linux user-mode triple (1.2) | small to medium: about 1 week |
| Bare-metal target: freestanding run-time core, `disable`/`enable`, direct symbol addressing (1.3) | medium: 1-2 weeks |
| 4-byte pointers on aarch64 (2.3) | medium: 1-2 weeks |
| Big-endian data target (2.2 b) | medium: 1-2 weeks |
| Byte-order attribute, if chosen instead (2.2 a) | medium to large: 2-4 weeks, plus the source audit; needs the owner's approval as a language extension |
| Portability report (3) | small: under 1 week |

For the recommended path (ELF, bare metal, 4-byte pointers, big-endian
data, the report), that is **about five to eight weeks of compiler
work**.  A hosted Linux step first adds about a week, and the attribute
route of (a) if it is wanted there.

The kernel-side work in section 4 is not counted here.  It is larger:
70,000 lines of hand assembly to replace, the new drivers, and the boot
code.
