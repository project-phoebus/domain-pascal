.text
.globl WIDE_WORD_SUMS
WIDE_WORD_SUMS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.l %d0
move.w (%a5),%d0
addq.l #1,%d0
move.w %d0,(%a5)
subq.l #2,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
move.w (2,%a5),%d0
ext.l %d0
subq.l #1,%d0
move.w %d0,(2,%a5)
subq.l #2,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
clr.l %d0
move.w (%a5),%d0
addi.l #0xc,%d0
move.w %d0,(4,%a5)
subq.l #2,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
clr.w %d0
move.b (6,%a5),%d0
subi.w #0x30,%d0
move.w %d0,(4,%a5)
subq.l #2,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.WIDE_WORD_SUMS","aw",@progbits
.balign 4
.Ldata:
.byte 0xff,0xff,0x80,0x00,0x00,0x00,0x37
.space 1
