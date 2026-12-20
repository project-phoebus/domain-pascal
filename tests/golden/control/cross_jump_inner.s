.text
.globl CONTROL
CONTROL:
link.w %fp,#0
movem.l %a2-%a3,-(%sp)
movea.l (0xc,%fp),%a0
movea.l (0x10,%fp),%a1
movea.l (8,%fp),%a2
tst.b (%a2)
bpl.s 1f
cmpi.w #1,(%a0)
ble.s 3f
move.w (%a0),%d0
subq.w #1,%d0
bra.s 4f
1:
move.w (%a0),%d0
addq.w #1,%d0
4:
move.w %d0,(%a1)
3:
movea.l (0x14,%fp),%a3
clr.l (%a3)
movem.l (-8,%fp),%a2-%a3
unlk %fp
rts
.globl ROUND
ROUND:
link.w %fp,#-4
movem.l %a2-%a3,-(%sp)
movea.l (0x10,%fp),%a0
movea.l (0x14,%fp),%a1
movea.l (0xc,%fp),%a2
movea.l (8,%fp),%a3
move.l (%a2),%d0
tst.b (%a3)
bpl.s 1f
move.w #1,(%a1)
bra.s 5f
1:
move.w #2,(%a1)
5:
tst.l %d0
bpl.s 4f
addq.l #3,%d0
4:
move.l %d0,(%a0)
3:
movem.l (-0xc,%fp),%a2-%a3
unlk %fp
rts
.balignw 4,0x2048
