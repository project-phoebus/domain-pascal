# The aarch64 targets

The owner started this backend on 2026-11-12 so that Domain Pascal can be
compiled to run in user mode on an Apple-silicon Mac (CLAUDE.md 1 and
4.5; epic bead domain-pascal-gamq).  It is the first target besides the
m68k, and the first step towards retargeting Domain/OS.

It has two targets.  Most of this document describes the first,
`arm64-apple-darwin` (Mach-O, macOS user mode).  The second,
`aarch64_be-apollo-domainos` (big-endian freestanding ELF, for the
native Domain/OS port), is described in its own section,
"aarch64_be-apollo-domainos" below, by its differences from the first.

Unlike the m68k backend it reproduces nothing of Apollo's: it aims at
correct code.  The exec tests are its gate ("Tests" below).

## Use

```
dpc --target=arm64-apple-darwin -o m.s m.pas
clang -arch arm64 -c m.s -o m.o
clang -arch arm64 m.o $(dpc --print-runtime=arm64-apple-darwin) -o m
```

`--target` takes an LLVM-style triple (owner, 2026-11-12).  Supported:
`m68k-apollo-domainos` (the default), `aarch64_be-apollo-domainos`
(below) and `arm64-apple-darwin`, the
canonical name, as Apple's tools spell it (owner, 2026-11-27); it may
also be spelt `aarch64-apple-darwin`, `aarch64-apple-macos` or
`arm64-apple-macos`, with an optional OS version
(`arm64-apple-macos14.0`).  `--print-runtime=` takes the same triples.
Other triples (`aarch64-unknown-linux-gnu`, ...) are refused until their
backends exist.  A `program` gets a `_main` that calls its body and
returns 0.
`-g` adds DWARF line information ("Debug information" below).

## The owner's decisions (2026-11-12)

- **Pointers are 8 bytes**, native addresses.  macOS keeps the low 4 GB of
  a 64-bit process unmapped, so 4-byte pointers were not an option
  without offsets from a base.
- **Data is little-endian.**
- **Calls follow Apple's arm64 ABI**, so Pascal and C call each other
  directly.  Owner, 2026-11-27: explicitly including the hidden result
  pointer in x8 and reals passed through routine pointers ("Apple's
  arm64 ABI" below).

## Target description (`dpc_aarch64::Aarch64`)

| Question | Answer |
|---|---|
| pointer size | 8 |
| argument slot | 8 bytes each; slot k is register xk for k < 8, then the stack, packed (`Target::packed_stack_args`) |
| first argument | x29+16 (the callee stores its register arguments there); for a function whose result goes through the hidden address, that address's home (from x8), the arguments after it |
| `val_param` limit | 4 bytes, as on the 680x0 (ref 5.5.7, p. 5-19); a pointer still goes by value (`dpc-sema` `param_conv`). **Uncertain**: the reference gives no figure for another target. |
| function results | ordinals, sets of 1 word or 2, pointers and `integer64` in x0/w0 (`dpc-sema` `result_reg`); a single or a double in s0/d0; a record or array as C returns a struct ("Record results"), whatever the routine options (`Target::native_record_results`) |
| record arguments | Pascal's own conventions (by address, or by value up to 4 bytes under `val_param`), except under `c_param`, where a record goes as C passes a struct ("Records by value"; `Target::c_param_record`) |
| real arguments | by value under `val_param` (a single or a double), in v0-v7 apart from x0-x7 (`Target::fp_arg_registers`), the stack past them |
| predeclared `_ISP__M68K` etc. (ref 4.7, p. 4-46) | all false (`-config` may set `isp_$m68k` and `_ISP__M68K`, each by itself, for the SR10 record forms of Apollo's inserts; bead domain-pascal-v1dck); dpc's own `_PTR__64` true, `_PTR__32` false (docs/reference-clarifications.md) |
| byte order | little-endian |
| a main program's external variables | by symbol, not through cells below a data base |

## Data layout

The front end's layout rules are unchanged (sizes, alignment, record
offsets), except that a pointer takes 8 bytes.  Byte order:

- **Integers, pointers, reals** are little-endian.
- **Register-sized sets** (1, 2 or 4 bytes) are integers whose bit k is
  member k, so they are little-endian too: a `set of 0..15` holding [0]
  is the bytes `01 00`.
- **Larger sets** keep the language's byte string (ref 3.9.3, Figure
  3-6): member k is bit k mod 8 of byte `(bits-1-k) div 8`.
  A register-sized set in an operation with a larger one, or assigned to
  one, is taken a byte at a time, its bytes reversed (`dpc-ir`
  `native_set_operand`; exec test `set_widen`).
- **Packed records' bit fields** keep the reference's byte image (ref
  3.10.7, "left to right within bytes and then by increasing byte
  address"): the backend reads a field's unit, reverses its bytes (`rev16`,
  `rev`), extracts or inserts, and reverses back.  A unit read as a
  native little-endian integer would not do: a 12-bit field read through
  a word unit would then overlap a 4-bit neighbour read through a byte
  unit.  A whole-byte or whole-word field of a packed record is an
  ordinary little-endian integer.
- **Strings and arrays of char** are bytes, as anywhere.

Consequence (accepted with the choice of little-endian): a variant record
that overlays an integer with smaller fields reads differently from the
m68k.  `status_$t`'s `all` against `fail`/`subsys`/`modc`/`code` is the
important case: on aarch64 `code` is the high half of `all`, not the low
one.  tests/exec/record_results.pas shows it.

