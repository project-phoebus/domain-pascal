.text
.globl BOTH
BOTH:
link.w %fp,#-4
movea.l (8,%fp),%a0
cmpi.w #0x7a,(%a0)
bne.s 1f
movea.l (8,%fp),%a0
cmpi.w #4,(8,%a0)
seq %d0
bra.s 2f
1:
clr.b %d0
2:
unlk %fp
rts
.globl EITHER
EITHER:
link.w %fp,#-4
movea.l (8,%fp),%a0
cmpi.w #0x7a,(%a0)
bne.s 2f
movea.l (8,%fp),%a0
tst.w (8,%a0)
bne.s 1f
2:
movea.l (8,%fp),%a0
cmpi.w #0x81,(%a0)
bne.s 3f
movea.l (8,%fp),%a0
movea.l (4,%a0),%a0
move.b (2,%a0),%d0
not.b %d0
bra.s 4f
3:
clr.b %d0
bra.s 4f
1:
st %d0
4:
unlk %fp
rts
.globl CALLED
CALLED:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
jsr (F).l
tst.b %d0
bmi.s 1f
movea.l (8,%fp),%a0
move.l (4,%a0),-(%sp)
jsr (F).l
bra.s 2f
1:
st %d0
2:
unlk %fp
rts
.globl IN_BYTE
IN_BYTE:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (8,%a0),%d0
cmpi.w #-0x80,%d0
blt.s 1f
cmpi.w #0x7f,%d0
sle %d0
bra.s 2f
1:
clr.b %d0
2:
unlk %fp
rts
.globl INNER
INNER:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
jsr (F).l
tst.b %d0
bpl.s 1f
movea.l (8,%fp),%a0
move.l (4,%a0),-(%sp)
jsr (F).l
tst.b %d0
bmi.s 2f
movea.l (8,%fp),%a0
cmpi.w #4,(8,%a0)
seq %d0
bra.s 3f
2:
st %d0
bra.s 3f
1:
clr.b %d0
3:
unlk %fp
rts
.balignw 4,0x2048
