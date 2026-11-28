.text
SHIFTED:
link.w %fp,#-0xc
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
moveq #3,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
clr.w %d2
move.b (-1,%a0,%d1.w),%d2
addq.w #1,%d2
move.b %d2,(-9,%fp,%d1.w)
addq.w #1,%d1
dbf %d0,2b
move.l (-8,%fp),%d0
move.l (-0x10,%fp),%d2
unlk %fp
rts
PAIR:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w %d0,(-8,%fp)
move.w %d0,%d1
addq.w #4,%d1
move.w %d1,(-6,%fp)
move.l (-8,%fp),%d0
unlk %fp
rts
.globl RESULT_PARTS
RESULT_PARTS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l #0x41424344,(%a5)
pea (%a5)
bsr.s SHIFTED
addq.w #4,%sp
move.l %d0,(%a5)
subq.l #2,%sp
clr.w %d0
move.b (%a5),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
clr.w %d0
move.b (1,%a5),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w #5,-(%sp)
bsr.s PAIR
addq.w #4,%sp
move.l %d0,(4,%a5)
subq.l #2,%sp
move.w (6,%a5),-(%sp)
jsr (EXEC_$MARK).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.RESULT_PARTS","aw",@nobits
.balign 4
.Ldata:
.space 8
