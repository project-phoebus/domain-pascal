.text
ALL:
link.w %fp,#-0x1c
movem.l %d2-%d4/%a2-%a4,-(%sp)
move.l (0x14,%fp),%d2
move.l (0x10,%fp),%d3
movea.l (0xc,%fp),%a4
move.l (8,%fp),%d4
tst.l (4,%a4)
bne.s 1f
st %d0
bra.w 2f
1:
move.l %d2,(8,%a4)
cmpa.l %d3,%a4
beq.s 4f
movea.l (4,%a4),%a0
tst.l (%a0)
beq.s 4f
pea (%a4)
move.l %d3,-(%sp)
move.l %d4,-(%sp)
jsr (ADD).l
lea (0xc,%sp),%sp
4:
tst.l (%a4)
beq.s 5f
movea.l (0xc,%a4),%a2
bra.s 7f
.balignw 4,0x2048
6:
movea.l (0xc,%a2),%a3
cmp.l (8,%a2),%d2
beq.s 9f
move.l %d2,(8,%a2)
pea (%a2)
move.l %d3,-(%sp)
move.l %d4,-(%sp)
jsr (ADD).l
lea (0xc,%sp),%sp
9:
movea.l %a3,%a2
7:
cmpa.w #0,%a2
bne.s 6b
movea.l (0x10,%a4),%a0
bra.s 11f
.balignw 4,0x2048
10:
movea.l (%a0),%a3
movea.l (4,%a0),%a2
movea.l (4,%a2),%a0
cmp.l (8,%a0),%d2
beq.s 14f
move.l %d2,(8,%a0)
move.l %d2,-(%sp)
move.l %d3,-(%sp)
move.l (8,%a2),-(%sp)
move.l %d4,-(%sp)
bsr.w ALL
lea (0x10,%sp),%sp
tst.b %d0
bmi.s 14f
clr.b %d0
bra.s 2f
14:
movea.l %a3,%a0
11:
cmpa.w #0,%a0
bne.s 10b
5:
st %d0
2:
movem.l (-0x34,%fp),%d2-%d4/%a2-%a4
unlk %fp
rts
.globl ENTRY
ENTRY:
link.w %fp,#-4
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
pea (1).w
move.l (0xc,%fp),-(%sp)
move.l (%sp),-(%sp)
pea (%a2)
bsr.w ALL
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BLOCK_END_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
