# dcc: which data model

2026-12-24, by domain-pascal and domain-c.  For the owner's choice; the
prototype does not wait for it.  Bead domain-pascal-x7c92.

**State:** the mode is `dpc --target=arm64-apple-darwin --m68k-data`.
Domain-c's first program, four units of Apollo's compiler unchanged
(`gspace`, `strings`, `sortidntk`, `htm`), runs on macOS and prints what it
prints on the m68k.  The execution tests pass with the m68k's expected
output (`tests/exec/aarch64_m68k.txt` lists those left out).  Missing: the
`PAS_$` run time, `PFM_$CLEANUP`, the floating point traps.

dcc is Apollo's C compiler as a macOS arm64 program: domain-c's Pascal
sources, compiled by dpc.  A plain compile is 95 units, about 124,000 lines
(domain-c's count).  The sources were written for one data model: 4-byte
pointers, big-endian longwords, no alignment above 2.

**Recommendation: (a), the m68k's data model as a mode of the macOS
target.**  The sources stay as they are.

## The two ways

| | (a) the m68k's model in the macOS target | (b) sources corrected for 8 bytes, little-endian |
|---|---|---|
| changes to domain-c's sources | none | about 5,900 accesses to a tree node by its m68k offset |
| does the compiler find them | nothing to find | no: 1,267 of them are in units that compile today without a message |
| the m68k build | the same source | must stay identical, though the sources are its reconstruction |
| the object file it writes | right as it lies in memory | every record written needs a byte swap |
| cost at run time | a `rev` for each word or longword loaded or stored | none |
| changes to dpc | a third variant of the aarch64 back end | none |
| later x86-64 port | the same model (`bswap`) | the sources serve as they are |

(b)'s risk is the silent one: a wrong offset compiles, and gives a wrong
tree.  (a)'s risk lies in one place, the back end, and the execution tests
show it.

## How (a) works

**The arena** is the program itself.  macOS gives no memory below 4 GB to an
arm64 program, so a pointer cannot simply be a small address.  But it loads
a program just above 4 GB, and 4 GB is where the lower half of an address
starts at 0 again.  Measured (300 runs of a test program): the code, the
data, the main thread's stack and 256 MB got from `mmap` with a hint of
16#120000000 were between 4 GB and 6 GB every time; the system's libraries
are above.  So nothing is moved and no register is given up:

- the heap is `mmap` memory in that range;
- the stack is the main thread's, 8 MB;
- the start-up code checks that all of it is below 6 GB, and stops with a
  message if not.  macOS does not promise it.

**A pointer** is 4 bytes: the lower half of the host address.

- To make a pointer of an address takes nothing.
- To go through a pointer takes one instruction, `orr x, x, #0x100000000`.
- `nil` is 0.  Going through `nil` is a fault, as on Domain/OS, as long as
  macOS moves the program away from 4 GB, which it does on each start.
- They are below 2 GB: `gspace_$release` compares them as signed.
- A pointer to a routine is the same: code is in the range too.  C calls it
  like any function, after adding 4 GB.

**Data** lies as on the m68k, big-endian.  A load or store of 2 or 4 bytes
has a `rev16` or `rev` beside it; bytes, copies and comparisons with 0 need
none.  A double is 8 bytes in that order: `rev` on all 8, then `fmov`, so
the units that reach one as two longwords find the high one first.  The
layouts, sets and packed fields are those the SAU 31 target has
already.

**Static data.**  A pointer in initialised data is written as the distance
from itself, and the start-up code makes the pointer of it, from a list the
compiler writes.

**Calls to macOS** go through C.  C written for this mode has a header with

- macros that turn a pointer of ours into a C pointer and back;
- loads and stores of a big-endian word or longword (`__builtin_bswap32`).

An address of C's own, as `malloc` gives, may lie anywhere: what Pascal gets
must come from the heap above, the stack or static data.

Apple's convention, with 4-byte pointers:

| | |
|---|---|
| an argument by address (all without `val_param`) | the pointer, in a w register |
| a byte or word by value | the caller extends it to 32 bits, by its type's sign; the callee need not mask it |
| a byte or word as result | the callee extends it to 32 bits the same way |
| `boolean` | a byte, 0 or 255, extended with zeros: C must return 255 for true, and test for "not 0" |
| a pointer as result | the pointer, in w0 |
| a record, set or array of up to 4 bytes, by value or as result (`status_$t`) | a number in w, as in D0 on the m68k |
| a larger one as result, or any under `c_param` | a pointer to its place is the first argument |
| a real | in s or d registers |
| the ninth argument and later ones | on the stack at their own size, in the machine's order; a pointer has 4 bytes |

In a register a number is a number: only memory is big-endian.
The tables in `c_data.asm` become static data.

**The preprocessor** is a program of its own: Apollo's compiler starts it
for ANSI C, which is its default (domain-c).  So dcc starts one program, a
C routine's work; without `-xansi` the compiler uses its own.

**The run time.**  dpc's: `PAS_$NEW` and the other `PAS_$` names, and
`PFM_$CLEANUP`, which comes back twice.  Domain-c's: the system's names
(`IOS_$` and so on).

- `pfm_$cleanup_rec` has 64 bytes, and arm64 has about 170 to keep.  The
  record holds the number of a side record, which the run time keeps
  and frees with `PFM_$RLS_CLEANUP` or when the handler is used.
- Floating point is compiled inline, and `kfold` and `c_expr_sem` rely on
  its faults (domain-c).  The start-up code sets FPCR bits 8 to 10, so that
  division by zero, overflow and invalid trap.  macOS delivers them as
  SIGILL (measured by domain-c); the handler makes the `fault_$` status of
  it and calls `PFM_$SIGNAL`.  C that calls macOS turns the traps off for
  the call.
- An integer division tests for zero and traps, as for Domain/OS user code:
  arm64 itself would give 0.

## What it costs

Domain-c's first program, its units unchanged, in both models (CPU time, the
least of 9 runs on a busy machine: rough figures):

