.text
.globl F
F:
link.w %fp,#-4
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
movea.l (0x14,%fp),%a3
move.w (%a3),%d0
tst.b (2,%a0)
bne.s 1f
move.w #1,(%a2)
1:
cmpi.b #5,(2,%a0)
bne.s 2f
move.w #2,(%a2)
2:
move.b (2,%a0),%d1
cmp.b (3,%a0),%d1
bls.s 3f
move.w #3,(%a2)
3:
clr.w %d1
move.b (2,%a0),%d1
cmp.w %d0,%d1
bne.s 4f
move.w #4,(%a2)
4:
clr.w %d0
move.b (%a1),%d0
tst.w %d0
bne.s 5f
move.w #5,(%a2)
5:
clr.w %d0
clr.w %d1
move.b (%a1),%d0
move.b (1,%a1),%d1
cmp.w %d1,%d0
bls.s 6f
move.w #6,(%a2)
6:
clr.w %d0
move.b (%a1),%d0
cmpi.w #2,%d0
beq.s 8f
cmpi.w #1,%d0
bne.s 7f
8:
move.w #8,(%a2)
7:
movem.l (-0xc,%fp),%a2-%a3
unlk %fp
rts
.balignw 4,0x2048
