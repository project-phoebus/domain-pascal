.text
.globl BCLR_MASK
BCLR_MASK:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bclr #7,(%a5)
bclr #0,(2,%a5)
bclr #0,(5,%a5)
andi.l #0x7ffffffe,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BCLR_MASK","aw",@nobits
.balign 4
.Ldata:
.space 8
