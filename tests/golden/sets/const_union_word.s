.text
.globl P
P:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
tst.w (%a1)
bne.s 1f
moveq #1,%d0
or.w (%a0),%d0
bra.s 3f
1:
move.w (%a0),%d0
ori.w #0x100,%d0
3:
move.w %d0,(%a0)
unlk %fp
rts
.balignw 4,0x2048
