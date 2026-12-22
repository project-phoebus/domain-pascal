.text
.globl P32_$START
P32_$START:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
addq.l #1,(%a5)
addq.l #1,(.Ldata+0xa).l
move.w (.Ldata+8).l,(4,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PAST_32K_REV889","aw",@nobits
.balign 4
.Ldata:
.space 108052
