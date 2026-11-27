# Cross-jumping 4t5e (ceb7961): why each routine went down

Bead domain-pascal-4t5e. These notes go with ../source's kernel gate of ceb7961
(../source/tmp/bootcheck_xm). The gate's drop list is drops.txt there.

- **Old dpc:** 05e2a32. I checked it against 360f2e5, the dpc behind the gate's
  kp_old survey: on the SAU2 kernel the two give byte-identical asm. So every
  drop comes from ceb7961.
- **New dpc:** ceb7961.
- **Inputs:** the gate's own survey asm, kp_{old,new}/[sauN/]obj. On SAU2 those
  .s files match fresh builds of tmp/sau8src with old and new dpc, module for
  module.
- **Addresses:** SAU2 image addresses unless a row says otherwise.
- **SAUs:** for every routine listed on several of sau2-5, the old->new asm diff
  is identical on each of those SAUs.

## Why the gate counted more ups and downs than the commit message

The two counts measure different things; there are no hidden drops. The worker
counted only routines whose own asm text changed. The gate counts every survey
row whose numbers changed. pascal_progress gives each map routine a range from its
label to the next map routine's label, so a range also takes in the module-local
routines after it and every 0x2048 filler. Splitting the gate's rows gives back
the worker's numbers exactly:

| SAU | own text changed (up/down) | only a module-local routine in the range changed | text unchanged, only fillers moved | gate total |
|---|---|---|---|---|
| sau2 | 62 / 13 | 19 / 5 | 7 / 9 | 88 / 27 |
| sau3 | 62 / 13 | 20 / 6 | 8 / 10 | 90 / 29 |
| sau4 | 66 / 11 | 20 / 5 | 7 / 9 | 93 / 25 |
| sau5 | 64 / 15 | 20 / 5 | 7 / 9 | 91 / 29 |
| sau6 | 4 / 4 | 2 / 0 | 0 / 0 | 6 / 4 |
| sau7 | 4 / 2 | 1 / 0 | 0 / 1 | 5 / 3 |
| sau8 | 3 / 2 | 1 / 0 | 0 / 0 | 4 / 2 |
| sau9 | 3 / 2 | 1 / 0 | 0 / 0 | 4 / 2 |

## The two routines that used to match: DISK_$UNASSIGN_ALL and MSG_$SAR

Neither routine's own code changed. Each moved by 2 bytes inside its module's
section. That flipped what a `.balignw 4,0x2048` in it emits, because dpc aligns
relative to its own section offset, and that offset already differs from the
image's. Both old matches were accidents of placement.

- **DISK_$UNASSIGN_ALL** (sau2-5, 1.0 same-pcrel -> 0.9655 same-placement, 46 -> 48 bytes).
  - The routine before it, DISK_$UNASSIGN, went from 120 to 118 bytes (the map's
    size is 116). Its similarity rose from 0.5556 to 0.6056. Its join now matches
    the image: `tst.b NETWORK_$REALLY_DISKLESS; bmi.s` to the later arm's
    `move.l #0x8000d,(A3)`, as at 0xE6BDC0 `bmi.s 0xE6BE00`.
  - Image offset of DISK_$UNASSIGN_ALL in DISK_ (0xE6B6DC): 0x740. dpc's offset was
    0x7C8, 0x88 bytes too far, and 0x88 is a multiple of 4, so the loop head needed
    no filler. dpc's offset is now 0x7C6, which is 2 mod 4, so the loop head
    0xE6BE28 gets one 0x2048.
  - The match comes back when the code before the routine shrinks by 2 more bytes.
    The obvious candidate is DISK_$UNASSIGN itself: the image keeps the unit in D2
    and compares with `cmp.w PROC1_$CURRENT,D1`. That is not a cross-jumping matter.
