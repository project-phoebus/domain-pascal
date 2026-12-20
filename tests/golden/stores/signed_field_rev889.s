.text
.globl TOP
TOP:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.b (%a0),%d0
asr.b #3,%d0
ext.w %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LOW
LOW:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.b (1,%a0),%d0
lsl.b #4,%d0
asr.b #4,%d0
ext.w %d0
ext.l %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl TOP3
TOP3:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.b (2,%a0),%d0
asr.b #5,%d0
ext.w %d0
ext.l %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SIGNED_FIELD_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
