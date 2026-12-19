.text
.globl INDEX_STRING_CONST
INDEX_STRING_CONST:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #2,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
lea (.Lc0,%pc),%a0
move.b (-1,%a0,%d1.w),(-1,%a5,%d1.w)
addq.w #1,%d1
dbf %d0,2b
moveq #2,%d2
moveq #1,%d3
.balignw 4,0x2048
5:
subq.l #2,%sp
clr.w %d0
move.b (-1,%a5,%d3.w),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,5b
subq.l #2,%sp
move.w #0x63,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x6162,0x6300
.balignw 4,0x2048
.section ".bss.moddata.INDEX_STRING_CONST","aw",@nobits
.balign 4
.Ldata:
.space 8