- **MSG_$SAR** (sau2-5, 0.9867 -> 0.9737 same-placement both, 132 -> 134 bytes).
  - MSG_$WAITI went from 288 to 286 bytes (map size 282). Its similarity rose from
    0.6303 to 0.6667. Its join now matches the image: `bne.s` to the case arm's
    `clr.l (A2)`, as at 0xE59C44 `bne.s 0xE59C96`.
  - In the image, MSG_$SAR's loop head 0xE59D66 is 2 mod 4 and has no filler. So
    the image does not align this loop, but dpc does.
  - dpc's offset went from 0xC44 to 0xC42; the image's is 0xC36 in MSG_UNWIRED
    (0xE5911C). The new offset has the image's parity exactly, so dpc's spurious
    loop filler now shows.
  - The old 0.9867 already contained a filler the image lacks (before `.Lc2`). Old
    and new are both "own code = image, fillers wrong".

## Classes

- (A) Toward the image at the changed join; the score fell because of other differences.
- (B) A counter-site to the new rule.
- (C) Placement only.
- (N) Lateral. The image keeps the two tails apart because its two copies differ
  (other registers or addressing), so it says nothing about which arm keeps the
  copy. Old matched the image's shape at one arm and new at the other. This class
  is my addition: none of A-D fits.
- (D) Unexplained. None found.

"sau2-5" means the same old->new diff and the same numbers on each SAU listed,
unless the row says otherwise.

