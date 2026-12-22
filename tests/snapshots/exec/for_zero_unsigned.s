.text
.globl FOR_ZERO_$U
FOR_ZERO_$U:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
clr.l %d3
move.w %d2,%d0
.balignw 4,0x2048
2:
addq.l #1,%d3
dbf %d0,2b
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,(%a5)
clr.l %d3
move.w %d2,%d0
.balignw 4,0x2048
5:
addq.l #1,%d3
dbf %d0,5b
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl FOR_ZERO_$S
FOR_ZERO_$S:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
clr.l %d2
tst.w %d0
bmi.s 1f
move.w %d0,%d0
.balignw 4,0x2048
2:
addq.l #1,%d2
dbf %d0,2b
1:
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_ZERO_UNSIGNED","aw",@nobits
.balign 4
.Ldata:
.space 4
