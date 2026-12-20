.text
.globl REPLY
REPLY:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
pea (-4,%fp)
jsr (ASK).l
addq.w #4,%sp
move.l (-4,%fp),(%a2)
bne.s 1f
movea.l (0xc,%fp),%a0
move.w #1,(%a0)
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl FIELD
FIELD:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
pea (-4,%fp)
jsr (ASK).l
addq.w #4,%sp
move.l (-4,%fp),(4,%a2)
tst.l (4,%a2)
bne.s 1f
movea.l (0xc,%fp),%a0
move.w #1,(%a0)
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl GROW
GROW:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
beq.s 1f
cmp.w (%a5),%d0
bgt.s 1f
movea.l (0xc,%fp),%a1
move.w #1,(%a1)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl ELEMENT
ELEMENT:
link.w %fp,#-4
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.b (0xa,%fp),%d1
move.w %d0,%d2
lsl.w #2,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
lea (0,%a5,%d2.w),%a2
tst.b %d1
bmi.s 1f
clr.w (2,%a2)
1:
pea (2,%a2)
jsr (USE).l
clr.w (4,%a2)
movem.l (-0x14,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.STFLAGP","aw",@nobits
.balign 4
.Ldata:
.space 204