| Routine | Work | (a) | (b) |
|---|---|---|---|
| `idntk` with `strings_$memcmp` | 4,000 names, each entered and looked up | 2.9 ms | 2.4 ms |
| `sortidentifiers` | the 4,000 names | 1.1 ms | 1.0 ms |
| `htm_$hash_string` | 8 MB, bytes inside a longword, the worst case | 68 ms | 55 ms |
| `gspace32` | 400,000 blocks of 64 bytes | 15 ms | does not compile |

(a) costs 6 to 24 per cent.  dpc's code without an optimiser costs more: C at
`-O2` takes 23 ms for the same table-driven hash.

What (b) showed on the same units, without a change to them:

- `gspace.pas` is refused: it takes pointers for `integer32`.  For the
  timings a C routine stood in for it.
- `htm.pas` compiles and is **wrong**: the hash of `123456789` is
  `0x639198a9`; on the m68k and in (a) it is `0xc6d9340b`.
- `strings.pas` compiles and is **wrong**: `idntk` allocates `len + 18`
  bytes, and with 8-byte pointers the name starts at 22, so that each node
  runs 4 bytes past its block.

## Not settled

- Whether each folded constant has the same last bit as `fpp_$` gives:
  domain-c compares it with Apollo's trees.
- Apollo's preprocessor has no reconstruction.  Until it has, dcc starts
  the Mac's `clang -E`, or what `$DCC_CPP` names (domain-c).
- `sort` compares 4,096 characters and may read past a chunk's end: the heap
  must be mapped there.
- A debugger shows such variables with their bytes turned round.
- The owner's decisions of 2026-11-12 for the ordinary macOS target stand:
  this is a mode beside it.

## Next

1. The run time for the mode.
2. The whole front end, which domain-c runs today as an m68k program in an
   emulator, with trees equal to Apollo's for three C files (341 lines):
   the same files, the same trees.
