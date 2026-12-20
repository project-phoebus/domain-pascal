.text
.globl CONST_PRODUCTS_$S
CONST_PRODUCTS_$S:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
clr.l %d1
move.w %d0,%d2
ext.l %d2
cmpi.l #8,%d2
bge.s 1f
addq.l #1,%d1
1:
cmpi.l #8,%d2
bne.s 2f
addq.l #2,%d1
2:
moveq #8,%d0
cmp.l %d2,%d0
bgt.s 3f
addq.l #4,%d1
3:
move.l %d1,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl CONST_PRODUCTS_$U
CONST_PRODUCTS_$U:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d1
clr.l %d0
clr.l %d2
move.w %d1,%d2
cmpi.l #8,%d2
bge.s 1f
moveq #1,%d0
1:
move.l (-8,%fp),%d2
unlk %fp
rts
TWICE:
link.w %fp,#-0xc
movea.l (8,%fp),%a0
move.w (%a0),%d0
move.w %d0,%d1
ext.l %d1
move.l %d1,%d0
unlk %fp
rts
.globl BY_ADDRESS
BY_ADDRESS:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
unlk %fp
rts
.globl CONST_PRODUCTS_$A
CONST_PRODUCTS_$A:
link.w %fp,#-8
pea (.Lc0,%pc)
bsr.s BY_ADDRESS
addq.w #4,%sp
move.l %d0,(-8,%fp)
pea (.Lc1,%pc)
bsr.s TWICE
add.l (-8,%fp),%d0
unlk %fp
rts
.Lc0:
.short 0x0008
.Lc1:
.short 0x0004
.balignw 4,0x2048
