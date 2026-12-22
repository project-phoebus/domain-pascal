.text
.globl PROGRAM_INITIAL
PROGRAM_INITIAL:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
jsr (EXEC_$CLOBBER).l
cmpi.w #6,%d2
bne.s 1f
move.w #9,(%a5)
1:
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
cmpi.w #6,%d2
bne.s 2f
clr.b (2,%a5)
2:
tst.b (2,%a5)
bpl.s 3f
subq.l #2,%sp
move.w #-1,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
3:
move.w %d2,%d3
subq.l #2,%sp
addq.w #1,%d3
move.w %d3,%d0
add.w %d0,%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
addq.w #1,(%a5)
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$LOGV_W).l
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.Lc0:
.short 0x0005
.balignw 4,0x2048
.section ".moddata.PROGRAM_INITIAL","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x07,0xff,0x00,0x00,0x03
.space 2
