.text
.globl ONEBIT_ENUM_FIELD
ONEBIT_ENUM_FIELD:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bset #1,(%a5)
bclr #1,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ONEBIT_ENUM_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 4
