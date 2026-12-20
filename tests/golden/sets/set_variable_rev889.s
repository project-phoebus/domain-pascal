.text
.globl WIDE
WIDE:
link.w %fp,#0
movem.l %d2/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0x10,%fp),%d2
movea.l (0xc,%fp),%a2
move.w #0xff,%d0
movea.l (8,%fp),%a3
sub.w %d2,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l %a3,%a0
tst.w %d2
btst %d2,(0,%a0,%d0.w)
bls.s 1f
jsr (Q).l
1:
move.w #0xff,%d0
sub.w %d2,%d0
bcs.s 4f
lsr.w #3,%d0
movea.l %a3,%a0
tst.w %d2
btst %d2,(0,%a0,%d0.w)
bhi.s 3f
4:
move.w #0xff,%d0
sub.w %d2,%d0
bcs.s 2f
lsr.w #3,%d0
movea.l %a2,%a0
tst.w %d2
btst %d2,(0,%a0,%d0.w)
bls.s 2f
3:
jsr (Q).l
2:
movem.l (-0x10,%fp),%d2/%a2-%a3/%a5
unlk %fp
rts
.globl NARROW
NARROW:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
move.w #0xff,%d1
movea.l %a0,%a1
sub.w %d0,%d1
lsr.w #3,%d1
btst %d0,(0,%a1,%d1.w)
beq.s 1f
jsr (Q).l
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SET_VARIABLE_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
