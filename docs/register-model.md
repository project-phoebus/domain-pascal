# A model of the original compiler's register use (design note)

Status: **hypothesis, partly tested** (step 2, 2026-11-04).  Nothing here is implemented as
described.  It is the plan for replacing a growing set of narrow
register rules with two general mechanisms.  Every claim about the
image cites `docs/codegen-patterns.md`, which holds the evidence; this
note only connects the pieces.

## Why

`dpc` reproduces the original's register use through many separate
rules, each fitted to a few image sites.  Each is right where it was
fitted, but they overlap, interact in ways no one designed, and keep
growing.  A compiler of the 1980s would not have been written that way.
The reference names the general features it has (ref 6.4.24, pp.
6-27..6-32; codegen-patterns 12.4):

- "Permits values to remain in registers across statements" (`-opt 0`);
- "Computes multiple occurrences of the same expression within a
  statement only one time" (`-dba`);
- "Eliminates some global common subexpressions" (`-opt 1`);
- "Global register allocation allows local variables to have their
  values placed in machine registers" (`-opt 3`, the default, p. 6-29).

The hypothesis is that most of `dpc`'s register rules are facets of two
mechanisms that match those descriptions:

- **A. A register-contents cache.**  The code generator records which
  register holds the value of which memory location or expression, and
  reuses it until something invalidates it.
- **B. Global allocation of locals.**  Eligible variables are candidates
  for registers, and a colouring allocator with a spill cost decides
  which stay in memory.

## A. The register-contents cache

### The model

An entry says "register R holds the value of K".  K is one of:

- a **variable in memory**: a frame slot, a variable of the unit's data,
  another unit's variable, or an object through a pointer held in a
  register;
- a **computed expression** over such variables: a widening, a scaled
  index, a product by a constant (R7's kinds).

An entry is **created** when:

- a load puts a variable into a register;
- a store writes a register to a variable (the register then holds it);
- an expression is computed.

An entry is **used** for a non-destructive read: a compare, a test, a
push, or a base or index of an address.  A destructive use, such as
two-address arithmetic into the register, copies a computed value (it
has no memory home) but reloads a variable from memory.  This is
**Uncertain**; see P4.

An entry is **killed** by:

- a write of its register;
- a store that may alias K (R7's `store_may_write` rules);
- a label that a branch from before targets (a join);
- a loop's back edge;
- a call, for scratch registers.  Whether entries in callee-saved
  registers survive a call is open (P5).

### What it subsumes in `dpc` today

| `dpc` rule (code) | codegen-patterns | As a cache effect |
|---|---|---|
| Compare right after a store reads the register (`Selector::compare`) | 7.1, "A compare with a nonzero constant right after a store" (23 / 0) | store-created entry, used by the next compare |
| Stored locals pushed from the register (`Selector::forwarded`) | 12.5, "Stored locals pushed from the register" (86 / 5 with no call) | store-created entry, used by a push; killed by a call (38 / 10) |
| Operator results reused across statements (`cse_value`, `cse_valid`, `store_may_write`) | 12.4 R7 | expression entries, with R7's kill rules exactly |
| One-variable compare chains (`chain_variable`, e71f68b) | 7.1, "A chain of comparisons of one variable" (88 / 4) | load-created entry used by the chain's later compares |
| Within-statement double reads | 12.4 R8 (0xE0283C reads `(2,A2)` once for two compares) | the same, inside one statement |
| A framed pointer local dereferenced through A0 while A0 holds it (`a0_holds`) | 3, 12.5 (bead domain-pascal-500) | store-created entry from a call's A0 |
| Load flags used by the test after it (`assigned_flags`, the chain's first test against 0) | 7.1, "Flags of a load" | the condition codes as one more cached fact |
| Another data section's block reloaded after a call (`other_base`) | 11 | an address entry killed by a call |
| Frame-cached locals (not modelled; bead domain-pascal-g67r) | 12.5; ../source's register-allocation survey, 37 sites | a slot a callee wrote, loaded once; the entry then lives across statements |

### Predictions to test against the image (step 2)

- **P1. Labels kill entries.**  AST_$PURIFY's `(chunks = 0 and then s
  = more) or else s = incompat` compares `s` in memory twice
  (0xE05B14, 0xE05B1E), the one memory-form chain the 88 / 4 scan could
  not explain.  0xE05B1E is the target of the `bne.s` at 0xE05B12: the
  entry would be killed there.  **Checked** at this site.  Still to
  check: ASKNODE_$WHO_REMOTE 0xE6668E.
- **P2. Plain-load entries and statement boundaries.**  R8 says plain
  variable reads are not kept across statements: PROC1_$AS_ID is re-read
  for each use (FIM_$ACKNOWLEDGE 0xE0A972, 0xE0A980, 0xE0A99A).  Yet
  frame-cached locals are loaded once and reused across statements.
  Candidate split: frame slots stay cached across statements, while
  memory through a pointer or in another unit is re-read.  R8's sites
  are another unit's variable and an object through a pointer.  To
  check: every R8 site and every frame-cached site, by kind of memory.
- **P3. Store-created entries live across statements.**  Forwarded
  pushes say yes (86).  To check: the 5 slot-pushed exceptions (0xE02D6E,
  0xE141CA, 0xE611E2, 0xE6B828, 0xE771F4) for a kill this model
  predicts, such as a label or an aliasing store.
- **P4. A destructive use reloads a variable rather than copying its
  cached register.**  0xE085E8 `move.w (-0xa6,A6),D3` after `move.w
  D1,(-0xa6,A6)` at 0xE085DA, with D1 unchanged, then `lsr.w #3,D3`
  (also 0xE30D5A, 0xE871DE).  A computed value, which has no memory
  home, is copied (0xE177D0 `move.l D1,D3; add.l (0x14,A5),D3`).  To
  check: the count of each form.
- **P5. Calls.**  R7 counts, after a call, sums 25 reused against 162
  computed again, and sign extensions 11 against 6.  Under the model,
  entries in scratch registers die and entries in callee-saved
  registers may survive.  To check: whether every reuse after a call is
  in D2-D7/A2-A4 and every recomputation was in D0/D1/A0/A1.  If so,
  "calls kill scratch entries" is the whole rule.

### Step 2 results (2026-11-04)

**Method.** `tools/cachesurvey.py` walks each compiled routine
(first instruction `link`, no `jmp` table).  It tracks entries "register
R holds memory operand M" created by loads and stores, and kills them at
writes of R, at writes of M or of memory that may alias it, and at writes
of a register M's address uses.  It does *not* kill at joins or calls; it
flags them instead, so the counts show what the original did there.  A
join flags an entry only when some branch into it comes from before the
entry was created, or from after the join (R7's rule).  Calls kill the
scratch registers.  At each later use it records a *reuse* (the register
is read for M again) or a *reread* (M is read from memory while a
register still holds it), by the kind of use and by the entry's origin.

It runs over the image (`tools/alldis.py 2 68000`; `9 68020`) and over
dpc's objects for the same routines (`tools/objdis.py`, ../source
096ca5c7 built with dpc e71f68b): 1164 routines on SAU2, the same count
on SAU9.  The image counts alone mix the cache with mechanism B: a local
held in a register looks like a cached slot.  The dpc counts are the
control.  dpc already models B to 96.8% (`tools/regalloc_check.py`), so
what differs between the two is mostly the cache.

**Straight-line code** (no killing join, no call between), the image
against dpc, reuse / reread.  Frame slots, parameter slots and objects
through a pointer; unit and absolute variables show the same shape on
smaller counts:

| entry from | use | SAU2 image | SAU2 dpc | SAU9 image | SAU9 dpc |
|---|---|---|---|---|---|
| a store | push | 83 / 4 | 23 / 25 | 83 / 7 | 23 / 25 |
| a store | operand of an operation | 43 / 0 | 5 / 0 | 63 / 0 | 10 / 1 |
| a store | stored elsewhere (`move Rn,<mem>`) | 67 / 3 | 22 / 3 | 53 / 3 | 24 / 4 |
| a store | compare / test | 44 / 11 | 31 / 18 | 65 / 8 | 43 / 24 |
| a store | into another register, changed in place | 20 / 8 | 5 / 45 | 20 / 9 | 5 / 55 |
| a store | into another register | 40 / 16 | 13 / 58 | 30 / 15 | 6 / 63 |
| a load | compare / test | 295 / 4 | 165 / 6 | 305 / 3 | 177 / 11 |
| a load | bit test | 62 / 1 | 12 / 3 | 104 / 10 | 42 / 9 |
| a load | operand of an operation | 39 / 0 | 6 / 5 | 65 / 1 | 8 / 6 |
| a load | into another register | 45 / 89 | 18 / 313 | 44 / 111 | 14 / 384 |
| either | read-modify-write of the memory itself | 3 / 43 | 1 / 23 | 12 / 30 | 1 / 15 |

What the rows say:

- **F1. A stored value stays in its register and serves later reads**
  (P3 confirmed).  After an assignment stores register R into M, the
  image reads R for M at 88% of later uses (305 / 42 on SAU2), of every kind: pushes,
  operands, copies to other memory, tests, and copies into another
  register.  dpc does this only for a push or a compare right after the
  store (12.5, 7.1): its pushes are 23 / 25, and its copies 5 / 45 and
  13 / 58.  This is the largest gap.
- **F2. A loaded value serves the uses of its own expression, but a
  later load rereads memory** (P2 replaced; **corrected** in "Step 3,
  F2": what decides is the register's class, not the expression).  A load-created entry is
  reused by compares, bit tests and operands (295 / 4, 62 / 1, 39 / 0).
  But where the value is wanted in a register again, the image mostly
  loads it from memory (45 / 89).  That is R8, "plain variable reads are
  not kept across statements" (AST_$INVALIDATE 0xE066BC `movea.l
  (-20,A6),A0` again with A0 unchanged since 0xE066AE).  It holds even
  between the arguments of one call (AST_$UPDATE 0xE0191C, 0xE01924,
  0xE01930 load `(8,A2)` three times).  So a plain load's entry lives for
  its expression.  The kind of memory does not matter: frame slots 4 /
  34.  The P2 split (frame slots cached, other memory not) is
  **refuted**.  The frame-cached locals (bead domain-pascal-g67r) need
  another explanation, probably B (a local becoming a candidate once its
  address no longer escapes).
  **Rev 8.89 keeps the value** (Reported by domain-c, gap 122; bead
  domain-pascal-07mtr): a field loaded again through the same pointer, with
  no store, call or label between, is the first load's value, and what is
  loaded between takes another register.  OPT_VEC_$PROCESS_LOOP, cc.m68k
  0x967C0: `movea.l (56,A2),A0`, `movea.l (48,A2),A1`, `movea.l
  (40,A0),A1`.  So is a field taken out with a mask and a shift, and an
  `else` part one branch reaches has what its test loaded:
  VARN_FROM_FORTRAN_SYMBOL, cc.a88k 0xAA0C6, one nibble compared with 3,
  then 5, then stored.  Implemented before allocation
  (`cache::share_loads`); the mean over DOMAIN C goes from 0.7894 to 0.7900,
  three to one nearer, ENSURE_PARENTAL_CORRECTNESS and
  LIST_TREE_$PRINT_TREE identical in both compilers.  On SAU2 the rule for
  loads is 14 nearer, 19 further, so the kernel keeps F2.  Not done: the
  last load into A1 (`dpc`: A0, which dies there), and a value in two
  forms (a nibble in a word and in a longword).  Golden
  `regalloc/field_loaded_again`, exec test `nonlocal_label_state`.
- **F3. Destructive uses copy** (P4 refuted as stated).  A cached value
  needed in another register to be changed in place is copied far more
  often than reloaded (20 / 8 from stores, 26 / 3 from loads on SAU2).
  0xE085E8 and its like are the exceptions, not the rule.
- **F4. Joins** (P1 consistent).  Across a join that some path enters
  without the entry, the image's reuse rates match dpc's (frame stores
  81 / 82 against 25 / 44; pointer loads 69 / 36 against 46 / 25).  The
  reuses there are mechanism B's held variables, which dpc reproduces;
  nothing shows a cache entry surviving such a join.  AST_$PURIFY
  0xE05B1E is the direct case.
  **A label only branches reach** (Verified; bead domain-pascal-f7nf8) is
  no such join: it keeps what every branch there agrees on, whatever the
  code laid out before it did.  DIR_$FIX_DIR 0xE53EEC `move.l D0,(A3)`:
  D0 from the test, though the `then` part between made a call.
  Implemented in `store_cache` for data registers (AUDIT_$OPEN_LOG reads
  memory, not the A0 its test used).  A `tst` there reads memory
  (XNS_IDP_$OPEN 0xE187FA, XNS_IDP_$RECEIVE).  A value both arms of an
  `if` store is not kept past its end (NETWORK_$REPORT_FAILURE).  SAU2:
  51 routines nearer, 11 further, 6 newly identical; the further ones
  (PROC2_$SUSPEND, PMAP_$FLUSH, TPAD_$DATA in part) load again and are
  not explained.  Golden `regalloc/else_keeps_test`.
  Not a copy loaded into a register cleared wider for it (`clr.w D0;
  ...; move.b c,D0` for a set test's `btst`): the `else` part reads the
  byte in memory again (Verified in Rev 8.89 images: cc.a88k
  alias_$ind_for_captured_lvalue `cmpi.b #14,(-6,A6)`, get_integer
  0x556B6 `cmpi.b #65,(11016,A5)`, get 0x55B70 loads it again; Reported
  by domain-c; bead domain-pascal-8l3v6).  Rev 8.89 mean 0.7900 ->
  0.7901 (7 routines nearer, 5 further by register choices nearby);
  SAU2 and SAU7 1 nearer.  Golden `regalloc/else_widened_copy`.
- **F5. Calls** (P5 not settled).  Entries in callee-saved registers
  mostly survive a call: SAU2 frame stores 31 / 9, pointer loads 24 / 2,
  frame loads 17 / 3.  Those counts mix in B's held locals, so "calls
  kill only the scratch registers' entries" is not yet separated from
  B.
- Read-modify-write instructions work on the memory (`addq.l #1,(d,A6)`,
  `bset #n,(An)`) even while a register holds the value (memory 43
  times, the register 3 on SAU2).  That is a form choice, not a cache
  miss.

**The revised model of A.**

- Entries created by **stores** (assignments) live until killed: a
  write of the register, an aliasing store, a join entered from before,
  or a call for a scratch register.  This is the reference's "permits
  values to remain in registers across statements".
- Entries created by **loads** into a data register live as stored
  ones do; a load into an address register makes no entry ("Step 3,
  F2", which corrects F2 as first written).
- **Computed values** (R7) live across statements, under R7's kill
  rules.
- A use that changes the value in place copies the cached register
  (F3).  Read-modify-write instructions use memory.

### Step 3, F1 (2026-11-04): store entries implemented

`crates/dpc-m68k/src/cache.rs`, run on the allocated body (with its
spills) just before scheduling:

- An entry "register R holds location L at size S" is made by `move.S
  R,M`.  L is M, or "the pointer variable V holds + d" when M goes
  through an address register a `movea.l` loaded from V.  So the entry
  outlives reloads of the base, as when `p^.f := x; ...; y := p^.f`
  reloads `p`.
- Entries end at: a write of R; a memory write that may overlap L or
  V; a join entered from before the entry (F4); the instruction after
  an unconditional transfer; a call (12.5: a stored local is pushed
  from its slot after a call 38 times, from a callee-saved register
  10).
- While an entry lives, whole reads of L read R:
  - moves and pushes (a push from an address register is `pea (An)`,
    codegen-patterns 1.5);
  - `cmp`, `cmpa`, `cmpi`, `tst` and `add`/`sub` take any register;
    the logical operations take a data register only;
  - a `tst` right after the store stays on memory (0xE0280A; SAU9
    CT_$CONTROL 0x3C478198, with a reload of the pointer between).
- A load into the register that already holds the value is dropped.
  So are base loads the rewrite left dead.

It works on physical registers because the image's cache is
opportunistic for most uses.  Reusing at selection time instead extends
the register's life and changes the allocation: PROC1_$CREATE_P
0xE151A0 reuses D0 for a `case` selector and then pushes from the slot.
The one exception is a push of a local stored by an earlier statement.
dpc keeps its selection-time rule for that (`Selector::forwarded`,
12.5).  Removing it lost three byte-identical routines (SIO6509_$XMIT,
...): there the original keeps the register for the push.

Measured over ../source 096ca5c7, `routine_compare.py`:

- SAU2: mean 0.78165 -> 0.78203, byte-identical routines 237 -> 238
  (FIM_$GET_USER_PC and RIP_$ANNOUNCE_NS gained, MST_$FIND lost to a
  constant-pool offset), 72 routines up, 39 down.
- SAU9: 0.77162 -> 0.77204, identical 241 -> 242, 90 up, 37 down.

The downs checked are positional (pool offsets, `bsr` distances) or
stem from other forms.  LOG_$ADD, for example, adds to memory in place
(`add.w D1,(A0)`) where dpc loads, adds and stores.  The survey's rows
after a store, SAU2, image / dpc before / dpc now:

| use | image | dpc before | dpc now |
|---|---|---|---|
| push | 83 / 4 | 23 / 25 | 37 / 4 |
| operand of an operation | 43 / 0 | 5 / 0 | 40 / 0 |
| stored elsewhere | 67 / 3 | 22 / 3 | 24 / 1 |
| compare / test | 44 / 11 | 31 / 18 | 44 / 9 |
| into another register, changed in place | 20 / 8 | 5 / 45 | 25 / 0 |
| into another register | 40 / 16 | 13 / 58 | 39 / 11 |

The proportions now match.  The smaller counts in pushes and stores
elsewhere come from dpc's code offering fewer such store-then-read
pairs, not from the cache.

### Step 3, F2 (2026-11-05): load entries

F2 as first written, "a load lives for its expression", is **wrong**:
NETBUF_$ADD_PAGES 0xE0EB06 and XNS_IDP_$REGISTER_ADDR 0xE192AA load for
a condition and reuse the value in the `then` part.  What decides is the
class of the register holding it (`tools/cachesurvey.py`, "by holder";
SAU2, straight-line code, register read / memory read again):

| value loaded into | wanted as | image | dpc before |
|---|---|---|---|
| a data register | a compare / test | 304 / 4 | 164 / 6 |
| a data register | a bit test | 73 / 1 | 22 / 3 |
| a data register | an operand of an operation | 48 / 0 | 4 / 4 |
| a data register | stored elsewhere | 45 / 3 | 4 / 14 |
| a data register | another data register | 35 / 5 | 14 / 67 |
| a data register | a push | 21 / 2 | 4 / 1 |
| an address register | another address register | 6 / 84 | 3 / 243 |
| an address register | a push | 0 / 9 | 0 / 15 |

So:

- **A value loaded into a data register is cached like a stored one**,
  across statements, including into the `then` part of the condition
  that loaded it.  `crate::cache` makes these entries too.
- **A pointer loaded into an address register is loaded again**: this
  is what R8 was seeing (AST_$INVALIDATE 0xE066BC, AST_$UPDATE 0xE01930).
  No entry is made for one.  So R8's title is too broad: FIM_$ACKNOWLEDGE
  re-reads PROC1_$AS_ID because its register was changed in place.

Exceptions left unmodelled, the image loading again:

- after a forward join, 5 against 37 (tty_$i_put_chars 0xE1B0F6);
- across a call's pad, 4 against 118 (MMAP_$INSTALL_PAGES 0xE0CE38,
  MMAP_$INSTALL_LIST 0xE0CDD2, MMAP_$RECLAIM 0xE0D9C8, PROC2_$WAIT
  0xE3FE5E).

**The compare chains** (`chain_variable`, codegen-patterns 7.1) are the
part a post-allocation pass cannot do, since the first compare must
become a load.  They now take ordered relations too.  Two compares of
one operand with constants, a conditional branch between, none at a
join: 108 loaded (19 ordered: AST_$LOAD_AOTE 0xE0285A), 4 in memory, two
of those hand assembly.  At a join the second compare is on memory
(AST_$PURIFY 0xE05B1E, PROC2_$GET_INFO 0xE408B2): P1 again.

Measured over ../source 096ca5c7, `routine_compare.py`, from 34ffe6e:

- SAU2: mean 0.78203 -> 0.78299, identical 238 -> 239, 115 routines up,
  20 down;
- SAU9: 0.77204 -> 0.77288, identical 242 -> 242, 122 up, 35 down.

The ordered chains alone were 43 up and 1 down on SAU2.  The downs
checked are positional (a filler, a pool offset) or a register the
allocator placed differently (NET_IO_$CLEANUP_NIL).

## B. Global allocation of locals

### The model

- **Candidates:** scalar locals of 1, 2 or 4 bytes and pointers whose
  address is not taken, not read in part and not reached by a nested
  routine; `for` indices; parameter values and parameter addresses
  (12.2); held expression values (A); stepped pointers (7.4).
- **Colouring:** a candidate that crosses a call needs a callee-saved
  register; otherwise D0/D1/A0/A1 are allowed (12.4 R1, R3; the survey:
  79% of scratch-held locals cross no call).  The colouring order is not
  identified (12.4 R1a: no published order explains it).
- **Spill cost:** a candidate stays in memory when a register gains it
  nothing, or when it loses the colouring.
  - Gains nothing: a value only pushed or passed as `p^` is as cheap
    from the frame (12.5 exception (a); `register_locals`'s "every read
    pushes it", 125 / 5).
  - Loses the colouring: under pressure, the candidate with fewer
    references is spilled (33 / 13 on SAU2, 11 / 12 on SAU9: weak).

### What it subsumes in `dpc` today

| `dpc` rule (code) | codegen-patterns | As an allocation effect |
|---|---|---|
| Data locals in registers (`register_locals`) | 12.5 | candidates; push-only ones gain nothing |
| Pointer locals assigned from calls (`call_pointer_locals`) | 3, 12.5 | candidates |
| Loop pointer locals (`loop_pointer_locals`) | 12.5 | candidates |
| Other pointer locals (`free_pointer_locals`, exceptions (a) and (b), `forwarded_push`) | 12.5, "Pointer locals, both CPUs" | candidates; (a) gains nothing; `forwarded_push` is a one-use candidate |
| Dropping the fewest-read pointer local when the body does not colour (`DROPPED_PTRS`) | 12.5 | the spill choice |
| Parameters loaded at entry vs. reloaded | 12.2 | parameter values and addresses as candidates (survey: "no rule fitted") |
| Holds through calls | 12.4 R4 | live ranges longer than liveness: allocation granularity |
| Value-parameter copies held | 1.2 | candidates |
| A program's own variables held in registers (`isel::statics`, bead domain-pascal-2w9l) | 12.5, "A program's own variables" | candidates; a call taking the address stores and reloads the home |

### Step 4 begun (2026-11-05): what the image's extra registers hold

Over the 791 SAU2 routines where the image and dpc have one `link` size
and lengths within 15% (image / dpc at 4cc92e8):

| | image | dpc |
|---|---|---|
| registers saved at entry | 2230 | 1743 |
| parameter slots loaded into an address register | 1596 | 1801 |
| parameter slots loaded into a data register | 378 | 269 |
| frame slots loaded into an address register | 252 | 311 |
| frame slots loaded into a data register | 236 | 182 |

(The earlier "232 against 84" for pointer reloads overstated this: it
counted only reloads while a register still held the value, over map
symbols that can span several routines.)

Saved registers by what first writes them: D registers from a parameter
slot 269 / 158, A registers from a `lea` 167 / 114, D registers from a
register copy 115 / 65, A registers from a constant 58 / 25.  The D
registers from a parameter slot split into words and bytes, which agree
(115 / 116), and longwords dereferenced through a copy `movea.l Dn,Am`,
104 / 4: **parameter addresses in data registers** are the largest single
difference.

**It is register pressure, not a class rule by use.**  Of the 202
parameter addresses held in D2-D7 and dereferenced, 169 are in routines
that use all of A2-A4.  In such routines, of the longword slots, 578 are
held in A2-A4, 212 in D2-D7, 156 loaded again.  So an address value
overflows into a data register when the address registers run out.  This
replaces the note's earlier guess of a class choice by use counts.

**Implemented** (`spill.rs`): `dpc` spilled such a value by loading it
again from its slot.  Where a data register looks free it now parks it,
`move.l (d,A6),Dw` with `movea.l Dw,At` before each read (MAC_OS_$OPEN
0xE0B24A D6, D7), and loads it again otherwise.  Best effort: `spill.rs`
still chooses which value overflows, and the image's choice is not
known.  FILE_$UNLOCK_PROC keeps `(8,A6)` in D3 and the others in A2-A4,
where dpc parks others.  From 4cc92e8, over ../source 096ca5c7:

- SAU2: mean 0.78299 -> 0.78368, identical 239 -> 238 (FILE_$OLD_AP, 2
  bytes of filler), 81 routines up, 49 down;
- SAU9: 0.77288 -> 0.77345, identical 242 -> 241, 78 up, 54 down.
- The table above, dpc after: saved 1822 of the image's 2239, address
  register loads of parameter slots 1541 of 1621, data register loads
  357 of 378 (792 routines, as the set shifts slightly).

Which value overflows: over the 72 routines holding entry-loaded slots
in both classes, a slot in a data register, against one in an address
register, has fewer uses 126 / 61 and its first use later 176 / 62.  As
a choice these do **not** beat `spill.rs`'s score (live instructions per
naming instruction) on SAU2, whose mean is 0.78368: fewest uses over all
values 0.78118 (it picks short temporaries), fewest uses among
parameters 0.78351, latest first use among parameters 0.78287.  None was
kept.

Address constants and `lea` results: the image has about as many as dpc
(`lea` 1292 / 1305, `movea.l #sym` 620 / 681) but in A2-A4 about twice as
often (`lea` 369 / 216, constants 111 / 33).  Most of those cross no call
(`lea` 163 / 86, constants 66 / 21): A0 and A1 are busy with other values
(RINGLOG_$LOGIT 0xE1A2F2), so this is the colouring order again.

### Step 4: the register a new value takes (2026-11-05): a refuted rule

**Refuted: "a new value avoids a register that still holds a valid memory
value".**  It looked right.  When the lowest dead register holds such a
value and another is free, the image takes the other (stored in a data
register 212 / 78, loaded 254 / 152, stored in an address register 27 / 16)
where dpc mostly evicts (97 / 399, 104 / 473, 13 / 79).  START_MEM_LITES
0xE0C462 is the clean example: `move.w D0,(6,A5)`, then the next statement
in D1.  It would have tied the cache to the allocator and might have
covered R4 and R6.

Two things refute it.

Implemented as a preference (a new value takes such a register only when
none other is free), it does not pay, on SAU2 from a mean of 0.78368 with
238 identical:

| Variant | Mean | Identical | Up / down |
|---|---|---|---|
| all entries, both directions | 0.78283 | 235 | 105 / 149 |
| new value only | 0.78317 | 236 | 106 / 142 |
| and not a value copied to a physical register | 0.78338 | 237 | 106 / 139 |
| and not a register read by a compare since written | 0.78371 | 240 | 92 / 105 |
| and not a parameter slot's load | 0.78379 | 241 | 85 / 95 |
| and only values with one definition | 0.78388 | 239 | 35 / 31 |
| stored entries only | 0.78373 | 239 | 71 / 67 |

Each exclusion came from reading the image's evictions: a value bound for
the result register (BAT_$GET_BAT_STEP 0xE3BB58 `move.w (-544,A0),D0`), a
value last compared (HINT_$GET_NET 0xE49CC0 `move.w (10,A1),D0` over `(8,A1)`,
which was also in D0), a parameter held in a register (FLP_$SHUTDOWN
0xE3E228 `clr.w D0`, DMA_$CHECK 0xE0A3A6).  The gain shrinks to noise as the
rule shrinks.  Nothing was kept.

And the control, which should have come first.  `tools/getregsurvey.py`
counts a new value whose lowest candidate register is free over the value's
whole range (no call, no loop), by what that register last held:

| Lowest register last held | SAU2 image: lowest / another | SAU9 image | dpc, SAU2 |
|---|---|---|---|
| nothing since entry | 469 / 89 | 527 / 96 | 441 / 64 |
| a constant | 474 / 178 | 533 / 181 | 790 / 194 |
| a call's clobber or result | 1192 / 971 | 1301 / 1060 | 1708 / 229 |
| a computed value | 682 / 542 | 707 / 644 | 1613 / 150 |
| a load, memory value still valid | 132 / 215 | 179 / 251 | 409 / 50 |
| a load, entry gone | 170 / 287 | 205 / 301 | 336 / 122 |
| a store, memory value still valid | 64 / 180 | 80 / 169 | 357 / 37 |
| a copy of a register | 66 / 115 | 81 / 131 | 135 / 206 |
| an `scc` | 17 / 40 | 21 / 51 | 51 / 51 |

A load is passed over just as often when its entry is gone (63% on SAU2)
as when it is valid (62%), so memory validity is not what the image is
responding to.  The earlier ratio was real but belongs to loads and copies
in general.

The larger result is the one the rule hid.  **Lowest free names the image's
register 55.5% of the time on SAU2 and 55.8% on SAU9; it names dpc's 84.1%.**
That gap is a measure of what the allocator does not model.  No simple
selection policy closes it, on SAU2 (SAU9 agrees within about 0.02):

| Policy | Image | dpc |
|---|---|---|
| lowest free | 0.555 | 0.841 |
| never written, then lowest | 0.452 | 0.565 |
| next after the last written, cyclic | 0.302 | 0.277 |
| oldest use, ties lowest | 0.268 | 0.176 |
| oldest write, ties lowest | 0.265 | 0.192 |

So the image is not a per-instruction "take a free register" with any of
these orders.  A choice made over whole ranges (B's colouring) fits this
better than one made at each write, since a later value can claim the lower
register first.  That is a reading, not a result.  The survey's ranges are
linear, so a variable live on another path can look dead, and this bounds
the effect rather than explaining it.

The lesson for later rules here: a ratio for a condition means little until
the same ratio is counted without the condition.

### Step 4: colouring order, and recency (2026-11-05)

**No colouring order explains the image's data registers.**
`tools/coloursurvey.py` builds webs from real reaching definitions and
liveness, colours them lowest-first in each order, and scores them against
the registers used.  dpc is the control: it allocates lowest-free in
first-definition order, and the tool has to show that.  Over the routines
both have on SAU2 (no jump tables):

| Order | Image, 11645 webs | dpc, 13638 webs |
|---|---|---|
| first definition | 0.479 | 0.843 |
| value crossing a call first | 0.480 | 0.843 |
| most definitions first | 0.478 | 0.781 |
| longest first | 0.462 | 0.790 |
| most uses first | 0.453 | 0.741 |
| random | 0.401 | 0.588 |
| simplify (Chaitin) | 0.381 | 0.531 |
| latest first | 0.378 | 0.526 |

The control holds, and it needed a fix to hold: the first version counted a
value dying where another is defined as overlapping, and scored dpc 0.54.
SAU9's image agrees (first definition 0.483).

Decision by decision, in first-definition order and given the registers
earlier webs really used, the lowest free register is the image's choice
6628 times of 11645 (dpc 12360 of 13638).  Of the image's 5017 misses, a later
overlapping value holds that register in 933, which an order could explain;
in the other 4084 it is free over the value's whole range, which **no order
can explain under lowest-first**.  Over all the misses, most pass over D0
(for D1 1728, D2 766, D3 454), and a higher choice can cost a save.

Ranges wider than liveness do not help.  First definition scores 0.480 with
each web widened to its first-to-last interval, 0.380 through any loop it
touches, 0.296 on to the next store, branch or call (as a stand-in for a
statement's end).  These widen webs only; a variable whose register is held
between two webs would need the original's variables, which the image does
not show.

**Recency predicts better than lowest free, but building it did not help.**
`tools/getregsurvey.py` now scores the free register written most recently,
with a call counting as a write of D1 and then D0:

| | Lowest free | Newest write | Newest write, with calls |
|---|---|---|---|
| Image SAU2 | 0.555 | 0.633 | 0.656 |
| Image SAU9 | 0.558 | 0.631 | 0.656 |
| dpc SAU2 | 0.841 | 0.772 | 0.813 |

Where lowest free and newest write with calls differ, the image's register
is the newest write 1020 times, the lowest 427, neither 365 (SAU9 1130, 488,
373; dpc 445, 637, 102).  This is the first policy to beat lowest free, and
the direction is the opposite of R4's "least recently written" for address
slot loads, which is a narrower case.  APP_$RECEIVE 0xE008B0..0xE008E6 shows
it: D1 written last, the next block's two temporaries in D1, D0 free.

Built into the allocator it is not an improvement, on SAU2 from 0.78368 with
238 identical:

| Variant | Mean | Identical | Up / down |
|---|---|---|---|
| data registers | 0.78264 | 237 | 107 / 170 |
| and calls, and a value bound for a free physical register takes it | 0.78283 | 238 | 107 / 167 |
| and D0 or D1 first when one is free | 0.78348 | 238 | 100 / 127 |
| address registers, the same | 0.78097 | 231 | 94 / 252 |
| both | 0.78009 | 231 | 150 / 313 |

Some losses are clearly wrong for this policy: DMA_$CHECK 0xE0A3A6 reloads D0
and then D1 in that order, where recency swaps them.  So recency is at best
part of the mechanism, and the survey cannot tell it from the stack-like
order nested expressions give anyway.  Marked Uncertain; nothing kept.

So the state of the allocator question: dpc's rule is too rigid by a
measured amount (84% against 55%), the image's choice is not a function of
any order or simple recency, and a real share of it stays unexplained (365
of 1812 differences take neither).  Variables held between webs are the
hypothesis left to test, and ../source's translated Pascal gives candidate
variables to test it on, with the caveat that those are reconstructions.

### Open questions

- The colouring order (12.4 R1a) and the spill cost under pressure:
  which value overflows, and why the image still loads 156 slots again
  there.
- The remaining saved registers: A registers from `lea` and constants,
  D registers from copies, which look like values held longer (12.4 R4).
- Why lowest free names only 55.5% of the image's data registers (dpc:
  84.1%).  Not a colouring order, nor ranges widened as tried; recency
  predicts better but does not pay when built ("Step 4: colouring order,
  and recency").  Whether variables hold registers between webs is untested.
- Whether A's cache and B's candidates are one structure.  Code
  generators of the period commonly kept a register descriptor (A) and
  added global allocation (B) on top; that is background, not evidence,
  and the image cannot tell.

## C. Rev 8.89: Apollo's own allocator

Bead domain-pascal-e5akw; `crates/dpc-m68k/src/ralloc.rs`.  Reported by
domain-c, which rebuilt DOMAIN C 6.9's back end from cc.m68k (its
`reg_life`, `reg_cost_68k`, `reg_save`, `reg_color_68k`); Apollo Pascal of
the same release compiled that back end and shares it.  Checked here only by
what it predicts of the two images.

### The model

1. **Ranges.**  A variable has one live range for each group of definitions
   that meet at a use, over two points per statement; jumps and labels are
   statements, and a `while` is `jump test; body; test: branch body`.
   Ranges are numbered by their definitions' statements.
   - Each parameter is defined by a statement of its own after the entry,
     from the last (opt_main `add_use_defs_for_statics_and_params`).
   - A variable passed by address is used by a statement before the call
     and, unless the parameter is `in`, defined by one after it
     (`add_use_defs_for_call_site`); these uses cost nothing.
   - A local or a function result of type `univ_ptr` is no candidate
     (reg_alloc `defined_var`: ranged types, sets up to 4 bytes and
     `ptr_type` only).  A function whose result is none, and whose last
     statement returns a local, has that local as its result.
   - A `for` loop has a count of its own, worked out once before it; its
     index is stepped only where the body reads it (cc.a88k
     0x53274..0x532BA `move.w D2,D1; subq.w #1,D1; bmi; moveq #1,D2; ..;
     addq.w #1,D2; dbf D1`).
   - The enclosing routine's frame is a range of the address class, used at
     each uplevel reference and each call that passes it on.
2. **Cost.**  Over the basic blocks of a range: (6 * uses + 4 * definitions
   - 4 * loads) * (loop depth + 1) squared; the priority is that times the
   routine's statements over the range's.  A range of cost 0, or only passed
   to calls by address, gets no register.  The loads at a range's last use
   and at the blocks it does not reach count for an assigned variable, and
   a parameter (`param_vat`) is never one, though the latter count from its
   first assignment on.
3. **Class.**  A pointer, and what is dereferenced anywhere, is of the
   address class; the rest of the data class.
   - reg_cost_68k asks for `ptr_type`, and `univ_ptr` is a kind of its own;
     but a rule that a `univ_ptr` parameter only stored is data is
     **refuted**: it loses 146 parameters.  Those the image has in D
     registers (PDS_$MAKE_POINTER_REC 0x6B9C2: `name_p` D2, `type_desc_p`
     D3, `src_loc_p` A2) are there for want of an address register: the
     record's pointer is in A1 and the `with` statement's copy of it in A0,
     and each store needs two more.  MAKE_SHORT_FIELD 0x6D1F0, with one
     register for the record, has both in A registers.
   - `with p^ do` copied to a temporary of its own, a range like any other,
     gives exactly those registers; Rev 8.89 always makes the copy
     (codegen-patterns 5.2, "`with`").
4. **Scratch registers.**  Each statement needs some for its operators, and
   an operand's are counted twice (`resolve_temp_reg_consumption_overlap`
   0x0EC024): `x^.f := y^.g` takes three of the five address registers.
   `*`, `div` and `mod` by a power of two need one, as a shift (0x210B5A
   `addq.l #1,D1; lsr.l #1,D1`).  A sign extension is an operator
   (`extend_top`), any other conversion is not (`value_top`).
5. **Colours.**  In order of priority, the first met of equals first (the
   range itself, then its conflicts in `run_interference`'s order: the
   lower numbers rising, then the higher falling), the lowest register free at each statement of the range.  Where no address register
   is left once the scratch ones are counted, the range is tried again as
   data: the pointers in D registers while A3 and A4 are unused.

One rule of DOMAIN C does not hold for Pascal as it stands: a parameter used
once outside loops gets no register there.  In cc.a88k it depends on the use
(parameters the model holds in a callee-saved register, one use each):

- a **value only pushed** as an argument stays in its slot, `move.l
  (12,A6),-(SP)`: 279 sites, 13 held;
- a parameter passed **by address** and passed on is held: 161, 6 not
  (ass_$os_error, from 0x67A12);
- any other use holds it (0x4CEE2 `move.b (16,A6),D2`).

Not settled: 14 by-address parameters with one use, a pass-on, stay in their
slots while 84 are held, some in one routine (OPEN_INCLUDE_LIST: (14,A6) and
(22,A6) held, (18,A6) not; EXS_$EXCEPTION_RAISE_STRATEGY 0x69FCC: both `var
univ_ptr`).  Neither type nor mode separates them.

The model applies the first to any number of uses that are all pushes, and
to locals as well (codegen-patterns 12.5).

### What it predicts (2026-12-19, `cc.a88k`)

Parameters that the image loads into a callee-saved register at entry, 4,247
in domain-c's units:

| | class right | register right |
|---|---|---|
| `dpc` before | 3,227 (76%) | 1,913 (45%) |
| `dpc` with step 1 | 3,725 (88%) | 2,253 (53%) |
| `dpc` with its registers too | 3,733 (88%) | 2,815 (66%) |
| `dpc` with the locals' registers | 3,749 (88%) | 2,915 (69%) |

The first rule above costs the model 15 of these and takes the parameters it
holds without reason from 819 to 432.

Most of the "image D, model A" are ranges of common subexpressions, which
the original also allocates and the model does not have.

### Steps

1. Which parameters are held, and in which class: implemented.
2. Common subexpressions and constants in the model (`opt_cse`,
   `add_con_range`): open.
3. The registers of the parameters: implemented, as a preference of the
   colouring (`regs::prefer`): a parameter held at entry is coloured before
   the rest and gets the model's register when it is free.
4. Locals: those `dpc` holds get the model's register in the same way, when
   the model has one range for the variable; so does the enclosing
   routine's frame.  Which locals are held is still `dpc`'s rule: open.

Coloured first, the preferred values can leave another without a register.
Then none is preferred (`regs::allocate_blame`): AT_CALL_CONV of DOMAIN C's
call_conv.pas otherwise spilled 66 address values more.

### The order of the ranges

Which of two parameters of a class gets the first register depends on the
ranges' numbers, so on reg_alloc.pas's bookkeeping, ported as it is:

- the ranges are numbered by their definitions, the parameters from the last;
- two ranges conflict only within a class (`run_interference`);
- an emptied slot is refilled with the last range (`compress_graph`);
- a function's result changes places with the first range.

So with two parameters of a class the last gets the first register in a
procedure (119 routines, 17 not), the first one in a function (111, 52 not;
before the rest of the model is applied).  cc.a88k 0x6B022 (procedure:
`movea.l (16,A6),A2; movea.l (8,A6),A3`), 0x23BBAE (function: `movea.l
(12,A6),A3; movea.l (8,A6),A2`).  Golden `control/entry_order_rev889`.

The order of equals was first taken to be the reverse of DOMAIN C's.  With
the parameters' own statements, the labels and the calls' `use_def`
statements in place the original's order is the right one: 3,071 parameters
of 4,137 in the image's register against 2,955, the same saved registers in
1,295 routines of 2,712 against 1,253 (2026-12-20, both on the same
sources).

A body of one simple statement loads the parameters the model holds at entry
like any other (the kernel's compilers read them from their slots,
codegen-patterns 12.2).  Verified by survey of the routines in cc.a88k whose
code it changes (`tmp/lead/one.py`, not kept): 69 slots now as in the image,
3 not (ADJUST_PTR 0x2AEFCC reads `p` once from its slot in an addition).
COMPARE_BYTES 0x9A280, STRINGS_$MEMCPY 0x9A384; reported by domain-c.  Golden
`control/one_statement_rev889`.

A range's last use costs a load only inside a block: at a block's end, also
one that only falls into a label, the loads of the successors it does not
reach count alone (`ends_basic_block`, which `opt_main` sets on every
block's last statement).  Verified: all nine registers of cc.a88k
CONSIDER_ALL_USES 0x287150 come out only so (golden
`control/block_end_rev889`); 3,095 parameters in the image's register
against 3,078 (2026-12-20).

A by-address parameter whose address `addr` takes, or the address of a part
of it, stays in its slot (`opt_livevar.pas`: `varcheck` gives the operand of
`addr` flag 3; `compute_costs` gives a range with flag 3 no register).
Verified: cc.a88k MEM_$OPEN_POOL 0x6B134 reads `pname` from (12,A6) three
times, and the routine's other registers come out right only so; c_syntax's
DECLARATION reads (16,A6) 24 times, ABSTRACT_DECL (18,A6) 9 times (both
Reported by domain-c).  Passing a part by address does not count.  Golden
`control/addr_byref_rev889`, exec test `addr_byref_rev889`.

**The kernel's compilers** (SAU2, 3,054 parameters): the same classes in
78% unfitted (A/A 1,436, D/D 938, A/D 224, D/A 108), below the fitted rules
of codegen-patterns 12.2.  So they seem to have an earlier form of it; their
rules are unchanged.

### Not settled

A by-address parameter whose only reference stores it after a branch: held
at 31 sites, loaded at the store into a scratch register at 30 (NEXT_BUNDLE
`last := i`, after its loop).  Neither the branch's kind nor a loop before
it separates them; before any branch it is held (19 of 20).

A parameter that is only an operand of a runtime call (`M$MIS$LLW`): loaded
into D1 at both sites found (cc.a88k 0x2AEFDA, 0xA8A1E); `dpc` holds it in a
callee-saved register.

## Plan

1. **This note** (done).
2. **Test P1-P5 against the image** (done 2026-11-04: "Step 2
   results" above; `tools/cachesurvey.py`).  P1 consistent, P2 replaced
   by F2, P3 confirmed (F1), P4 refuted (F3), P5 open (F5).
3. **Build A as one pass** in the selector: a register descriptor
   updated per instruction, with the revised model's lifetimes and kill
   rules.  F1 is the largest gap (store-created entries serve every kind
   of read), so it comes first.  F1 and F2 are done ("Step 3, F1" and
   "Step 3, F2" above).  `Selector::forwarded` (pushes) could not be
   retired, and the compare right after a store is still formed at
   selection.  Still open: retiring what the pass now covers, and the
   frame-cached locals (bead domain-pascal-g67r).  Then retire the
   special cases of A's table one at a time.  Each retirement must keep
   the 149 conformance routines byte-identical, the goldens unchanged
   (or changed with a reason) and `tools/regalloc_check.py` no worse.
   Measure the whole tree with `routine_compare.py` before and after.
4. **Fit B's spill cost** against ../source's per-local tables
   (`tests/regalloc/sau{2,9}_high.tsv`), replacing the exceptions of
   B's table with the cost.

Beads: epic domain-pascal-suii; domain-pascal-w4dm and domain-pascal-g67r (the open items that
started this) wait on steps 2-3.
