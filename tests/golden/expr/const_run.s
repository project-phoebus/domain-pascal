.text
.globl CR_$ALL_ONES
CR_$ALL_ONES:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.b %d0
move.w #-1,%d1
cmp.w (8,%a0),%d1
bne.s 1f
cmp.w (4,%a0),%d1
bne.s 1f
cmp.w (6,%a0),%d1
bne.s 1f
st %d0
1:
unlk %fp
rts
.globl CR_$RANGE
CR_$RANGE:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w #0xff,%d0
cmp.w (4,%a0),%d0
bcs.s 2f
cmp.w (6,%a0),%d0
bcc.s 1f
2:
movea.l (0xc,%fp),%a1
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CR_$DOTS
CR_$DOTS:
link.w %fp,#0
movea.l (8,%fp),%a0
moveq #0x2e,%d0
cmp.b (%a0),%d0
bne.s 1f
cmp.b (1,%a0),%d0
bne.s 1f
movea.l (0xc,%fp),%a1
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CR_$APART
CR_$APART:
link.w %fp,#0
movea.l (8,%fp),%a0
cmpi.b #0x2f,(%a0)
bne.s 1f
cmpi.b #0x2e,(2,%a0)
bne.s 1f
cmpi.b #0x2f,(1,%a0)
bne.s 1f
movea.l (0xc,%fp),%a1
move.w #2,(%a1)
1:
unlk %fp
rts
.globl CR_$SKIPPED
CR_$SKIPPED:
link.w %fp,#0
movea.l (8,%fp),%a0
tst.l (%a0)
beq.s 2f
cmpi.w #0x12c,(4,%a0)
bne.s 1f
2:
cmpi.w #0x12c,(6,%a0)
bne.s 1f
movea.l (0xc,%fp),%a1
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CR_$ORDER
CR_$ORDER:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
moveq #0x6d,%d0
movea.l (0xc,%fp),%a0
cmp.w (2,%a2),%d0
bne.s 1f
movea.l (4,%a0),%a0
move.w (2,%a0),%d1
cmp.w %d0,%d1
beq.s 2f
cmpi.w #0x91,%d1
beq.s 2f
cmpi.w #0x93,%d1
bne.s 1f
2:
pea (%a2)
jsr (USE).l
1:
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl CR_$TWO_N
CR_$TWO_N:
link.w %fp,#0
moveq #2,%d0
cmp.w (N1).l,%d0
bge.s 1f
cmp.w (N2).l,%d0
bge.s 1f
movea.l (8,%fp),%a0
move.w #1,(%a0)
1:
unlk %fp
rts
.globl CR_$EDGES
CR_$EDGES:
link.w %fp,#0
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a2
moveq #1,%d0
movea.l (0xc,%fp),%a3
cmp.w (2,%a2),%d0
bne.s 1f
cmp.w (2,%a3),%d0
bne.s 3f
pea (%a2)
bra.s 5f
1:
cmp.w (2,%a3),%d0
beq.s 4f
pea (%a3)
5:
jsr (USE).l
4:
3:
movem.l (-8,%fp),%a2-%a3
unlk %fp
rts
.balignw 4,0x2048
