.text
.globl SHIFTS
SHIFTS:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
lsr.w #4,%d0
lsr.w #4,%d1
sub.w %d0,%d1
move.w %d1,%d0
unlk %fp
rts
.globl PRODUCTS
PRODUCTS:
link.w %fp,#-4
move.w (0xc,%fp),%d0
muls.w (0xe,%fp),%d0
move.w (8,%fp),%d1
muls.w (0xa,%fp),%d1
sub.l %d0,%d1
move.l %d1,%d0
unlk %fp
rts
.globl VARIABLE
VARIABLE:
link.w %fp,#-4
move.w (0xa,%fp),%d0
move.w (8,%fp),%d1
addq.w #1,%d0
sub.w %d0,%d1
move.w %d1,%d0
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-4
move.w (8,%fp),%d0
muls.w (0xa,%fp),%d0
move.w (0xc,%fp),%d1
muls.w (0xe,%fp),%d1
add.l %d1,%d0
unlk %fp
rts
.balignw 4,0x2048
