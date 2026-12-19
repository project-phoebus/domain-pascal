.text
.globl WIDE
WIDE:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
move.w (2,%a0),%d0
move.l %d0,-(%sp)
jsr (USE).l
unlk %fp
rts
.globl EQ
EQ:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
cmp.w (2,%a0),%d0
bne.s 1f
pea (1).w
jsr (USE).l
1:
unlk %fp
rts
.balignw 4,0x2048
