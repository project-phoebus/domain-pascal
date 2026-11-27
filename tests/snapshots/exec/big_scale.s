.text
.globl BIG_SCALE_$DIST
BIG_SCALE_$DIST:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
swap %d0
movea.l (%a5),%a0
clr.w %d0
lsl.l #2,%d0
lea (0,%a0,%d0.l),%a0
move.l %a0,%d0
movea.l (%a5),%a0
lea (%a0),%a1
move.l %a1,%d1
sub.l %d1,%d0
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BIG_SCALE","aw",@nobits
.balign 4
.Ldata:
.space 4
