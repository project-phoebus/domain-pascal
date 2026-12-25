# Execution tests

CLAUDE.md section 6 item 5 asks for tests that run compiled programs and
check them against Pascal semantics.  These tests do that on the m68k
itself, not on aarch64: dpc output runs on the Musashi 68010 emulator
(bead domain-pascal-f03).  Golden and conformance tests check that the
code *looks like* Apollo's.  These tests check that it *computes* what the
Pascal source says.  A failure here is a miscompile.

Run them with `make exectest`, which `make test` also runs, or with
`python3 tools/exectest.py [-v] [--trace] [tests/exec/NAME.pas ...]`.
They take under a second.

The same tests also run natively on aarch64 (`make exectest-a64`,
`tools/exectest_a64.py`; docs/aarch64.md, "Tests"), compiled with `dpc
--target=arm64-apple-darwin`.  `tests/exec/aarch64.txt` lists the tests
that do not apply there and those whose output differs there by design
(little-endian memory), with that output in `tests/exec/aarch64/`.

## Prerequisites

- **Musashi** (Karl Stenerud's 68000-family emulator, version 3.3).  It is
  **not** in this repository: its licence allows non-commercial use only
  and does not grant redistribution.  The driver compiles it from
  `MUSASHI_DIR`, which defaults to
  `~/src/domainos-archeology/otterlater/musashi`, into
  `target/exectest/`.  That directory is only read.  Its `m68kconf.h`
  enables address-error emulation, which the tests need.
- `m68k-elf-as`, `-ld`, `-objcopy`, `-nm`, and a host `cc`.
- **M$ARITH**: dpc's run-time library, the archive `dpc --print-runtime`
  names (`target/runtime/m68k/libm_arith.a`, built by `make build` from
  `runtime/m68k/m_arith.s`, the transcription of the image's arithmetic
  runtime; `runtime/README.md`).  It is linked as is, like libgcc: only
  tests that call an M$ entry pull it in.  Override the path with
  `EXECTEST_RUNTIME`.

If any of these is missing, the driver prints `exectest: skipped: ...`
and exits 0.

On a machine without Musashi (CI), `make snapshot` (part of `make test`)
still checks dpc's output for every program and `link:` module against
`tests/snapshots/exec/` (`tests/snapshots/README.md`).  After adding a test,
or a change that alters a test's output, run `make snapshot-update`; it
writes the snapshots only when the execution tests pass.

## How a test runs

1. `target/debug/dpc -I tests/exec` compiles `NAME.pas`, and any `link:`
   modules.
2. `m68k-elf-as -m68010` assembles the output, and `tools/dispcheck.py`
   checks every displacement in its listing against its target (gas
   wraps an out-of-reach 16-bit one silently); a bad one fails the test.
3. The objects are linked with `tools/exectest/stubs.s` and the M$ARITH
   archive by
   `tools/exectest/link.ld`: code at 0x10000, then data, then bss.
4. `objcopy -O binary` produces a flat image.
5. `tools/exectest/runner` runs each `call:` in turn, in one memory image,
   so static data persists from one call to the next.

The work files (`.s`, `.o`, `.elf`, `.bin`) are kept in
`tmp/exectest/NAME/`.  The `.s` is the one to quote in reports.

The runner (`tools/exectest/runner.c`) does the following:

- It single-steps a 68010 in supervisor mode (so privileged
  instructions, `disable`/`enable`, do not trap).  It refuses to build
  unless Musashi's `m68kconf.h` enables the 68010 and address errors.
- A test with `-cpu mathchip` runs on Musashi's MC68020 with the MC68881
  instructions of `tools/exectest/fpu881.h`; FP2-FP7 must be preserved.
- For each call, it pushes the arguments right to left with the word-slot
  ABI (codegen-patterns 1.3):
  - a 2-byte pad first if the slots do not total a multiple of 4;
  - a byte goes in the high half of its slot.
- It loads canaries into D2-D7 and A2-A6, and junk into D0/D1/A0/A1.
- It fills the stack with 0xA5.
- It returns through a sentinel address.

On return it checks:

- the callee-saved registers;
- SP: just above the return address, since the caller pops the arguments;
- a guard area above the arguments;
- the interrupt mask: it must be back to 0.

The run fails on any of the following:

- an exception, especially an **address error** (a word or long access at
  an odd address, which the 68010 traps);
- an **illegal instruction**, which includes 68020-only encodings;
- a zero divide;
- a **wild access**: memory outside the image, the stack and the argument
  cells.  Low memory (the vectors) is outside, so a nil pointer is
  caught; a write to the code section (below `_etext`) is wild too, and
  so is a stub argument that points outside, or a word or longword one at
  an odd address;
- a stack overflow (SP within 256 bytes of the bottom of the stack);
- more than 2,000,000 instructions.

The runner prints `!! ...` lines into the compared output.  `--trace`
prints each instruction and the scratch registers on stderr.

## Stubs

`exec.ins.pas` declares the stub routines; `%include 'exec.ins.pas'`.  The
runner implements them in C.  Like a real call, each one:

- clobbers D0, D1, A0 and A1 with junk (except the register that holds its
  result);
- clobbers the condition codes.

A word or byte result has junk in the bits above it.

| Routine | Prints |
|---|---|
| `exec_$log_l` / `_w` / `_uw` / `_c` / `_bool` / `_x (in v)` | the value, by address: decimal, unsigned, `true` / `false` / `bool?0xNN` (not 0 or 0xFF), hex |
| `exec_$log_mem(in v: univ ...; in n)` | `mem` and n bytes in hex |
| `exec_$logv_l` / `_w` / `_c (v)` | a value parameter (`val_param`) |
| `exec_$mark(v)` | `mark N` (`val_param` word) |
| `exec_$id_l` / `_w` / `_bool (in v)` | nothing; returns v in D0 |
| `exec_$id_p(in v: univ_ptr)` | nothing; returns v in A0 (also a way to get `addr(x)` into a pointer) |
| `exec_$clobber` | nothing |
| `exec_$nosave` / `exec_$nosave_w(v)` / `exec_$nosave_id_l(in v)` | `options(nosave)` (ref 5.5.8): also clobber D2-D7 and A2-A4; nothing / the `val_param` word / returns v in D0 |

`exec_$counter` is a word that acts as a device register: each word read
returns the next value, and a store sets it (see `volatile.pas`).

## Writing a test

A test is a module, `tests/exec/NAME.pas`.  Its first comment holds the
directives:

```
{ What it tests, with ref and codegen-patterns citations.

  call: NAME_$ENTRY w:5 @l:-7! b:200 -> w
  link: other.mod.pas
  dpc: --loop-align=off
  warns: best effort (not byte-identical)
  xfail: why (a known miscompile)
  expect:
    one expected output line per line
    => 3
}
```

The directives:

- `call: SYMBOL ARGS [-> KIND]`: a call of an exported routine.  There can
  be any number.
  - Value slots are `l:N`, `w:N` and `b:N`.
  - By-address arguments are `@l:N`, `@w:N` and `@b:N`: N goes in a fresh
    cell.
  - A trailing `!` prints `out V`, the cell's value after the call.
  - `-> l|w|uw|c|b|a0` prints `=> V`, the result in D0 (signed long,
    signed word, unsigned word, unsigned byte, boolean) or A0 (hex).
  - Use the parameter conventions of ref 5.2 / Table 5-1.  With
    `val_param`, an `in integer32` is a value `l:`, not `@l:`.
- `link:`: more modules in `tests/exec/` named `*.mod.pas`, which are not
  tests themselves.  An example is a unit whose arrays the test reaches as
  another unit's.
- `xfail:`: the test documents a known miscompile.  It must build, run
  and fail: `XPASS` is an error, so remove the line once the compiler is
  fixed, and so is dpc (or a tool) refusing the test.  The expected output
  stays the **correct** one.
- `warns: TEXT`: dpc's messages (stderr) must contain TEXT; any number.
  A test of a best-effort path (bead domain-pascal-5kgg) names its
  warning, `warns: best effort (not byte-identical): ...`, so it fails if
  dpc stops taking that path.  Tests run dpc without `--strict`.
- `expect:` must come last.  The rest of the comment is the expected
  output.

Expected values come from the Pascal semantics, never from dpc's output:

- Cite the reference for anything subtle, e.g. `div` truncates toward zero
  and `mod` takes the dividend's sign (p. 4-65, 4-115).
- When a test fails, decide from the reference which side is wrong before
  touching either.
- dpc refuses many forms it has not catalogued yet ("not supported yet").
  Those are not failures.  Rewrite the test around them, and say in its
  header what it could not express.

## Tests

| Test | Covers |
|---|---|
| `smoke` | the harness: every stub kind, value arguments, a result, an out parameter |
| `regheld` | register-held locals across calls, branches, loops; M$ARITH results held |
| `regloop` | a loop calling M$ARITH and a stub; a variable changed in the loop |
| `cse` | reused values invalidated by stores through another index, a var call, a field, a pointer |
| `forward` | stored-local forwarding; a var call on the local |
| `ptr_dregs` | bead domain-pascal-pze: a by-address parameter whose address is also data, held in a data register; its copies reused across `if`s, made again after a call; passed on from the data register |
| `ptr_dregs_flow` | review of bead domain-pascal-pze: copies of pointers in data registers not reused across a call in a loop or inside `with`, reused after a join both parts copied on; a by-address parameter compared and stepped around a call; a pointer only stored, held in an address register |
| `stale_param` | bead domain-pascal-pe9: a value parameter re-read after its address is passed (also from a nested routine) |
| `late_slot_pass` | bead domain-pascal-i24w: by-address parameters loaded for one use after a branch into a register past dead slot loads (the out parameter after a status test in A3, a third slot after an `if` in A2), on both sides of the test |
| `one_stmt_params` | bead domain-pascal-s4a5: bodies of one `if`, `case`, `for`, `while` or `repeat` reading by-value parameters loaded at entry; a boolean tested on its load's flags |
| `entry_load_flags` | review of bead domain-pascal-s4a5: a parameter tested right after the entry loads on its load's flags (bytes, words, longs; zero, negative, unsigned bytes, low byte or word zero), also past `movea.l` entry loads; `tst` of a parameter loaded before the last |
| `args_held` | bead domain-pascal-9j1z: parameters loaded at entry whose last use is a call's argument in bodies with branches (in an `if` part, in each part, used on the other path, after an inner join, before the first branch, in a `case` arm, before a `return`, with others live across the call), held in callee-saved registers |
| `divmod` | `div`/`mod` signs, words and longwords, by powers of two, word operands widened |
| `udiv` | unsigned-word `div`/`mod`; longword by a word constant |
| `arith` | multiplication by constants, `muls.w` products, M$ARITH, wraparound |
| `wide_compare` | **xfail**: a word sum compared, 32-bit per ref p. 4-5 and 4-198 |
| `unsigned` | `0..65535` compares (`bhi`/`bcs`), zero-extension, bytes |
| `ulong` | bead domain-pascal-5j9: `0..2147483647` values of 2^31 and above compared unsigned, `div`/`mod` unsigned (M$ARITH, `lsr.l`); against an `integer32` or `integer` signed |
| `linteger_high_constant` | bead domain-pascal-j4ywi: a `0..2147483647` ordered against constants with the sign bit set (`16#FFFFFFF0`, a named one) unsigned; an `integer32` signed |
| `case_boolean` | bead domain-pascal-bs69m: a `case` on a boolean (true as -1) and on a packed boolean field; a record with a volatile part passed by value |
| `word_compares` | beads domain-pascal-af7rm, -n0oda: the sign of an `integer`'s `lshft`, and `w & 16#8000` against an `integer` variable, at the word's width; a shift used as a longword widened first |
| `mul_call_word` | bead domain-pascal-91zm: a function's word times, `div` or `mod` a computed longword, on either side |
| `in_univ_field` | bead domain-pascal-jpbco: a field of an `in` `univ` parameter assigned, the change read back there and by the caller |
| `int_power` | bead domain-pascal-jpbco: `**` of two integers, the run time's `M$EIS$LLL` (/lib/ftnlib 0xBC94); a zero base, negative exponents, constants |
| `accepted_forms` | bead domain-pascal-jpbco: a bit field of a value parameter assigned, one bit of a pointer as an integer, a `case` label twice (/lib/tfp, /lib/dialoglib) |
| `set_element_checked` | bead domain-pascal-i07xd: under 8.7(127) an element outside a 48-bit set: `in` false, an update changes nothing beside the set |
| `word_negated` | bead domain-pascal-y1pv3: `v := -w` of an `integer` into an `integer32` negated as a word (-32768 stays), widened first inside a longword sum |
| `ulong_ops` | review of bead domain-pascal-5j9: `0..2147483647` decremented in place past 0, wrapped, `*` (M$MIU), mixed with `integer32` (signed), `case`, function result, uplevel, `while`, index |
| `narrow` | bead domain-pascal-8td: longwords narrowed to words and words to bytes (stored, passed by value, returned; from a register, the frame, the unit's data, a field by address read at the higher address, `rshft` and longword sums computed in 32 bits); words and bytes widened for value parameters; low words 0x5678, 0xFFFF, 0x8000, 0x7FFF, 0 and bytes 0xFF, 0x80, 0; `chr` of a volatile word read whole |
| `narrow_store` | bead domain-pascal-d59a: assignments narrowing an array element (constant and run-time index), a pointer's target, a `with` record's field, a longword and a word function result, a word element into a byte and a longword value parameter's slot into a byte; low words 0x5678, 0xFFFF, 0x8000 and bytes 0x78, 0xFF, 0x80 |
| `bits` | `&`, `!`, `~`, `xor`, `lshft`, `rshft`, `arshft` |
| `shift_widen` | bead domain-pascal-4rfc: `lshft`/`rshft` of an `integer` into an `integer32` (ref p. 4-109's `lshft(2000, 7)`: 256000, and -6144 stored back; p. 4-171's `rshft(-9, 3)`: 16#1FFFFFFE and -2) and of a `0..65535` word into an `integer32` (no bit lost above bit 15; counts 1, 3, 4, 15, 16 in a variable, constants above 8), into a `0..65535` and an `integer` (the low word), and unsigned in comparisons (`lshft(32768, 16) > 0`, also summed with a word), `div` (`lshft(65535, 16) div 2`) and `mod` |
| `bytes` | char and boolean fields at odd offsets, char-indexed arrays, byte value slots |
| `byte_statics` | bead domain-pascal-yvko: char and boolean module variables and a routine's `static` char one to a word (SIO_IO 0xE2DEB8+0x48 `70 00 60 00`), initialised and not; stores leave the neighbours and pad bytes alone |
| `byte_ints` | `[byte]` subranges (ref 3.15.5): unsigned and signed bytes at odd offsets, widened for arithmetic and comparisons, transfers between them, by value and by address, a byte result, `&`/`lshft`/`rshft`, byte arrays; boundary values (0, 127, 128, 255; -128, -1) through `-`, `div`, `mod`, `~`, `!`, comparisons, `case`, and `lshft(b, 8)` stored into an `integer` |
| `sets` | `+`, `-`, `*`, `in`, `<> []` on a word set; `in` on a 128-bit set |
| `const_sets` | bead domain-pascal-bitu: `x in [..]` with a run-time element, an integer constructor as a longword constant (`integer` and zero-extended `0..65535` elements, 0..31), a one-word enumeration set by `moveq`; in a condition and as a value |
| `set_compares` | bead domain-pascal-2i6f: `=`/`<>` of word and longword sets (an intersection against a constant, in a condition and as a value; a held set against a constant across a call; two intersections; two sets), set constants passed by address (word and longword cells, a cell named twice) |
| `large_sets` | bead domain-pascal-g6l7: sets of 6, 8, 16 and 32 bytes in memory: constants, `[k]`, `s + [k]`, `[k] + t`, `s - [k]` (run-time members at both ends and at word and longword boundaries), `= []`/`<> []` in a condition and as a value, `=` of two sets, `in` as a value, copies, constant members added and removed, `+`/`*`/`-` into a third set, `s := s + t`, mixed constructors; an array of records of one 8-byte set by a run-time index and through `with` (msg's ownership table), a frame set through a pointer, a `set of char` with a char member |
| `packed_fields` | bit-field stores keep neighbours; a field across a byte boundary |
| `packed_word_sign` | a boolean in bit 15 of a word tested as the word's sign (`tst.w`), bit 14 of another unit's record through a register, the low byte's sign unaffected (bead domain-pascal-g9kx) |
| `packed_word_sign_odd` | the same boolean in a byte-aligned (`aligned(0)`) record at an odd address, through a var parameter, a pointer and `with p^`: still `tst.b` (no odd word access) |
| `packed_word_sign_holder` | records that only inherit a field's `aligned(0)`: word fields and copies through a pointer or var parameter, `tst.w` at an even offset; a 2-byte one at an odd offset still `tst.b` (bead domain-pascal-epjn) |
| `cases` | jump table with a gap and out-of-range values, compare chain, negative labels, chars |
| `ogf8_results` | bead domain-pascal-ogf8: integer32 `a0_return` results (stored, parked in D0 in expressions and arguments), one-word and longword set results (a byte set widened, a run-time member, a difference), 4-byte record results assigned a constant and a function's result, a pointer result held in A1 |
| `ogf8_nested` | bead domain-pascal-ogf8: routines nested three and four deep, the outer frames through the chain of saved links (parameters by value and `var`, locals, a run-time-indexed array), a level-2 routine called by its sibling and recursively |
| `ogf8_cases` | bead domain-pascal-ogf8: one-label `case`s (with and without `otherwise`, label 0, a longword selector), constant selectors (table and chain), a table entry to a `return` arm, a `dbf` to a `while`'s opening `bra` |
| `ogf8_args` | bead domain-pascal-ogf8: 4-byte constants to a 1-byte `univ` parameter, `''` to a `univ` parameter, an integer expression to a 16-byte `univ` parameter, an assigned pointer parameter kept in its slot, a function's result compared with a variable on either side |
| `univ_small_const` | bead domain-pascal-45yc: integer constants (16#2A, -1, -2, 65535, -32768, 16#12345) passed by address to a 4-byte non-integer `univ` parameter, read back as a longword, as two words and as bytes: the integer32 value, sign-extended, big-endian |
| `univ_symbol_addr` | bead domain-pascal-68tc: `addr(x)` of another unit's objects (a record, a field, a longword), `integer32(addr(x))` and a routine's address passed by address to a 192-byte `univ` record, pointer parameters (the same cell twice), an integer32 and a `univ_ptr`: each a 4-byte code cell holding the address, which the callees follow or compare; a variable of the unit's own overlay section stays a frame temporary (best effort) |
| `gotos` | forward and backward `goto`, out of loops, into a `case` arm, from a function |
| `loops` | `for` over empty ranges, `downto`, negative bounds, `exit`, `next`, `while` |
| `forever` | bead domain-pascal-pkle: `repeat ... until false` left by `exit` in the middle, by a final `if ... then exit` (the negated branch back), by a final `exit` (no `bra` back), from an `if` part and `case` arms, by `return` and `goto`; `next` to the head; nested; functions left by `return`, `return` from a `case` arm, `goto` a label that ends the routine, an inner loop left by `exit` and the outer by `return` |
| `elem_bases` | bead domain-pascal-rlnm: elements of other units' arrays (1-based words, ×12 and ×56 records, `char` indices) read, stored and passed by address, indices from parameters, another unit's variable and a local held across a call; byte elements through a pointer in another unit; a negative lower bound, a longword index, `i + 1`, an element in a condition, a byte element by a word index, one array in two statements around a call, a computed value stored |
| `kept_bases` | bead domain-pascal-lnzy: another unit's array's base kept for a later statement (codegen-patterns 5.2, "Base kept across statements"): two statements in a row, two stores, past an `if` and its join, past an `if` that returns, a ×56 index |
| `elem_addrs` | bead domain-pascal-o1kl: `with` records of other units' arrays (×12 and ×56 elements, word, longword and computed indices) read twice in the base's own register, and across a call in a callee-saved register, written through and passed by address; review: a negative lower bound, the index's variable changed in the body and by a call in it, a longword index by address with a 56-byte element, reads in both arms of an `if`, `exec_$clobber` between two reads |
| `index_mul` | bead domain-pascal-r3yy: index scalings and products by constants done with a multiply (×44, ×46, ×84, ×92, ×100 with the constant first; ×268 `mulu.w #c`): indices at both bounds, a negative lower bound, from a by-value or by-address parameter, a unit variable, a register-held loop index; another unit's array; word and longword products of negative words and beyond 16 bits (at the ends of `integer`); a `.w` index of -13200..13200 by `mulu.w`; a zero-extended byte index multiplied in place |
| `stepped_data` | bead domain-pascal-xm5w: `for` loops stepping a pointer through arrays of the unit's data, of the frame (`lea (k,A5)`, `lea (k,A6)` near, `movea.l` in place far) and of another unit (`movea.l #sym`); `with a[i]` through a copy of the pointer; `exit`/`return` from the loop |
| `for_runtime` | bead domain-pascal-jnsb: `for` loops from 0 to a variable (`tst.w; bmi`, with and without a call in the body), from 0 and from 1 to `k - 1`, from 0 to `k - 13` (`subi.w`): an empty range, one iteration, several |
| `for_nocall` | bead domain-pascal-fbah: `for` loops from 0 to `n - 1` and from 1 to `n` with no call in the body, the count copied back into the bound's register below it: an empty range, one iteration, several, a `return` out of the loop; one with no index register over a frame array |
| `stepped_data_more` | review of bead domain-pascal-xm5w: stepped pointers from a negative lower bound, run-time counts run zero times, part of the range, `downto` in place, 6- and 10-byte elements, nested `with`, `with` inside and around inner loops, two `with`s of one element, `exit`/`next`, nested loops, a frame array in place from 3, an element passed by address, one pass |
| `fill` | `for` clear loops (`clr (A0)+`, `dbf`) over another unit's arrays |
| `indexed_for` | bead domain-pascal-kaxz (best effort): `for` loops reaching their elements by index where no stepping is modelled (`a[i + 1]` from another array and from the same one, `a[i - 1]`, `a[2 * i]`, rows `g[i][2]` and `g[i + 1][1]`, a pointer the body assigns, `.l` indices with a call and `downto`, an index computed in a call's argument, the index after `exit`, an initial value equal to the count, one from 200); clear loops over the unit's data, the frame, a pointer, a `var` parameter, another unit's array from its third element, a `char` array; a stepped element's address stored |
| `for_tail` | bead domain-pascal-trdz (best effort): rows `g[j][i]` of the unit's and the frame's arrays; the parent's frame array and its pointer from nested routines; `downto` with run-time bounds (65536 passes); from 0 to a bound through a pointer (32768 passes); from 13, 2 (`k - 1`, `tab[i + 1]`), -1, -100 and -1 to `k - 1` to a run-time bound (counts above 32767, a bound of -32768, from 13 to -32768); longword bounds of a word index (-40000: no pass); word arrays reached only by the index of a run-time `downto` loop and of an unsigned index up to a run-time bound; an index assigned, passed to a `var` parameter or its own bound outside its loops (kept in memory); the index after loops with run-time bounds (normal end, `exit`, `return`, skipped); register-held locals read before their assignment |
| `const_fill` | bead domain-pascal-1owb: `for` loops storing a constant other than 0 (stepped pointers, codegen-patterns 7.4): chars, signed `[byte]`s, `true`, words, longwords in and beyond `moveq`'s range, negative constants, an enumeration; partial and whole ranges, counts of 1, 300 words, 198 longwords, 1000 chars; the unit's data, frame arrays, a by-value pointer, `var` and `out` parameters, a record's array through `var`, another unit's arrays; guards around every array |
| `overlays` | bead domain-pascal-raxl: two units sharing overlay sections, `var (name)` (ref 3.14, 7.2.4 Method 4), under other names: one unit's initial values read by the other, each unit's stores seen by the other (common symbols, and a definition for the initialised one) |
| `shortcircuit` | `and then` / `or else` skip their right operand |
| `bools` | plain `and` / `or` in conditions, under `not`, stored; `odd` of words and longwords, negative ones |
| `bool_values` | bead domain-pascal-2lse: `not` of variables (static, frame, parameters by address and by value, a field through a pointer), a function's result, one-bit packed fields (bits 7 and 0 of a byte whose other bits are set), comparisons, plain `and`/`or`, `not not`; `and then`/`or else` values of comparisons, variables, calls (their right operand skipped when the left decides) and each other; stored to memory, to register-held locals in a loop and to the function result, passed by value and by address, as operands of a plain `and`/`or`; a compare computing into a data register stored to a register-held local |
| `two_calls` | bead domain-pascal-ej8m: several calls in one statement: two results combined (`+`, `-`, `<` in a condition and as a value, M$ARITH products with each other and with a call), calls among another call's arguments by value and by address (nested three deep; after other pushes, with the inner call's own pad and a byte slot), a function result branching after M$ARITH, `or else` / `and then` with a call on each side (the second made only when needed), side-effecting calls combined where the order does not matter |
| `and_or_call` | bead domain-pascal-i1by: a plain `or` / `and` whose right operand compares a function's result (the call on either side, a word through a pointer, 0, a constant, a register-held longword, `0..65535` unsigned) at -32768, -128, -1, 0, 1, 127, 128, 255, 32767 and the longword extremes |
| `withs` | `with` over a variable, a pointer changed in the body, an element (index changed), an element through a pointer across a call, nested and alias forms; `addr` stored and passed by value |
| `addr_values` | bead domain-pascal-j28d: `integer32(addr(x))` in differences (another unit's field offsets, `lea abs.l` and `sub.l #sym`; frame elements, both `lea`d), plus and minus a value (`add.l #sym`/`sub.l #sym`), stored as integers and read back through a pointer, passed by value |
| `nested` | uplevel reads and writes, siblings, recursion through the static link |
| `results` | results with junk above them, booleans, A0 pointers, `f := g(...)`, a result held across a call |
| `records` | 12-, 14- and 144-byte copies, through var parameters and pointers |
| `size_class_layout` | `dpc: --size-class-layout` (codegen-patterns 2, "Size-class layout"): statics and locals of every size class, a value parameter's copy, the result variable, an initialized static and a `define`d `extern`, each object filled and read back |
| `large_statics` | `dpc: --size-class-layout --data-temps=0x10` (codegen-patterns 2, "Size-class layout"): statics of more than 8192 bytes after the classes and the temporaries' stand-in, addressed absolutely (one below 0x8000, one 60000 bytes and more into the region, its base biased), through elements, fields, a `with`, `for` loops, an argument by address and a block copy |
| `pointers` | routine pointers (`jsr (An)`), a linked list |
| `pointer_targets` | bead domain-pascal-s9j: objects reached through a pointer passed by address (`p.f^` with the record held, a field through a slot, the enclosing routine's slot, a pointer local, a pointer in the unit's data) |
| `pointer_targets_more` | review of bead domain-pascal-s9j: two pointer locals and two slots in one argument list, a call after a push through a held slot, a nested routine called by a sibling (static link in A1), `p^` of a pointer local, `p.f^` with a field of the same held record |
| `initdata` | initialised data, repeat counts, variants, strings, a `static` local across calls |
| `packed_init` | bead domain-pascal-c0j8: initial values of packed records' bit fields (KBD's kbd_$state_table bytes), read back |
| `packed_bools` | bead domain-pascal-51e: packed arrays of booleans (ref 3.11.4.2, 3.15.5 p. 3-62): every element of a 64-element array set and cleared alone (each bit of each byte), read back by conditions and a function result; indices by address, by value, a `for` index, a frame local, a module variable; an initialised 16-element array from 2 |
| `packed_bools_all` | review of bead domain-pascal-51e: each of the 64 elements set alone and cleared alone, every byte and element checked, then set and cleared one by one; 256-element arrays from 1 and from 8 (the test's low-byte arithmetic wrapping); initial values of 1-, 2-, 3- (padded to 4) and 4-bit elements; signed and unsigned byte elements; elements as `while`, `repeat` and `and then`/`or else` conditions |
| `volatile` | a volatile variable re-read in a loop and in one expression |
| `ptr_a0` | bead domain-pascal-78n2: pointer locals assigned a call that no call follows, held in A0 itself, around out and var parameters, other pointers, `with`, `case`, `while`, sets, block copies, nested calls, `and then`, results |
| `park_int_if` | bead domain-pascal-1j61: an integer local held in D0 moved to an address register in the one `if` part that refers to it (`then`; `else` after a `then` ending in `return`) and first in an `if` whose condition dereferences it; both sides of each test |
| `park_int_if_edge` | bead domain-pascal-1j61: the same, with D0 held over a compound condition, statements, a loop and a nested `if` before the move, an out parameter written after the `if`, and a condition reading the local with arithmetic |
| `record_files` | bead domain-pascal-ra1ie: a `file of` a record opened with and without a status, rewritten, written, reset, read, `put`, `get`, `eof` and closed, the runner's stubs keeping the records (m68k only) |
| `abnormal_registers` | bead domain-pascal-ju4vz: a call of an `abnormal` routine that returns a second time with every register but A5, A6 and SP overwritten (`fault_$catch`/`fault_$throw`, `tools/exectest/stubs.s`): a `with`'s base, a static link, parameters, a `for` loop's index and limit and a function's result read after it (m68k, `--native-user` and `--m68k-data`) |
| `abnormal_loops` | bead domain-pascal-l8rpl: the same, the handler set in one pass of a `for` loop and signalled in a later one (the loop goes on with the passes left then), nested loops, an operand and other arguments held around the call |
| `transfer_fields` | bead domain-pascal-w0rj: fields and elements of type transfers of variables (`args_t(a).w`, `view_t(u).b1`, `words_t(l)[2]`): a longword `val_param` read as two words from its slot (four reads, never loaded whole), a UID local, a `var` longword, a table element at a run-time index, a transfer of a field of a transfer |
| `string_or_chain` | bead domain-pascal-tpvnc: plain `or`/`and` chains of 80-character string comparisons in program forms, jumping code (/usr/apollo/bin/dial_server_request 0x84CE) |
| `transfer_element` | bead domain-pascal-5sdxk: an array element at a run-time index passed through a type transfer to an `in` parameter is the element itself, not a copy (/sys/spm/spm 0xA530) |
| `and_or_rev8_7_127` | bead domain-pascal-tpvnc: thirteen conditions of plain `and`/`or` under Rev 8.7.127 (the whole condition, under `not`, booleans alone, with calls, members of `and then`/`or else` chains) over every combination of three inputs |
| `top_bit_zero` | bead domain-pascal-wkm5: a pinteger (`0..65535`) against 0 with the original compiler's signed condition (16#8000..16#FFFF below 0; the image's semantics, not ref 4.3.3's), alone, as a boolean, in MT_$ACQUIRE's `(x <= 0) or else (x > 16#4000)` by address, and as a record field |
| `be_*` | bead domain-pascal-5kgg: the best-effort paths (dpc without `--strict`), each test naming its warnings with `warns:`: `be_merge*` store merging kept apart; `be_params`, `be_blocks`, `be_andor`, `be_cmp`, `be_misc`, `be_onebit`, `be_packed`, `be_sets` and `be_x_*` the selector's (register and order choices, holds, late slot loads, element updates, block and 8-byte copies, comparisons, flags, `for` pointers, M$ARITH order, pushes, dead code); `be_l_*` the lowering's (narrowings, record results, set narrowing, converted copies, copy kinds); `be_sq4a` and `be_for_rtfrom` bead domain-pascal-sq4a's (a byte widened to a longword, a signed `M$OIS$WLW` remainder as a longword, M$ARITH operands both computed with calls, an empty `otherwise`, `goto` into a structured statement, `&`/`!`/`xor` of an address and a constant, `for` loops with a run-time lower bound) |
| `be_spill` | bead domain-pascal-qea9: bodies that do not colour, values spilled: eight longword parameters across a call (frame slots), five by-address parameters (loaded again from their slots), five `with` records across calls (parked in data registers; aliased), a loop with a call, data and address pressure together, a nested routine |
| `be_spill2`..`be_spill4` | review of bead domain-pascal-qea9 (adversarial spills): comparisons and `if`/`else` joins in loops, `case` in a `for` loop, `dbf` and `repeat` loops, sibling nested calls and nested routines reading their parent's parameters, pointers through run-time indices (one returned as a pointer result), booleans, words, by-address parameters |
| `index_parts` | bead domain-pascal-69fe: the index's constant part in the displacement (`a[i + 1]`, `a[3 + i]`, `a[i - 2]`), computed longword indices into arrays that fit narrowed to `.w` (`rshft(x, 10)`, with `+ 1`, MMAP_$INIT's `div 1024 + 1`) at both ends of a 1024-entry table, a longword variable kept `.l`, a word with a constant part into arrays beyond 32K bytes zero-extended (`pinteger`) and sign-extended (best effort, from -999) |
| `store_kept_flags` | bead domain-pascal-x6a1: booleans stored into elements whose index takes more instructions than the value, the value a test left to flags set before the statement (a parameter's entry load, a `subq` in memory, a local's store, the `add` that formed a register-held local, the `move` of an assignment to one): the value's instructions kept first, so the `s<cc>` reads them, both outcomes |
| `store_kept_flags_ptr` | bead domain-pascal-x6a1 (review): a pointer local stored from A0 and tested against `nil` on the store's flags, stored into an element whose index takes more instructions: the test noted, the store kept in order |
| `elem_ptr_calls` | bead domain-pascal-do4s: calls through routine pointers in elements of the unit's array (the element's `lea`, the pointer through it; a field within a byte and one beyond), function results set on one path only after a call, a status store's `bra` past the status test (an `else if` chain into `seq`; a loop's `exit` after `clr` past the test and its `bne`; `goto` on the test after one of two errors) |
| `nosave` | bead domain-pascal-7c4j: calls of `options(nosave)` routines (ref 5.5.8), whose stubs clobber D2-D7/A2-A4: a `val_param` parameter loaded at entry (the bead's repro), by-address slots, value-parameter copies, register-held locals and a `for` counter in a loop, a nosave function's result, an M$ARITH product kept; the caller's D2-D7/A2-A4 given back |
| `rule_1988` | bead domain-pascal-5buv: Apollo's 1988-10 record alignment rule under `--compiler-date=1989-07-28` (/com/cmf's pos_t): an 18-byte record with a longword at 0 on a 20-byte stride in an array indexed at run time and as a field, `sizeof` 18 for the record and 100 for 5 of them, an element copy of 18 bytes that leaves the padding after it alone; a char array at an odd offset (/com/rwmt) |
