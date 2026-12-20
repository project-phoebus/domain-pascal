.text
.globl P
P:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #0x20c,-(%sp)
move.l (%a5),-(%sp)
jsr (M$DIS$LLW).l
move.w %d0,(4,%a5)
ext.l %d0
addq.l #1,%d0
divs.w #7,%d0
move.w %d0,(6,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.DIV_CONST_REV889","aw",@nobits
.balign 4
.Ldata:
.space 8
