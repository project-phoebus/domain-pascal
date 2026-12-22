.text
P:
link.w %fp,#-4
clr.b (CRSR_SHOWN).l
move.l (-4,%a5),-(%sp)
jsr (USE).l
move.w #1,(%a5)
unlk %fp
rts
.globl CELLS_LIST
CELLS_LIST:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bsr.s P
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.CELLS_LIST","aw",@progbits
.balign 4
.long UID_$NIL
.Ldata:
.space 4
