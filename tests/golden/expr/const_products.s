.text
.globl LIMIT
LIMIT:
link.w %fp,#-4
move.w (8,%fp),%d0
cmpi.w #4,%d0
bge.s 1f
moveq #1,%d0
bra.s 6f
1:
move.w %d0,%d1
ext.l %d1
cmpi.l #8,%d1
bge.s 3f
moveq #2,%d0
bra.s 6f
3:
cmpi.l #0xc,%d1
bge.s 5f
moveq #3,%d0
bra.s 6f
5:
moveq #4,%d0
6:
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-4
move.w (8,%fp),%d1
clr.w %d0
cmpi.w #0xc,%d1
bge.s 1f
moveq #1,%d0
1:
unlk %fp
rts
.balignw 4,0x2048
