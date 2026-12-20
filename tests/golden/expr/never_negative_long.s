.text
.globl NNL_$SIGNED
NNL_$SIGNED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
clr.l %d1
move.l (0xc,%fp),%d0
move.w (%a0),%d1
cmp.l %d0,%d1
ble.s 1f
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl NNL_$UNSIGNED
NNL_$UNSIGNED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
clr.l %d1
move.l (0xc,%fp),%d0
move.w (%a0),%d1
cmp.l %d0,%d1
bls.s 1f
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl NNL_$ORD
NNL_$ORD:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
move.w (2,%a0),%d0
movea.l (0xc,%fp),%a0
move.l %d0,(%a0)
unlk %fp
rts
.globl NNL_$ORD_CMP
NNL_$ORD_CMP:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
clr.l %d1
move.l (0xc,%fp),%d0
move.w (2,%a0),%d1
cmp.l %d0,%d1
bne.s 1f
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl NNL_$INTEGER
NNL_$INTEGER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (0xc,%fp),%d0
move.w (4,%a0),%d1
ext.l %d1
cmp.l %d0,%d1
ble.s 1f
move.w #1,(%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NEVER_NEGATIVE_LONG","aw",@nobits
.balign 4
.Ldata:
.space 4