| Routine | SAUs: sim before -> after | Class | Join or instruction (dpc old / new / image) | Reason |
|---|---|---|---|---|
| DISK_$UNASSIGN_ALL | sau2-5: 1.0 -> 0.9655 | C | +1 0x2048 at the loop head; image 0xE6BE28 has none | DISK_$UNASSIGN shrank 120->118 (up, toward the image); offset parity flipped; old match was an accident (above). |
| MSG_$SAR | sau2-5: 0.9867 -> 0.9737 | C | +1 0x2048 at the loop head; image 0xE59D66 has none and is unaligned | MSG_$WAITI shrank 288->286 (up, toward the image); dpc aligns a loop the image does not (above). |
| ACL_$MIN_RIGHTS | sau2-5: 0.7572 -> 0.7529 | C | +1 0x2048 at the dbf loop head (the image has none) | Module-local ACL_$GET_OBJ_ACL_ATTRS / ACL_$EVAL_ACL_ENTRIES / ACL_$EVAL_RIGHTS changed size (-2, -2, +2); offset 0x1D9A->0x1D98. |
| ASKNODE_$SERVER | sau2-5: 0.5916 -> 0.5897 | C | Loses the 0x2048 at its first copy loop; the image has it there (0xE65DDA) | ASKNODE_$INTERNET_INFO -4 and ROUTE_$VALIDATE_PORT +2; offset 0x12DC->0x12DA. |
| AST_$PURIFY | sau2,3,5: 0.515 -> 0.5144; sau4: 0.524 -> 0.5233 | C | +1 0x2048 (none in the image) | Earlier AST routines changed size (AST_$UPDATE up, AST_$UPDATE_ASTE, AST_$ALLOCATE_AOTE, AST_$SET_ATTR_DISPATCH); offset +2. |
| MAC_$OPEN | sau2-5: 0.5977 -> 0.5954 | C | +1 0x2048 at a loop head (none in the image) | MAC_OS_$SEND 616->618, up 0.6271->0.6694 (map size 622); offset +2. |
| REM_NAME_$FIND_UID | sau2-5: 0.8039 -> 0.7921 | C | Loses its trailing 0x2048; the image has it (0xE4AF26) | LOCATE_SERVER 136->138 (up 0.886->0.95, the named gain), REM_NAME_$SEND_REQUEST -2, REM_NAME_$DIR_READU 262->256 (up); offset 0xAA0->0xA9A. |
| REM_NAME_$REGISTER_SERVER | sau2-5: 0.7883 -> 0.7794 | C | Loses the 0x2048 at the copy loop in its range; the image has it (0xE4A4EE) | LOCATE_SERVER +2 (the named gain); offset 0xA0->0xA2. |
| XPD_$WRITE | sau2-5: 0.7569 -> 0.7527 | C | +1 0x2048 in XPD_$FIND_DEBUGGER_INDEX's loop (module-local, in range; the image has none) | XPD_$CAPTURE_FAULT 1006->1026 (slightly up), XPD_$COPY_MEMORY -2. |
| GUARDIAN_PROCESS | sau3: 0.6683 -> 0.6667 | C | +1 0x2048 | IIC_$INT 610->600, up 0.6598->0.6618 (map size 552); IIC_DO_ACQUIRE -8. |
| DMA_$FREE_ASID | sau7: 0.6182 -> 0.6071 | C | +1 0x2048 at the loop head (the image has none) | DMA_$STOP 394->404, up 0.5799->0.5837: the absolute-access rule unshared `move.w MMU,(0x14,A5)`. |
| ASKNODE_$READ_FAILURE_REC | sau2-5: 0.7358 -> 0.7103 | A | Module-local ROUTE_$VALIDATE_PORT (0xE65904, in range). Old: `bpl.s; moveq #2,D0; bra.s` in the first arm, `beq.s` back. New: first arm `bpl.s; bra.s`, copy in the second. Image: 0xE65958 `bmi.s 0xE65970; bra.s 0xE6596C`, both copies in the second arm. | Copy now in the later arm, as in the image. But the image orders the copies `moveq #1; bra; moveq #2` with `beq.s` (0xE6596A); dpc's order is `moveq #2; bra; moveq #1` with `bne.s`, so the tokens align worse. |
| AST_$ALLOCATE_ASTE | sau2-5: 0.7337 -> 0.7323 | A | Module-local LOOKUP_AOTE_BY_UID (0xE0209E). Old: the `move.w D2,D0; lsl.w #2; movea.l (0,A5,D0.w),A0; bra` copy before the loop. New: before the loop `bra.s` to the copy after `bsr AST_$WAIT_FOR_AST_INTRANS`. Image: 0xE020C4 `bra.s 0xE020E0`, the copy after the bsr. | Exactly the image's arm. But the image hoists `move.w D2,D3; lsl.w #2,D3` above the loop, and the old pre-loop copy happened to match those tokens. |
| DIR_$READ_LINKU | sau2-5: 0.4979 -> 0.4976 | A | Two `case`s with identical arms. Old kept the copies in the first case, new in the second. Image: 0xE4DDEE `bra.w 0xE4DF22` from the first case into the second case's copy; 0xE4DDD4 `bra.s 0xE4DE04` arm 1 into arm 3. | Copies now in the later arms, as in the image. But the image's second case uses other registers (0xE4DEFC..), so emptying the first case drops tokens that matched. |
| NETWORK_$SET_SERVICE | sau2-5: 0.6694 -> 0.6686 | A | `move.w D0,(0x342,A5); bra`: old copy in the first arm, new in the second. Image: 0xE0F4FE, in the second arm (0xE0F4C8 `bpl.s 0xE0F4FE`). | Toward the image. The image also shares the whole test (`bra.s 0xE0F4DC`), which dpc's code (another register) cannot. |
| NET_IO_$CREATE_PORT | sau2-5: 0.6329 -> 0.627; sau6-9: 0.6242 -> 0.6221 | A | The rule's own site: both `move.w PROC1_$AS_ID,(0,A5,..)` copies are now kept, as at 0xE5A5B0/0xE5A688 (SAU6 0x78063880/0x78063954). | dpc computes the index as words (`move.w D7,D0; add.w; (0,A5,D0.w)`; SAU6+ `(0,A5,D7.w*2)`), the image as longs (`move.l D5,D0; add.l D0,D0; (0,A5,D0.l)`), so the restored copy adds only unmatched tokens. |
| PARITY_$CHK | sau2,3,5: 0.5248 -> 0.5197 | A | Absolute `add.l PARITY_$INFO+8 ... clr.w MMU+6` tail no longer shared. Image (0xE0B000.., 0xE0B078..): two separate arms, not merged. | Toward the image (no merge). dpc addresses PARITY_$INFO absolutely; the image uses `(8,A2)`. The restored copy's tokens are unmatched. |
| PROC2_$WAIT | sau2-5: 0.5065 -> 0.5054 | A | `move.w (-0x7c,FP),D2; bra.w`: old merged it, new keeps both. Image 0xE3FF3A/0xE3FFCE: two different tails (`move.w D5,..` / `move.w D2,..`), not merged. | Toward the image, but for an accidental reason (see the side finding below). The restored copy's tokens do not match the image's. |
| IIC_$SENDP | sau3: 0.5735 -> 0.5623 | A | Old: the two `bhi.s` go back to the first arm's `move.l #0x2c0009`. New: they go to the last arm's copy. Image: 0xE85D26/0xE85D40 `bhi.s 0xE85D60`, the last copy. | The branches now match the image. But the image also keeps the first copy (0xE85CF4, via A0 instead of A1, so it cannot merge), and its tokens are gone from dpc. |
| VME_$INT | sau5: 0.5411 -> 0.5362 | A | Case arm 1. Old kept the call-dispatch copy in it; new: `bra.s` to the copy after the CRASH_SYSTEM chain. Image: 0xE0AB40 `bra.s 0xE0AB72` into the later code. | Toward the image. But the image's arm 1 keeps `move.l D1,D3` (other code), so emptying it drops tokens. |
| RING_$IOCTL | sau2-5: 0.5423 -> 0.5332 | A/N | Module-local RING_$OPEN_INTERNAL. Site 2: loop exit `bcc` old to the first `move.l #0x310008` copy, new to the later one; image 0xE76C6C `bcc.w 0xE76D48`, the later. Site 1 (`#0x310002`): the image keeps two copies (A0/A1, 0xE76BA0/0xE76BC6), so N. | Site 2 toward the image. But the image keeps the first copy (A3/A1 differ), and its tokens are gone. |
| ASKNODE_$WHO_NOTOPO | sau2-5: 0.5864 -> 0.5851 | N | `move.l (-0x2b4,FP),(A4); bra`: old kept the first arm's copy, new the second's. Image 0xE661AE/0xE662BE: not merged (`move.l D7,(A1)` / `move.l D0,(A1)`). | Lateral: old matched the image's first arm's shape, new matches the second's. |
| MMAP_$GET_IMPURE | sau2,3,5: 0.4495 -> 0.4386; sau4: 0.4552 -> 0.4483 | N | `move.l (0x30,A1),D2; bra`: old kept the first arm's copy, new the second's. Image 0xE0D61C/0xE0D62C: different code (store to (-20,FP) vs D2), not merged. | Lateral. Old's shape (first arm complete) is closer to the image. |
| ASKNODE_$INTERNET_INFO | sau2-5: 0.5097 -> 0.5072 | B | PROC2_$SIGNAL_PGROUP_OS arm. Old kept it in the outer `case` arm; new in the inner `case` table's arm. Image: kept in the outer arm (0xE64A24); the inner table entries 0xE64FAA/0xE64FAC (0xFA7E) point back to it. | Against "of two arms that are nothing but the tail, the last keeps the copy" (two `case` arms). The pc-relative constant pool order changed with it. |
| AST_$TRUNCATE | sau2,3,5: 0.5517 -> 0.5491; sau4: 0.5683 -> 0.5657 | B (+N) | Site 1, `bclr #7,(0xbf,An); bra.w`. Old: copy in the first arm. New: in the second. Image: first arm 0xE05E3C keeps it; the second arm is `beq.s 0xE06074; bra.w 0xE05E3C` (0xE06062/0xE06064). Site 2 (loop restart after AST_$WAIT_FOR_AST_INTRANS): image 0xE064D6/0xE0651E differ (A2/A1), N. | Against "an arm that can go without a branch more goes into a copy that stays": in the image the droppable first arm keeps its copy, and the non-droppable later arm pays `beq.s + bra.w`. |
| EC2_$WAIT | sau2-5: 0.4935 -> 0.4882 | B | Site 1, `move.l #0x180004,(..)`. Old: copy in the first arm. New: in the last. Image: 0xE42424 in the first arm; `bcs.s 0xE42424` (0xE42454) and `beq.s 0xE42424` (0xE42462) branch back to it. Site 2: likewise, image 0xE426F8 kept; `beq.s`/`bhi.s 0xE426F8` at 0xE42708/0xE4270E. | Against "of copies that could go, the last is taken". At both sites old matched the image's structure exactly. |
| FILE_$PRIV_CREATE | sau2-5: 0.4631 -> 0.4486 | B | `movea.l #UID_$NIL,A0; bra.s`. Old: first arm. New: last. Image: 0xE5D714 `beq.s 0xE5D6F4` back to the first. | The counter-site already named in ceb7961. |
| FIM_$BUILD_DF | sau2: 0.4884 -> 0.4848; sau3: 0.4881 -> 0.4802; sau5: 0.4883 -> 0.4805 | B | `move.l (0x10,A4),(-0x16,FP); bra.s`. Old: first arm. New: last. Image: 0xE0A4D0 in the first arm; 0xE0A504 `bne.s 0xE0A4D0` back. | Against "of copies that could go, the last is taken". |
| OS_DISK_PROC | sau2-5: 0.3929 -> 0.375 | B | Module-local VTOC_$HASH_UID (in range). Copy `clr.l D0; move.w D1,D0; add.l ..; move.l D0,(A2); bra`: old in the first loop, new in the second. Image: the first loop keeps it (0xE3846C); 0xE384A0 `bcs.s 0xE3846C` from the second loop. | Against "of copies that could go, the last is taken". |
| RIP_$SERVER | sau2-5: 0.6368 -> 0.6348; sau6-9: 0.6502 -> 0.6395 | B (+A) | Site 1, `addq.w #1,RIP_$STATS+8`: new keeps two copies; the image shares it (0xE68AE0 `bne.s 0xE68B16`; SAU6 0x78071776 `bne.s 0x780717AC`). Site 2, `addq.w #1,RIP_$STATS+10`: new keeps both, as the image does (0xE68DFC/0xE68E14), toward the image. | Site 1 is the absolute-access counter-site already named in ceb7961; it outweighs site 2. |
| XNS_IDP_$OS_DEMUX | sau2-5: 0.6065 -> 0.6027 | B (old also wrong) | `addq.l #1,(8,A5); move.l #0x3b0010,(A3); bra`. Old: first arm. New: the `tst.l (0xa0,A0)` arm. Image: the last arm (after `addq.l #1,ROUTE_$STD_MISROUTE`, 0xE1867E); 0xE184E6 `bra.w 0xE18684` and 0xE185A6/0xE185AC `beq.w 0xE1867E` go to it. The image's `tst.l (0xa0,..)` arm keeps its own copy (A3) at 0xE185F8. | The arm chosen differs from the image under both rules. The new rule cannot pick the MISROUTE arm because the absolute `addq.l` makes that arm not "whole", so the order picks the earlier whole arm. |
| SMD_$INIT | sau5: 0.5877 -> 0.5829; sau6: 0.6074 -> 0.5954 | B | `move.l (A0)+,(SMD_$WIRED_DATA+0x11c).l` etc. are now unshared, being absolute. The image shares them into the last arm: SAU5 0xE36FC6 `bra.w 0xE3704A`, 0xE3700C `bra.s 0xE37050`; SAU6 0x7803E6CE `bra.w 0x7803E752`, 0x7803E714 `bra.s 0x7803E758`. | Against the absolute-access rule. The image's instruction is not absolute: it is `move.l (A2)+,(284,A0)` off a base register, while dpc addresses SMD_$WIRED_DATA absolutely. |
| MT_$SIO | sau6: 0.5286 -> 0.5245 | B | `addq.w #1,(MT_$SCB+0x36).l; bra` is now unshared. Image: 0x7807D80E `beq.s 0x7807D838` into the later copy `addq.w #1,(54,A4)`. | Same as SMD_$INIT: the image reaches MT_$SCB through A4, dpc absolutely. |