## integer64 and PtrInt

Owner, 2026-11-12: a portable way to keep an address in an integer.

- **`integer64`** is a predeclared type of dpc's, not in the reference: a
  64-bit signed integer, 8 bytes, word aligned as a field (as `double`).
  It is checked on every target; the m68k backend refuses code that
  computes with one (`dpc_m68k::emit`, "not supported on m68k"), though a
  variable of it and its initial value are laid out.
  - An integer constant beyond 32 bits is an `integer64` (the reference's
    3.2.3 and 3.4 make it invalid); a based constant of up to 32 bits keeps
    the reference's reading as a 32-bit pattern (`16#FFFFFFFF` is -1), a
    wider one is a 64-bit pattern.  Constant folding beyond 64 bits is an
    error.
  - An operation with an `integer64` operand is 64-bit (as ref 4.3.1
    widens 16-bit operands to 32); `lshft`, `rshft`, `arshft`, `xor`,
    `&`, `!` and `~` work on all 64 bits; `firstof`/`lastof` are -2**63
    and 2**63 - 1.
  - It goes by value under `val_param`, filling an argument slot, and a
    function returns it in x0.
  - `write` prints it (format kind 11, dpc's own, read by the aarch64 run
    time only).
- **`PtrInt`** (named `PointerInt` until the owner renamed it,
  2026-11-26; no alias kept: nothing outside this repository spelled
  it) is declared in dpc's include file
  `include/ptrint.ins.pas`: `integer32` under `%if _PTR__32`,
  `integer64` otherwise.  A type transfer between it and a pointer is
  always of equal sizes.  Use it with `-I include` and `%include
  'ptrint.ins.pas'`.

Test: `tests/exec-a64/integer64.pas` (aarch64 only).

## Code generation (`crates/dpc-aarch64/src/emit.rs`)

A tree-walking code generator over the IR, with no optimisation:

- Expression values live on an evaluation stack of the callee-saved
  registers x19-x28, so they survive calls; a routine saves those it
  uses.  Past ten entries the stack rotates: entry k takes entry k-10's
  register, that value pushed on the machine stack and popped back with
  entry k (bead domain-pascal-y6oz; exec test `deep_expr`).
- A value of 1, 2 or 4 bytes is held in the 32-bit view of its register,
  sign- or zero-extended to 32 bits by its type; a pointer in the 64-bit
  view.  A word or byte operation wraps at its width, except a word `*`,
  whose product is 32 bits (the m68k's `muls.w`; the IR relies on it,
  tests/exec/abs_more.pas).
- Shifts take their count mod 64 on the operand extended to 64 bits, as
  the m68k's register shifts do (a longword shifted by 32 is 0).
- Every frame object stays in memory at `dpc-sema`'s offset from x29.

Frame, from high addresses down:

```
caller's frame:  stack arguments 9.. (at x29+16+8*8 ..)
callee:          register arguments 1..8, stored at entry (x29+16 ..)
                 saved x29, x30                       <- x29
                 dpc-sema's locals (negative offsets)
                 `with` temporaries, the static-link home
                 locals beyond the frame (`big_locals`)
                 saved x19..x28                        <- sp
```

- **Calls**: arguments are evaluated right to left (where the m68k pushes
  them), then moved to x0-x7; past the eighth they follow Apple's arm64
  convention, each on the stack at its natural size and alignment,
  packed, the area rounded to 16 (`Target::packed_stack_args`; dpc-sema
  lays a callee's parameters out the same way; bead domain-pascal-z796).
  The area is reserved first and each stack argument stored as it is
  computed.  A value argument of less than 32 bits is extended to 32, as
  Apple's ABI asks (tests/exec-a64/stack_args.pas: C and Pascal calling
  each other with twelve small arguments).  Ten or more arguments for
  registers (or operands of one sequence of floating point words) would
  share registers of the evaluation stack: they are then staged in the
  stack area as they are computed and loaded into their registers right
  before the call.  Past ten entries the evaluation stack keeps the
  rotated values in frame slots below the register saves, never on the
  machine stack, so `sp` stays on the stack arguments
  (tests/exec-a64/many_args.pas).
- **Nested routines**: the static link travels in x15 and is kept in a
  frame slot; deeper frames are reached through each routine's link slot
  at x29-8 (`dpc-ir`'s `link_slot`).
- **Module data**: each data area is a local label in `__DATA,__data`
  reached with `adrp`/`add`; other units' objects through the GOT.
  Overlay sections (ref 3.14) are common symbols, or defined by the unit
  that initialises them.
- **Constants by address** go to `__DATA,__const`.
- **`for` loops** compute their bounds as 64-bit integers (an unsigned
  word bound unsigned, ref 4.3.3 and reference-clarifications question
  32) and count their passes, as the m68k's `dbf` does; the index is
  stepped after each pass and is one past `to` after a normal end.
  Every integer bound, constant or not, is compared at its own value,
  whatever the index's type (ISO 7185 6.8.3.9; owner, 2026-12-19:
  reference-clarifications, "For bounds outside the index's type";
  `Target::exact_for_bounds`, bead domain-pascal-741l): a longword bound
  of an `integer` index whole, a word sum, difference or negation formed
  in more than 16 bits (`bound64`).  A type transfer written in the bound
  is part of its value: `integer(len - 1)` is a signed word there too
  (`lower.rs` `transfer`, bead domain-pascal-0rebz; exec test
  `for_transfer`).  A signed run-time longword against one of
  `0..2147483647`: both widened by the sign, so the same bits outside the
  subrange are the same value (bead domain-pascal-vhiay; exec test
  `for_long_unsigned`).  The m68k takes words there, as the
  original compiler does (codegen-patterns 7.4).  The index keeps its
  width, so in a pass beyond its type it holds the low bits.  Exec test
  `exec-a64/for_exact`.
