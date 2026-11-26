.text
.globl MEC_$CHK
MEC_$CHK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
movea.l (-4,%a5),%a0
cmp.l (%a0),%d0
seq %d0
move.l (8,%fp),%d1
movea.l (-8,%a5),%a0
cmp.l (%a0),%d1
seq %d1
or.b %d1,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl MEC_$BUMP
MEC_$BUMP:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (-4,%a5),%a0
addq.l #1,(%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.MEC","aw",@progbits
.balign 4
.long MEC_$B
.long MEC_$A
.Ldata:
