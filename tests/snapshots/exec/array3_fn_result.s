.text
YES_OR_NO:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a0
move.l (0xc,%fp),%d0
beq.s 1f
lea (.Lc0,%pc),%a1
bra.s 3f
1:
lea (.Lc1,%pc),%a1
3:
lea (%a0),%a2
move.b (%a1)+,(%a2)+
move.b (%a1)+,(%a2)+
move.b (%a1)+,(%a2)+
2:
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x7965,0x7300
.Lc1:
.short 0x6e6f,0x2000
.globl ARRAY3_FN_RESULT
ARRAY3_FN_RESULT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
pea (1).w
pea (-4,%fp)
bsr.s YES_OR_NO
addq.w #8,%sp
lea (-4,%fp),%a0
lea (%a5),%a1
moveq #2,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
subq.l #2,%sp
clr.w %d0
move.b (%a5),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
clr.w %d0
move.b (2,%a5),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
clr.l -(%sp)
pea (-4,%fp)
bsr.w YES_OR_NO
addq.w #8,%sp
lea (-4,%fp),%a0
lea (%a5),%a1
moveq #2,%d0
.balignw 4,0x2048
2:
move.b (%a0)+,(%a1)+
dbf %d0,2b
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
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ARRAY3_FN_RESULT","aw",@nobits
.balign 4
.Ldata:
.space 4
