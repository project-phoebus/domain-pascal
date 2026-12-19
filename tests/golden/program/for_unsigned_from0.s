.text
.globl FOR_UNSIGNED_FROM0
FOR_UNSIGNED_FROM0:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (2,%a5),%d2
clr.w (4,%a5)
.balignw 4,0x2048
2:
pea (4,%a5)
jsr (F).l
addq.w #4,%sp
addq.w #1,(4,%a5)
dbf %d2,2b
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_UNSIGNED_FROM0","aw",@nobits
.balign 4
.Ldata:
.space 12