## What the B rows say about the rule

- **"Of copies that could go, the last is taken"** (SIO_$K_SET_PARAM). New
  counter-sites, each with the first copy kept in the image:
  - ASKNODE_$INTERNET_INFO 0xE64A24
  - EC2_$WAIT 0xE42424 and 0xE426F8
  - FIM_$BUILD_DF 0xE0A4D0
  - VTOC_$HASH_UID 0xE3846C
  - FILE_$PRIV_CREATE 0xE5D6F4, already known.

  That is 6 against. In favour: the 4 sites in the commit plus NETWORK_$SET_SERVICE
  0xE0F4FE. A rule that tells them apart is still to be found. Nesting alone does
  not do it: VTOC_$GET_NAME_DIRS (nested) keeps the inner copy, EC2_$WAIT (nested)
  keeps the outer.
- **"A droppable arm goes into a copy that stays"** (FILE_$LOCAL_LOCK_VERIFY).
  Against it: AST_$TRUNCATE 0xE05E3C. Also NETWORK_$SET_SERVICE's error arm
  0xE0F4E4: the image keeps the later, droppable arm's copy. That site behaved
  the same way under the old rule, so it is not a drop.
- **The absolute-access rule.** Against it: RIP_$SERVER 0xE68AE0 (known), SMD_$INIT
  (SAU5/6) and MT_$SIO (SAU6). In the last two, dpc's instruction is absolute but
  the image's goes through a base register. The rule tests dpc's addressing, and
  dpc does not keep the base address of a unit's static block in a register as the
  image does. That base-register handling is the real difference, and crossjump.rs
  cannot see it.

