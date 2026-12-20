.text
.globl A
A:
link.w %fp,#0
movea.l (8,%fp),%a0
tst.w (0xa,%a0)
bpl.s 1f
movea.l (0xc,%fp),%a1
move.w #1,(%a1)
1:
unlk %fp
rts
.globl B
B:
link.w %fp,#0
movea.l (8,%fp),%a0
tst.w (0xa,%a0)
smi %d0
movea.l (0xc,%fp),%a0
move.b %d0,(%a0)
unlk %fp
rts
.balignw 4,0x2048
