.text
.globl DIFFERENCE
DIFFERENCE:
link.w %fp,#-4
move.w (8,%fp),%d0
sub.w (0xa,%fp),%d0
ext.l %d0
unlk %fp
rts
.globl PRODUCT
PRODUCT:
link.w %fp,#-4
move.w (8,%fp),%d0
sub.w (0xa,%fp),%d0
muls.w (0xc,%fp),%d0
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-4
move.w (8,%fp),%d0
add.w (0xa,%fp),%d0
ext.l %d0
add.l (0xc,%fp),%d0
unlk %fp
rts
.balignw 4,0x2048
