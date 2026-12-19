.text
.globl FUD_$A
FUD_$A:
link.w %fp,#-0x10
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
clr.l %d2
clr.l %d3
move.w %d0,(%a5)
move.w %d0,%d1
beq.s 1f
subq.w #1,%d1
.balignw 4,0x2048
2:
clr.l %d4
addq.l #1,%d2
move.w %d0,%d4
subq.w #1,%d0
add.l %d4,%d3
dbf %d1,2b
1:
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x20,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl FUD_$B
FUD_$B:
link.w %fp,#-0xc
movem.l %d2-%d5/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
clr.l %d3
clr.w %d4
move.w %d2,%d5
move.w %d5,%d0
beq.s 1f
subq.w #1,%d0
.balignw 4,0x2048
2:
addq.l #1,%d3
move.w %d5,%d4
subq.w #1,%d5
dbf %d0,2b
1:
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.l %d0
move.w %d4,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
tst.w %d2
bne.s 4f
move.w %d5,(%a5)
4:
movem.l (-0x20,%fp),%d2-%d5/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_UINDEX_DOWN","aw",@nobits
.balign 4
.Ldata:
.space 4
