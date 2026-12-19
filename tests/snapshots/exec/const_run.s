.text
.globl EQ
EQ:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.w (%a1)
moveq #7,%d0
cmp.w (%a0),%d0
bne.s 1f
cmp.w (2,%a0),%d0
bne.s 1f
cmp.w (4,%a0),%d0
bne.s 1f
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CRX_$EQ
CRX_$EQ:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
move.w %d0,(-6,%fp)
move.w %d1,(-4,%fp)
move.w %d2,(-2,%fp)
pea (-8,%fp)
pea (-6,%fp)
bsr.s EQ
addq.w #8,%sp
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (EXEC_$MARK).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl REL
REL:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.w (%a1)
move.w #0x12c,%d0
cmp.w (%a0),%d0
ble.s 1f
cmp.w (2,%a0),%d0
bge.s 1f
addq.w #1,(%a1)
1:
move.w #0x12c,%d0
cmp.w (%a0),%d0
blt.s 2f
cmp.w (2,%a0),%d0
bgt.s 2f
addq.w #2,(%a1)
2:
move.w #0x12c,%d0
cmp.w (%a0),%d0
ble.s 4f
cmp.w (2,%a0),%d0
bne.s 3f
4:
moveq #0xa,%d0
add.w %d0,(%a1)
3:
move.w #0x12c,%d0
cmp.w (%a0),%d0
bgt.s 5f
cmp.w (2,%a0),%d0
blt.s 5f
move.w (%a1),(%a1)
bra.s 6f
5:
tst.w (%a0)
bpl.s 7f
subq.w #1,(%a1)
7:
6:
unlk %fp
rts
.globl CRX_$REL
CRX_$REL:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,(-6,%fp)
move.w %d1,(-4,%fp)
clr.w (-2,%fp)
pea (-8,%fp)
pea (-6,%fp)
bsr.s REL
addq.w #8,%sp
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl UNS
UNS:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.w (%a1)
move.w #0x3e8,%d0
cmp.w (%a0),%d0
bcs.s 2f
cmp.w (2,%a0),%d0
bcc.s 1f
2:
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CRX_$UNS
CRX_$UNS:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,(-4,%fp)
move.w %d1,(-2,%fp)
pea (-6,%fp)
pea (-4,%fp)
bsr.s UNS
addq.w #8,%sp
subq.l #2,%sp
move.w (-6,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl SKIP
SKIP:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.w (%a1)
tst.w (%a0)
beq.s 2f
cmpi.w #0x12c,(2,%a0)
bne.s 1f
2:
cmpi.w #0x12c,(4,%a0)
bne.s 1f
move.w #1,(%a1)
1:
unlk %fp
rts
.globl CRX_$SKIP
CRX_$SKIP:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
move.w %d0,(-6,%fp)
move.w %d1,(-4,%fp)
move.w %d2,(-2,%fp)
pea (-8,%fp)
pea (-6,%fp)
bsr.s SKIP
addq.w #8,%sp
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (EXEC_$MARK).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl LONG
LONG:
link.w %fp,#0
movea.l (8,%fp),%a0
move.l #0x186a0,%d0
movea.l (0xc,%fp),%a1
cmp.l (%a0),%d0
blt.s 1f
cmp.l (4,%a0),%d0
bge.s 1f
move.w #1,(%a1)
bra.s 2f
1:
move.w #2,(%a1)
2:
unlk %fp
rts
.globl CRX_$LONG
CRX_$LONG:
link.w %fp,#-0xc
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.l %d0,(-8,%fp)
move.l %d1,(-4,%fp)
pea (-0xa,%fp)
pea (-8,%fp)
bsr.s LONG
addq.w #8,%sp
subq.l #2,%sp
move.w (-0xa,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl NEST
NEST:
link.w %fp,#0
pea (%a2)
movea.l (0xc,%fp),%a0
movea.l (0x10,%fp),%a1
moveq #-1,%d0
movea.l (8,%fp),%a2
cmp.w (%a2),%d0
bne.s 1f
cmp.w (%a0),%d0
bne.s 2f
cmp.w (2,%a0),%d0
bne.s 3f
move.w #2,(%a1)
bra.s 6f
3:
move.w #1,(%a1)
bra.s 6f
2:
move.w #3,(%a1)
bra.s 6f
1:
cmp.w (%a0),%d0
beq.s 7f
move.w #4,(%a1)
bra.s 8f
7:
move.w #5,(%a1)
8:
6:
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl CRX_$NEST
CRX_$NEST:
link.w %fp,#-0x10
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
move.w %d0,(-6,%fp)
move.w %d1,(-0xc,%fp)
move.w %d2,(-0xa,%fp)
pea (-0xe,%fp)
pea (-0xc,%fp)
pea (-6,%fp)
bsr.s NEST
lea (0xc,%sp),%sp
subq.l #2,%sp
move.w (-0xe,%fp),-(%sp)
jsr (EXEC_$MARK).l
move.l (-0x14,%fp),%d2
unlk %fp
rts
.globl BOTH
BOTH:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
tst.w (2,%a0)
beq.s 1f
moveq #4,%d0
cmp.w (%a0),%d0
bne.s 1f
cmp.w (2,%a0),%d0
bne.s 2f
move.w #1,(%a1)
bra.s 4f
2:
move.w #2,(%a1)
bra.s 4f
1:
cmpi.w #4,(2,%a0)
bne.s 5f
move.w #3,(%a1)
bra.s 6f
5:
move.w #4,(%a1)
6:
4:
unlk %fp
rts
.globl CRX_$BOTH
CRX_$BOTH:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,(-6,%fp)
move.w %d1,(-4,%fp)
pea (-8,%fp)
pea (-6,%fp)
bsr.s BOTH
addq.w #8,%sp
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.balignw 4,0x2048
