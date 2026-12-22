.text
.globl GET
GET:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.b (-1,%a5,%d0.l),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WORD_SUM_INDEX_REV8_7_271","aw",@nobits
.balign 4
.Ldata:
.space 2048