## Side finding (no drop, not changed)

`whole()` in crates/dpc-m68k/src/crossjump.rs counts any non-`straight`
instruction before a tail as "entered after a branch". That includes `dbf`,
`DbfFwd` and `Align4`. So an arm whose tail follows a counted loop, and falls into
the tail, counts as "nothing but the tail". `droppable()` is then false for it,
`keeps()` is false in both directions, and the tail is never merged (PROC2_$WAIT).
There the image does not merge either, so the result is right for the wrong
reason. Elsewhere it may suppress a merge the image makes.

## The narrowed variant, compared with ceb7961

**The variant.** Rule 1 (an absolute access ends a tail, on all CPUs) is kept.
On the MC68010 kernel, the pre-ceb7961 arm choice comes back: the first arm keeps
the copy. MC68020 code and programs keep the last arm's copy, as before.

- The patch is `docs/notes/crossjump-4t5e-narrowed.patch`, against ceb7961. It
  carries 05e2a32's crossjump.rs with `absolute_access` added, the goldens and
  exec snapshots ceb7961 re-blessed for the arm choice back at their 05e2a32
  text (m68020/case_table, a rule-1 golden, stays as ceb7961 has it), and the
  test `inner_arm_keeps_the_shared_copy` removed.
- **Gates on the variant, all pass.**
  - `cargo test -q`: OK.
  - `make test`: OK (snapshot 394 checked, 0 failed).
  - `make conform`: 149 OK.
  - srcsurvey baseline 7b4060af6eb0: 0 differences, 0 regressions.