- **An array index** is extended to the 64-bit address by the sign of its
  32 bits, whatever its type (bead domain-pascal-60gt5; exec test
  `index_before`): the m68k forms addresses in 32 bits, so an element
  before the array is before it there too.
- **Copies** go forward a longword at a time, like `move.l (An)+,(Am)+`,
  so an overlapping copy gives what it gives on the m68k.  A string
  constant assigned to an array of char is blank-padded (ref p. 4-204).

- **Reals** (owner 2026-11-26, bead domain-pascal-s6tc): the IR
  expresses real arithmetic as calls of the m68k's floating point
  interpreter (`Callee::Fpp`: operation words, operands in use order).
  The aarch64 emitter translates each word into the floating point
  registers: SA (the single accumulator) in s16, DA (the double) in
  d17, an operand in s18/d18; `_i` constants from the words (big-endian
  there), memory operands native singles and doubles; a conversion to an
  integer (`fcvtzs`) or a compare's sign (-1, 0, 1) in w0; `**`, `exp`,
  `ln`, `sin`, `cos`, `arctan` call libm (`powf`/`pow`, ...), both
  accumulators kept on the stack around the call.  Semantics as the m68k
  exec runner's emulation.
- **Reals at calls** (Apple's convention): a real value parameter (a
  single, or a double: reals go by value under `val_param` on this
  target, as pointers do) takes v0-v7, counted apart from the integer
  arguments' x0-x7 (`Target::fp_arg_registers`; dpc-sema's layout); the
  callee stores it at entry to its home, a frame object of dpc-sema's
  (`PendingObject::FpHome`), so nested routines reach it as any other
  (`Function::fp_params`; tests/exec-a64/fp_uplevel.pas).  A real
  result comes back in s0/d0 (`Function::real_result`; a double result
  is a register result here, `result_reg`).  Every call carries its
  convention in `Call::abi` (`dpc_ir::CallAbi`: which arguments are
  reals in v registers, a real result, a record result, records by
  value), a routine's from its heading and a call through a routine
  pointer's from the pointer type's signature, so a call through a
  pointer passes and returns reals as a direct call does (owner,
  2026-11-27).  Inside the code a real is its bits in an integer
  register (a double's in an x register, `Width::Quad`).
  tests/exec-a64/fp_args.pas calls a C routine with two doubles, a
  single and an integer; tests/exec-a64/fp_pointers.pas calls C and
  Pascal functions through pointers, and C calls Pascal functions
  through pointers, doubles and singles both ways.

- **Record results** (Apple's convention; owner, 2026-11-27): a function
  returning a record or an array uses the front end's hidden result
  form, except a 4-byte one that is no homogeneous floating point
  aggregate (HFA), which comes back in w0 as on the m68k; the backend
  then follows AAPCS64 B.6/C.8 as Apple does:
  - an HFA (a record or array made only of singles, or only of doubles,
    end to end; `TypeTable::float_aggregate`) of up to four members comes
    back in s0-s3 or d0-d3;
  - any other of 16 bytes or less in x0, or x0 and x1;
  - a larger one in memory, at the address the caller passes in x8, the
    indirect result register, apart from the arguments.

  The callee keeps the address in a home of its own at x29+16, before
  the integer registers' homes (dpc-sema moves those up a slot and the
  stack arguments past the homes' area); it stores x8 there, or for a
  result in registers the address of a place in its own frame, from
  which it loads the result registers at the end.  The caller passes its
  temporary's address in x8, or stores the result registers into the
  temporary, byte for byte, after the call.  A call through a routine
  pointer returns a record the same way (`Signature::result_reg`).
  tests/exec-a64/record_results_c.pas: C and Pascal exchange 6-, 12-
  and 20-byte records and two HFAs both ways, directly and through
  pointers, with nine integer arguments beside x8.

- **Records by value** (`c_param`; owner, 2026-11-27): the reference
  makes `c_param` the option for C ("pass all record data types by
  value rather than by reference ... Any Pascal procedure that calls or
  is called by a C program must use the c_param option", ref 5.5.12,
  p. 5-21), so under it a record argument goes as C passes a struct
  (AAPCS64 B.3, C.10-C.15; `Target::c_param_record`): an HFA of up to
  four members in that many v registers; any other of 16 bytes or less
  in one or two x registers, its bytes in order; when the registers run
  out, the record goes on the stack (8-byte aligned, or at an HFA's
  members' alignment) and no later argument of its class takes a
  register; a larger record by reference: the caller passes the address
  of a copy it makes, which the callee may change, and a Pascal callee
  copies it again (the reference's local copy).  The caller copies the
  record's bytes into its stack area and loads the registers from there
  (`dpc_ir::ArgAbi::Record`); the callee's home for registers is the
  integer registers' homes, which are consecutive, or a frame object
  for an HFA.  Without `c_param` Pascal's own conventions hold (a record
  by address; under `val_param` one of 4 bytes or less by value, as the
  integer of its bytes): C sees a pointer, or a 4-byte struct.
  tests/exec-a64/record_args_c.pas: 6-, 12- and 20-byte records and two
  HFAs, both ways, and calls that run out of x and v registers.

- **Non-local `goto`** (ref p. 4-97): the nested routine calls the run
  time's `PAS_$NLG2(frame, label)` as on the m68k; on aarch64 it sets
  x29 to the target's frame and branches; at the label (a global symbol,
  `dpc_ir::nonlocal_label_symbol`) the target sets `sp` back from x29.
  The frames left restore nothing, so a routine with such a label saves
  all ten callee-saved registers x19-x28 at entry and its epilogue hands
  them back (exec tests `nonlocal_goto`, `nonlocal_goto_regs`).

Refused on aarch64: `disable`, `enable`, `set_sr` (supervisor
instructions, ref Appendix E); a call of an `internal` routine of
another unit.

## Debug information (`-g`; `crates/dpc-aarch64/src/dwarf.rs`)

Owner, 2026-11-27: dpc emits DWARF line information, so that lldb sets
breakpoints by Pascal source line and steps through the Pascal code.
`-g` asks for it, as compilers do; without it the output has none.  The
instructions are the same with and without `-g`: only directives and
labels are added (`make debugtest-a64` checks it over the exec tests).
The m68k output never has any (`-g` there only prints a note); the
reference's `-db`/`-dbs` (ref 6.4.10, p. 6-18) ask for Apollo's own
debugging tables, which dpc does not make.

What `-g` writes:

- **`.file N "path"`** for every source file, the main file first (1) and
  each `%include`d file after it (2, 3, ...), with the path as dpc read
  it (relative paths are relative to the compilation directory).
- **`.loc N line column`** before the code of each statement (at the
  statement's first token), not repeated while the position stays the
  same; the assembler builds `__DWARF,__debug_line` from them.  A
  routine's prologue takes its heading's line; its first statement's row
  is marked `prologue_end` (where `b ROUTINE` stops); its epilogue takes
  the line of its `end` (`epilogue_begin`), except a main program's, whose
  span is only its name (its epilogue stays with the last statement).
  After a loop's body, the step of a `for` and the test of a `while` take
  the loop's line again, the test of a `repeat` the line its `until`
  condition ends on.
  The `_main` stub takes the program heading's line.
- **A compile unit**, DWARF 4, in `__DWARF,__debug_abbrev` and
  `__DWARF,__debug_info` (the assembler does not make one from `.loc`
  alone): `DW_TAG_compile_unit` with the producer (`dpc VERSION`),
  `DW_LANG_Pascal83`, the main file's name, the compilation directory
  (dpc's working directory), `DW_AT_stmt_list` and the text's pc range;
  a `DW_TAG_subprogram` per routine (its symbol, `SUM_TO`, its pc range,
  frame base x29, declaration file and line; external for a global
  routine) and one for `main`.  Strings are inline (`DW_FORM_string`).
  The linker records the object in the executable's debug map (`N_OSO`),
  where lldb reads the DWARF from (or `dsymutil` gathers it).

The line table's version is the assembler's choice (clang makes DWARF 5
by default for current macOS deployment targets, 4 for older ones); dpc
writes its `.file` numbers from 1, which both take, and lldb reads the
DWARF 4 unit with either.

Use:

```
dpc --target=aarch64-apple-darwin -g -o m.s m.pas
clang -g -arch arm64 m.s $(dpc --print-runtime=aarch64-apple-darwin) -o m
lldb --batch -o 'b m.pas:26' -o run -o 'thread step-over' -o bt m
```

On macOS the linker does not copy DWARF into the program: its debug map
names the objects, and lldb reads them there.  Link in one step with
`clang -g`, as above (the object is a temporary file, so clang runs
`dsymutil` and leaves `m.dSYM` beside the program), or assemble with
`clang -c` and keep the `.o`.  `clang m.s ... -o m` without `-g` leaves
lldb nothing to read.

lldb prints `This version of LLDB has no plugin for the language
"pascal83"`: it has no Pascal type system, which matters only for
variables, and dpc describes none yet.  Limits: no variables, parameters
or types (`frame variable` shows nothing; registers and memory through
`register read`/`memory read`), and no call frame information (`.cfi_*`):
lldb unwinds through the x29 frame records, which every routine sets up.

`make debugtest-a64` (`tools/debugtest_a64.py`): the same instructions
with and without `-g` for every exec test that compiles for aarch64
(each `-g` output assembled too); the line rows of
`tests/debug-a64/lines.pas`, which `%include`s `square.ins.pas`, through
`dwarfdump --debug-line`, and its compile unit's subprograms through
`dwarfdump --debug-info`; the same rows in the dSYM of a one-step
`clang -g` link; and, where lldb may run a program, a breakpoint
at `lines.pas:26`, a step over to the loop's step at line 25 and the
backtrace's `lines.pas` lines.

## Run time (`runtime/aarch64/dpcrt.c`)

C, archived in `target/runtime/aarch64/libdpcrt.a` by `make build` on an
arm64 macOS host: `PAS_$WRITE`, `PAS_$WRITELN`, `PAS_$OUTPUT`,
`PAS_$OPEN`, `PAS_$REWRITE`, `PAS_$CLOSE` (text files: `-STDOUT` and
`-ERROUT` the standard output and error, another name a file),
`PAS_$NEW`, `PAS_$DISPOSE` (runtime/README.md).

## Tests

`make exectest-a64` (`tools/exectest_a64.py`) runs tests/exec natively:
dpc, `clang -c`, a C driver generated from each test's `call:` lines,
the C stubs `tools/exectest/a64_stubs.c`, and the run time.
`tests/exec/aarch64.txt` lists:

- `skip`: the tests that do not apply (the m68k runner's device register
  `exec_$counter`, `disable`/`enable`, type transfers between a pointer
  and `integer32`);
- `xfail`: none (reals pass since 2026-11-26);
- `expect`: the tests whose output differs by design, with the aarch64
  output in `tests/exec/aarch64/NAME.expect`.  Most are memory dumps of
  words; each was checked to hold the m68k expectation's bytes on every
  line, only reordered, or (type transfers, overlays) against the layout
  above by hand.

`tests/exec-a64/` holds tests of aarch64 only, in the same form
(`integer64`, which the m68k refuses; C and Pascal calling each other
under Apple's ABI, with C helpers in `tools/exectest/a64_stubs.c`), with
dpc's `include/` on their include path.

`warns:` lines are not checked: they name the m68k backend's best-effort
paths.

## Apple's arm64 ABI

The owner's decision (2026-11-27): the backend adheres to Apple's arm64
ABI ("Writing ARM64 code for Apple platforms", on top of AAPCS64).  The
audit of each point, and what dpc does:

| Point | Apple / AAPCS64 | dpc |
|---|---|---|
| integer arguments | x0-x7, then the stack | as Apple; Pascal's by-address parameters are pointers there |
| real arguments | v0-v7 apart from x0-x7 | as Apple, direct calls and calls through routine pointers (tests fp_args, fp_pointers) |
| stack arguments | natural size and alignment, packed; area a multiple of 16 | as Apple (`Target::packed_stack_args`; test stack_args) |
| narrow arguments | the caller extends to 32 bits | as Apple; a Pascal callee extends again (test stack_args) |
| narrow results | not in Apple's page; Apple clang's callee extends to 32 bits | the callee extends to 32 bits, the caller extends again |
| record results | AAPCS64: HFA in v0-v3, 16 bytes or less in x0/x1, else memory at x8 | as AAPCS64 ("Record results"; test record_results_c) |
| record arguments | AAPCS64: HFA in v registers, 16 bytes or less in x registers, else a copy's address | as AAPCS64 under `c_param`; otherwise Pascal's conventions ("Records by value"; test record_args_c) |
| variadic calls | variadic arguments on the stack, 8-byte slots | none: Pascal declares no C variadic routine ("Known limits") |
| red zone | 128 bytes below sp kept for the function | not used: nothing is stored below sp |
| x18 | reserved | never used |
| x16, x17 | scratch, clobbered by veneers | scratch within one instruction sequence, never live across a call |
| x19-x28, d8-d15 | callee-saved | x19-x28 saved where used (all ten by a routine a non-local `goto` reaches); v8-v15 never used (reals in s16-s18/d16-d18) |
| frame record | x29 always addresses a valid frame record | every routine and `_main` builds one (`stp x29, x30`; `mov x29, sp`) and keeps x29 on it |
| sp alignment | 16 bytes at all times | every sp adjustment is a multiple of 16 (frames, call areas, the `stp d16, d17, [sp, #-16]!` around libm calls) |
| x15 | scratch | the static link into a nested routine (never a C callee) |
| 16-byte aligned arguments | may start in an odd x register | none: no Pascal type is 16-byte aligned |
| `long double`, `wchar_t`, empty structs | Apple's own | none in Pascal |

## Known limits

- **No C variadic calls.**  Apple passes variadic arguments on the stack
  in 8-byte slots; Domain Pascal has no way to declare a C variadic
  routine (`options(variable)`, ref 5.5.5, lets a call stop short of the
  parameter list, every argument still in its fixed place), so a call of
  one (`printf`) passes its arguments in registers and does not match.
- **A nested routine passed as an argument cannot be called by C** on
  macOS.  No code can be written in a frame there, so the value is not
  an address of code: it is the address of a pair in the passing
  routine's frame (the routine, its static link) with the lowest bit
  set.  A call through a routine pointer in Pascal tests that bit, loads
  x15 and calls the routine; C does not.  Any other routine's value is
  its address, as before (bead domain-pascal-sr0t).
- **`c_param` on routine pointer types** is refused by the front end
  (only `val_param` is accepted there, ref p. 4-146), so Pascal cannot
  call through a pointer with records by value; C can call a Pascal
  `c_param` routine through a pointer it is handed as a `univ_ptr`.
- **A 4-byte record of one single by value under `val_param`** goes in
  a w register as the integer of its bytes (Pascal's own rule, ref
  5.5.7); C passes such a struct (an HFA) in s0.  Under `c_param` it
  goes in s0, as C's.
- **Data layout** is Pascal's (ref 3.10.5): a record's fields are word
  aligned by default, not at C's natural alignment, so a record shared
  with C should be declared `aligned record` or under
  `%natural_alignment` (ref 3.10.6, 4.7) or laid out to agree.  A Pascal
  `boolean` is a byte of 0 or 16#FF (ref 3.5.3), not C's 0 or 1.
- **No unwind tables** (`.cfi`, compact unwind): backtraces work through
  the frame records (and `-g`'s line tables), but C++ exceptions do not
  unwind through Pascal frames.
- **Pointers and `integer32`.**  Kernel and Apollo code moves addresses
  through `integer32` (`integer32(p)`, `ptr_t(i)`); the type transfer
  needs equal sizes (ref p. 4-197), so dpc refuses it on aarch64 (owner,
  2026-11-26: kept).  Such code needs `PtrInt` instead (above); the
  exec tests that made one use it under `%if` (tests/exec/aarch64.txt).

## The m68k's data model on macOS (`--m68k-data`)

For Apollo's C compiler as a macOS program; why and how in
[dcc-data-model.md](dcc-data-model.md) (bead domain-pascal-x7c92).  4-byte
pointers and big-endian data as on Domain/OS, in Mach-O and under Apple's
convention.  In `emit.rs`:

- `mem_op_al` turns a value round after a load and before a store; `raw_op`
  does not, for what only the routine sees (saved registers, spills).
- `follow` makes an address of a pointer: `orr x, x, #0x100000000`.
- Register arguments are stored turned round in their homes at entry, and
  stack arguments in a copy just above those, in the routine's own frame.
  The caller's words are not written: a call of a `variable` routine may
  stop short of them (bead domain-pascal-55fre).
- `address_cell` and `fixup_list`: addresses in initialised data;
  `runtime/aarch64/m68k_data.c` completes them.

## aarch64_be-apollo-domainos

The owner's decision (2026-12-17, epic bead domain-pascal-qz48): the
native Domain/OS port, SAU 31 (a Raspberry Pi 4 run big-endian), is
compiled by dpc with the triple `aarch64_be-apollo-domainos`:
big-endian, ILP32 (4-byte pointers), freestanding ELF, the standard AAPCS64
with x18 left alone.  Its first program loader is the SAU 31 PROM
(the sau31-prom tree, `docs/interface.md`).

### 4-byte pointers (ILP32)

Bead domain-pascal-xfqa.  A pointer takes 4 bytes in memory, as on the
m68k, in the PROM's table and in the kernel; everything is below 4 GB.

- **In a register** an address is 64 bits, zero-extended.  Loads (`ldr w`)
  and 32-bit operations clear the upper half themselves; after the others
  that leave a longword (a shift, done in the 64-bit view; a narrowed
  `integer64`; a call's result, whose upper half AAPCS64 leaves
  undefined) the emitter clears it (`FnGen::clean`), since a longword may
  be transferred to a pointer type.
- **As an argument** an address takes one 8-byte slot, like any other
  (`Target::address_slot_size`): a whole x register or stack slot, the
  upper half zero, so a C callee with 8-byte pointers reads it too.  In
  its home the callee reads the 4 bytes at the slot's top.
- **Initialised**: `.word sym+off` (`R_AARCH64_ABS32`).  The object file is
  still ELF64, and code forms addresses with `adrp` + `:lo12:`.
- The static link slot that nested routines read is 4 bytes, at x29-4.
- `integer64` still goes by value under `val_param`, in an x register.
- The predeclared `_PTR__32` is true, so `PtrInt` is `integer32`.

Homebrew's clang has no ILP32 ABI for aarch64_be (`-mabi=ilp32` is an
unknown ABI), so C beside dpc's code is LP64: pointers as arguments and
results agree, but **a C struct or variable shared with Pascal holds an
address as `uint32_t`**, as the PROM's `prom_if.h` does.

### Use

```
dpc --target=aarch64_be-apollo-domainos -o m.s m.pas
clang --target=aarch64_be-none-elf -c m.s -o m.o        # Homebrew LLVM
ld.lld -EB --no-pie -T prog.ld head.o rt.o m.o -o prog.elf
```

`tools/sau31/` holds a program header, a linker script and a small C
start-up for programs the PROM starts with `EX` (see "Tests" in this
section).  A module only: a `program` is refused, since there is no run
time yet.  `-g` is ignored with a note (its directives are Mach-O's).

### What differs from arm64-apple-darwin

| Question | arm64-apple-darwin | aarch64_be-apollo-domainos |
|---|---|---|
| pointer size | 8 | 4 (below 4 GB; "4-byte pointers" above) |
| object format | Mach-O: `__TEXT,__text`, `_` before symbols, `@PAGE`/`@GOTPAGE` | ELF: the m68k's section names ("Sections" below); no prefix; `adrp` + `:lo12:` (not position-independent, no GOT); `.L` local labels; `.comm` alignment in bytes |
| byte order | little-endian | big-endian (`Target::big_endian`), so every image is the m68k's: integers, pointers, register-sized sets, packed fields (no `rev`) |
| stack arguments | packed at their natural size (Apple) | one 8-byte slot each (AAPCS64 C.12-C.16, `packed_stack_args` false); a value of less than 8 bytes at the slot's top (big-endian; `Target::small_arg_offset_in_slot`, as clang places them) |
| argument homes | a narrow value at its slot's lowest address | at the slot's top, where `stp x0, x1` leaves its bytes (`dpc-sema` places the parameter there) |
| record results in x0/x1 | bytes from the least significant | bytes from the most significant, as `ldr` loads them (AAPCS64 C.10, B.6) |
| alignment | unaligned access allowed | strict (below) |
| x18 | reserved by Apple | left alone (never used) |
| run time | `libdpcrt.a` over libc | none (`--print-runtime` says so) |

The register use, frames, static link (x15) and record conventions are
otherwise the same.

### Strict alignment

The PROM starts a program with the MMU off: every access is to Device
memory, and an unaligned one faults (sau31-prom `docs/interface.md`,
section 4).  So:

- `Target::unaligned_access` is true: records are laid out as for the
  MC68020 (the m68k's `-cpu 3000` and `-cpu mathchip`), an `aligned(0)`
  field (ref 3.15.6.3) at any byte.  The kernel shares such records with
  the PROM and they must lie as on SAU9 (bead domain-pascal-0jxq;
  tests/exec-a64/odd_fields.pas).  Every other multi-byte object is at
  least 2-aligned.
- An object at an offset known to be odd is read and written in bytes.
  **Limit:** one at an odd address reached through a pointer, or passed
  by address, is not known to be odd there and is accessed as if
  2-aligned: that works on Normal memory with alignment checks off, and
  faults on Device memory (with the MMU off).
- The emitter knows each memory operand's base alignment: the frame
  pointer 16, the unit's own data and constants 8, anything reached
  through a pointer, an index or another unit's symbol 2 (an array
  element takes the smaller of its base's and its scale's).
- **The alignment a type declares is believed** (ref 3.15.6.6..3.15.6.8,
  pp. 3-74..3-76; bead domain-pascal-gx4q; `dpc-ir` `pointing_at`,
  `Scalar::points_at`): an object reached through a pointer, or passed by
  address, whose type has `aligned(2)` or more, or `natural`, is taken to
  lie so, and its fields by their offsets; a record has the largest
  alignment of its fields, an `aligned record` its natural one; an array
  that of its elements.  So `long_t = [aligned(2)] integer32` and a `^long_t`
  or a `^array[1..n] of long_t` read and write a longword with one `ldr` or
  `str`.  A `device` type without an attribute is taken to be longword
  aligned: a register in two halves is accessed twice (3.15.3), and a field
  at an offset that is not a multiple of 4 still is.  The reference
  assumes natural alignment of every object; dpc does not, since the
  record layouts put longwords on word boundaries.
- An access of 2 bytes or more that is not known to be aligned to its
  size is split into pieces of the alignment it has, most significant
  first (`FnGen::split_mem`): an `integer32` at a record's offset 2 is
  stored with two `strh`, the address formed in x16, a later piece
  through x17.
- Block copies (`copy_mem`) read each longword, word or byte chunk whole
  before writing it, as the m68k's `move.l` copies do, but through byte
  pieces (an array of char may start at an odd address).
- The C side is built with `-mstrict-align`, and reads a Pascal longword
  or pointer through a 2-aligned type (`tools/exectest/a64_stubs.c`).

- A real in memory goes through x9 (`FnGen::fp_mem`), split the same way.

### Sections

The m68k's names (`dpc_ir::sections`), which the kernel's linker script
places (bead domain-pascal-zsd9); names are upper-cased:

- code: `.text`, or `.text.<UNIT>.<SECTION>` for a named section (ref
  5.7.1, and the module heading, ref 7.1.1);
- the unit's data: `.moddata.<UNIT>[.<SECTION>]` with initial values,
  else `.bss.moddata.<UNIT>[.<SECTION>]`, which takes no room in the file
  and must be cleared before the program runs;
- an overlay section the unit defines: `.data.overlay.<NAME>` or
  `.bss.overlay.<NAME>`; otherwise a common symbol;
- a routine's constants: its own code section, as on the m68k, so that a
  wired routine's constants are wired with it.  A constant used in two
  code sections is in both.

### `set_sr`, `disable` and `enable`

Inline, at EL1 only (arm64-apple-darwin refuses them).  There is one
interrupt level, PSTATE's I bit; the debug, SError and FIQ masks are left
as they are.  The layout is agreed with `../source`, whose assembly uses
it too (bead domain-pascal-gjfx):

- `set_sr` returns `16#2700` if IRQs were masked, `16#2000` if not;
- of the word given to `set_sr` only bits 10..8 count: nonzero masks IRQs,
  zero unmasks them, so a returned word restores the state, nested or not;
- `disable` masks (`msr daifset, #2`), `enable` unmasks (`msr daifclr,
  #2`).

### User code

`--native-user`: native programs and libraries of Domain/OS, by
`../source`'s `docs/sau31-native-format.md` (the owner's approval
2026-12-24; section numbers below are that page's).  The kernel is
compiled without it, and its code is not touched.

| Question | kernel, PROM programs | `--native-user` |
|---|---|---|
| main program | refused | an exported routine without parameters (4.4) |
| result of more than 4 bytes | x8, or x0/x1, v0-v3 | its address the first argument, in x0 (4.2) |
| double | value parameter in v0-v7, result in d0 | by address, as on the m68k (4.1, 4.2) |
| access at an unknown alignment | in pieces | one instruction (4.5) |
| `x := x + a`, `-`, bits set or cleared, of a volatile object | load, change, store | a call of the kernel's page (8) |
| `div`, `mod` by a variable | `sdiv` | `cbnz` over `brk #5` first (7.3) |
| a routine that calls an `options(abnormal)` one | nothing | saves x19-x28, d8-d15; no value held in a register over the call (6.4) |
| what is held over such a call outside the variables | nothing | in the frame, 8 bytes each, at a place nothing else uses: a `for` loop's count of passes left (kept there throughout), operands, other arguments and their temporaries |

On both: a routine declared `options(abnormal)` saves x19-x28 and d8-d15,
and a nested routine may name another code section than its enclosing
one's; its static link is passed as always.

**Plain `and`/`or`**, every target (bead domain-pascal-0z7jx).  A call in
the right operand is made or left out as on the m68k: `dpc_ir::plain`
decides for both, codegen-patterns 7.1, "Which calls are made".  Two
exceptions:

- where Apollo's rule is a program's or Rev 8.7(127)'s, the unit must be
  compiled with the same `--program-forms` and `--compiler-revision`;
- a quotient or product that the m68k computes with a call of M$ARITH
  counts as a call there only.

A right operand without effects (no call, no volatile or device read) is
left out when the left one settles the condition, where the m68k's code may
join both (bead domain-pascal-t9xgz): the left one may guard it, as in
`(k <> 0) and (tab[k] >= 3)` or `(n <> 0) and (x div n > 3)`.  A volatile
read is made always, except through a pointer the left operand tests against
nil.

**Descriptors and cells** (sections 2 and 3 of that page; bead
domain-pascal-hnw7f; `emit.rs`, `UserPool`).  Names are written in lower
case.

- `name.entry` is a routine's code, hidden if global; `name` its
  descriptor, for each global routine and each whose address is taken, of
  type `%function`.
- An external routine is called through its cell in `.cells`, one for each
  heading and number of arguments; a routine pointer through its type's cell
  and the kernel's page at 3C3FF040.  What a heading says of its arguments
  and result is `dpc_ir::Heading`.
- A nested routine passed as an argument is the address of a descriptor in
  the passing routine's frame: a copy of the routine's own, the static link
  in the longword after it.  Its code word names two instructions,
  `l_dpc.nested.N`, that load w15 from x16, which holds the
  descriptor's address however the routine is called (3.4), and go on to
  `name.entry`.  No code is written at run time; anybody can call it.  The
  kernel's units refuse such an argument.
- A variable of another unit, a routine of another one whose address is
  taken, an overlay section and a data section that is not pure (`.data`,
  `data$`, `..._pure_data$` are) are reached through a cell with the address.
- Descriptors, the types' and the addresses' cells and constants that hold an
  address are in the section `.data`; the signatures are in the text.  The
  unit's own data keep their section names (above).
- **Changes of volatile objects** (section 8, and 3.2 of
  `docs/sau31-native-user.md`; bead domain-pascal-cnlb6; `emit.rs`,
  `on_page`).  A process may be switched in between a load and a store, which
  on the m68k are one instruction.  So an assignment to a volatile longword,
  word or byte of a sum, a difference, an `and`, an `or`, an `xor` or the
  complement of itself calls one of the page's counters.  So does a store
  into a packed field of a record with a volatile part: `and` clears the
  field's bits, `or` sets the value's, and one of the two is enough for a
  constant that is all ones or zeros.  Between the two another process may
  see zeros in the field, as on the m68k.  Not covered: devices, an object
  named through a function call, and an assignment that mixes the
  operations (`(x and a) or b`) or multiplies or negates.
- `exp`, `ln`, `sin`, `cos` and `arctan` are `bl` to `native_$exp`,
  `native_$ln`, `native_$sin`, `native_$cos` and `native_$arctan`, static
  routines `../source` links into each native element that needs them: no
  cell, the double in d0 and the result in d0, a single converted before
  and after (bead domain-pascal-3wmki).  `sqrt` is `fsqrt`.  `**` of reals
  is refused: no unit needs it, and it has no name there.

### Functions that return without a result

`dpc --list-unset-results OPTIONS file.pas` checks the unit, writes no
assembly, and lists on the standard output each function that can return
without its result set (bead domain-pascal-vabgd):

```
lib/kslib/mbx_close.pas:551: mbx_$close_fork: result never set, at the end
```

On the m68k such a function gives what D0 or A0 happens to hold, often the
last call's result; natively it is a stray value.  An assignment to any part
of a record result counts as setting it.  A path that ends in a routine
declared `noreturn`, in one of the unit that never returns, or in
`pgm_$exit` or `pfm_$signal` is not listed; one that ends in another
external routine that never returns is, as is a `case` without `otherwise`
whose labels do not cover the selector's type.

### Tests

`make exectest-be` (`tools/exectest_be.py`) compiles the execution tests
(tests/exec/, tests/exec-a64/) for this triple, links each with its C
driver and the stubs into a program, puts them all on one Apollo volume
with sau31-prom's sysboot, and has the PROM `EX` them in turn in one
QEMU raspi4b run (the log is `tmp/exectest_be/qemu.log`).  The PROM and
sysboot are built from the sau31-prom tree into tmp/, with its own
Makefile; its scripts (`mksd.py`, `install-apollofs.sh`) and the Pi 4
device tree it fetched are used as they are.  The expected output is the
m68k's, since data is big-endian there too; the exceptions are in
tests/exec/aarch64_be.txt: main programs and units that need the run
time (skipped), and `exec_$counter`'s device semantics (`expect` files in
tests/exec/aarch64_be/).  `dpc`'s output is assembled with
domain-assembler's `dasm`, as the SAU 31 kernel's is, where its release
build is there (`$DASM`), else with clang; `tools/exectest_be.py --as both`
compares the two objects of every test as well.  tests/exec-a64/ilp32.pas tests the 4-byte
pointers, with junk in registers' upper halves on purpose;
tests/exec-a64/aapcs_args.pas the arguments C and Pascal pass each other
(reals, records, the stack).

### Known limits

- Modules only; no run time: no `write`/`writeln`, files, non-local
  `goto` out of a routine (`PAS_$NLG2`), libm functions.
- No debug information.

## Building and running

`make stable` builds `target/stable/bin/dpc` and, on an arm64 macOS host,
the aarch64 run time beside it; then, for example:

```
target/stable/bin/dpc --target=arm64-apple-darwin -I include -o hello.s examples/hello-world.pas
clang -o hello hello.s $(target/stable/bin/dpc --print-runtime=arm64-apple-darwin)
./hello
```
