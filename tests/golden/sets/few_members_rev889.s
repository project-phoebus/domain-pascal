.text
.globl THREE
THREE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #0x50,%d0
beq.s 2f
cmpi.w #0x52,%d0
beq.s 2f
cmpi.w #0x51,%d0
bne.s 1f
2:
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl THROUGH_WITH
THROUGH_WITH:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (2,%a5),%d0
ext.l %d0
lsl.l #3,%d0
lea (0,%a5,%d0.l),%a0
movea.l (4,%a0),%a1
move.w (%a1),%d0
cmpi.w #0x50,%d0
beq.s 2f
cmpi.w #0x52,%d0
beq.s 2f
cmpi.w #0x51,%d0
bne.s 1f
2:
moveq #4,%d0
move.l %d0,(8,%a0)
1:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl FOUR
FOUR:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
cmpi.w #0x7f,%d0
beq.s 1f
cmpi.w #0x82,%d0
beq.s 1f
cmpi.w #0xea,%d0
beq.s 1f
cmpi.w #0x83,%d0
beq.s 1f
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl VALUE
VALUE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #0x4b,%d0
beq.s 3f
cmpi.w #0xa1,%d0
beq.s 3f
cmpi.w #0x90,%d0
bne.s 1f
3:
st %d0
bra.s 2f
1:
clr.b %d0
2:
movea.l (8,%fp),%a0
move.b %d0,(2,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FEW_MEMBERS_REV889","aw",@nobits
.balign 4
.Ldata:
.space 84