**How it was measured.** pascal_progress surveys of the tmp/sau8src tree, with
the hand-assembly build skipped, which does not affect routine similarity. A
control survey with ceb7961's dpc reproduces ../source's kp_new survey row for
row on all eight SAUs. The one exception is SAU7 WIN7_$DINIT, which differs
between the two source trees (win.pas), not between the compilers.

Survey rows that changed, against 360f2e5's survey (kp_old):

| SAU | ceb7961: up / down, mean sim | narrowed: up / down, mean sim | old mean |
|---|---|---|---|
| sau2 | 88 / 27, 0.75399 | 3 / 3, 0.75248 | 0.75241 |
| sau3 | 90 / 29, 0.74879 | 4 / 3, 0.74734 | 0.74726 |
| sau4 | 93 / 25, 0.74330 | 4 / 2, 0.74181 | 0.74173 |
| sau5 | 91 / 29, 0.74695 | 5 / 4, 0.74549 | 0.74542 |
| sau6 | 6 / 4, 0.74250 | 6 / 4, 0.74250 | 0.74243 |
| sau7 | 5 / 3, 0.73360 | 5 / 4*, 0.73360 | 0.73354 |
| sau8 | 4 / 2, 0.73877 | 4 / 2, 0.73877 | 0.73870 |
| sau9 | 4 / 2, 0.74198 | 4 / 2, 0.74198 | 0.74191 |

