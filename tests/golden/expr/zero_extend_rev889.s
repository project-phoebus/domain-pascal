.text
.globl LOW
LOW:
link.w %fp,#0
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d2
movea.l (8,%fp),%a0
clr.l %d0
move.w (2,%a0),%d0
tst.l %d0
beq.s 1f
clr.l %d0
move.w %d2,%d0
move.l %d0,-(%sp)
jsr (SINK).l
addq.w #4,%sp
1:
move.l %d2,-(%sp)
jsr (SINK).l
move.l (-8,%fp),%d2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#0
pea (%a5)
pea (%a2)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d2
movea.l (8,%fp),%a2
clr.w %d0
move.b (5,%a2),%d0
lsl.w #2,%d0
move.w %d0,%d1
add.w %d1,%d1
add.w %d1,%d0
clr.l %d1
move.w %d0,%d1
move.l %d2,%d0
subi.l #0x20,%d0
sub.l %d1,%d0
move.l %d0,-(%sp)
jsr (SINK).l
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PRODUCT
PRODUCT:
link.w %fp,#0
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
move.l %d2,%d0
subq.l #1,%d0
lsl.l #5,%d0
move.l %d0,%d1
neg.l %d0
lsl.l #8,%d1
lsl.l #2,%d1
add.l %d1,%d0
lsl.l #2,%d1
add.l %d1,%d0
move.l %d0,-(%sp)
jsr (SINK).l
addq.w #4,%sp
move.l %d2,%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
add.l %d1,%d1
add.l %d1,%d0
move.l %d0,-(%sp)
jsr (SINK).l
move.l (-8,%fp),%d2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl BELOW
BELOW:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a2
move.b (4,%a0),%d1
move.b (4,%a2),%d0
ext.w %d1
ext.w %d0
cmp.w %d1,%d0
bge.s 1f
pea (1).w
jsr (SINK).l
addq.w #4,%sp
1:
move.b (4,%a2),%d0
ext.w %d0
ble.s 2f
pea (2).w
jsr (SINK).l
2:
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ZERO_EXTEND_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
