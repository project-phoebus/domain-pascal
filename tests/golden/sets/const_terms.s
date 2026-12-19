.text
.globl CT_$HELD
CT_$HELD:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d2
clr.l %d3
bra.s 2f
.balignw 4,0x2048
1:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (CT_$NEXT).l
addq.w #4,%sp
cmpi.w #3,%d2
bne.s 4f
ori.l #0x200,%d3
bra.s 5f
4:
cmpi.w #4,%d2
bne.s 6f
andi.l #-0x201,%d3
6:
5:
subq.w #1,%d2
2:
tst.w %d2
bgt.s 1b
move.l %d3,%d0
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl CT_$HELD_WORD
CT_$HELD_WORD:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d2
clr.w %d3
bra.s 2f
.balignw 4,0x2048
1:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (CT_$NEXT).l
addq.w #4,%sp
cmpi.w #3,%d2
bne.s 4f
ori.w #2,%d3
4:
subq.w #1,%d2
2:
tst.w %d2
bgt.s 1b
move.w %d3,%d0
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl CT_$VALUE
CT_$VALUE:
link.w %fp,#0
movea.l (8,%fp),%a0
move.l (%a0),%d0
movea.l (0xc,%fp),%a0
andi.w #-0x801,%d0
ori.w #0x400,%d0
move.l %d0,(%a0)
unlk %fp
rts
.balignw 4,0x2048