(*) The extra SAU7 down is WIN7_$DINIT, the source-tree difference.

Exact matches on SAU2-5: ceb7961 has one more `same` routine than old per SAU
(SAU2: TONE_$ENABLE); the narrowed variant has old's count.

**The drops under the narrowed variant** (sau2-5 unless noted):
- NET_IO_$CREATE_PORT, A (also sau6-9)
- PARITY_$CHK, A (sau2, 3, 5)
- RIP_$SERVER, B: rule 1 at 0xE68AE0 (also sau6-9)
- SMD_$INIT (sau5, sau6), B: rule 1
- MT_$SIO (sau6), B: rule 1
- DMA_$FREE_ASID (sau7), C

Every B row that came from the arm choice disappears: ASKNODE_$INTERNET_INFO,
AST_$TRUNCATE, EC2_$WAIT, FILE_$PRIV_CREATE, FIM_$BUILD_DF, OS_DISK_PROC and
XNS_IDP_$OS_DEMUX. So do all the A, N and C rows that came from it, including
DISK_$UNASSIGN_ALL (back to 1.0 same-pcrel) and MSG_$SAR (back to 0.9867). No new
B row appears.

**Named fixes.**

| Fix | ceb7961 | narrowed |
|---|---|---|
| TERM_$GET_REAL_LINE: both copies, 88 bytes, sim 0.653 -> 0.7255 | kept | kept |
| SAU6 PEB_$INIT: 328 bytes, sim 0.973 -> 0.9894 | kept | kept |
| RIP_$SEND_UPDATES (srcsurvey) | kept | kept, 0 regressions |
| LOCATE_SERVER: sim 0.886 -> 0.950 | kept | **lost** (0.8861, 136 bytes) |

**What is lost, and why.** The gains ceb7961's arm choice brought are lost too.
Narrowed vs ceb7961 on SAU2: 24 routines higher, 86 lower; SAU3-5 are similar.
Examples on SAU2:
- FILE_$GET_ATTRIBUTES 0.8496 -> 0.7281
- MAC_$CLOSE 0.9783 -> 0.8478
- VTOC_$GET_NAME_DIRS 0.869 -> 0.7857
- DMA_$CHECK 0.8614 -> 0.802
- AST_$MSTE_ACTIVATE_AND_WIRE 0.7333 -> 0.6444
- FILE_$OLD_AP 1.0 same-pcrel -> 0.9855
- TONE_$ENABLE same -> same-placement
- LOCATE_SERVER 0.95 -> 0.886

Almost all of ceb7961's rise in mean similarity comes from the arm choice:
+0.0016 per MC68010 SAU, against +0.00007 for rule 1 alone.

The "6 against vs 5 in favour" count above covers only the sites I looked at in
the drop list. Measured over the whole survey, the arm choice is better than
the first-arm rule in 86 routines and worse in 24 (SAU2).

**Verdict against the lead's bar.** The narrowed variant has far fewer drops (2-4
per SAU against 25-29), but it does not keep the LOCATE_SERVER fix, and it gives
up most of ceb7961's improvement. So it was not committed. The patch is kept for
the orchestrator's choice.
