.text
.globl SQR_$W
SQR_$W:
link.w %fp,#-4
move.w (8,%fp),%d0
muls.w %d0,%d0
addq.l #1,%d0
unlk %fp
rts
.globl SQR_$L
SQR_$L:
link.w %fp,#-4
move.l (8,%fp),%d0
sub.l (0xc,%fp),%d0
move.l %d0,%d1
move.l %d1,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLL).l
unlk %fp
rts
.globl SQR_$SUM
SQR_$SUM:
link.w %fp,#-4
move.l %d2,-(%sp)
move.l (8,%fp),%d0
sub.l (0xc,%fp),%d0
move.l %d0,%d1
move.l %d1,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l %d0,%d1
move.l (0x10,%fp),%d0
sub.l (0x14,%fp),%d0
move.l %d0,%d2
move.l %d2,-(%sp)
move.l %d2,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
add.l %d0,%d1
move.l %d1,%d0
move.l (-8,%fp),%d2
unlk %fp
rts
.globl SQR_$VAR
SQR_$VAR:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
move.l (%sp),-(%sp)
jsr (M$MIS$LLL).l
unlk %fp
rts
.globl SQR_$WS
SQR_$WS:
link.w %fp,#-4
move.w (8,%fp),%d0
muls.w %d0,%d0
unlk %fp
rts
.globl SQR_$IN
SQR_$IN:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (0xa,%fp),%d0
bpl.s 1f
addq.w #1,%d0
1:
asr.w #1,%d0
move.w (8,%fp),%d1
ext.l %d0
ext.l %d1
sub.l %d0,%d1
move.l %d1,%d2
move.l %d2,-(%sp)
move.l %d2,-(%sp)
jsr (M$MIS$LLL).l
move.l (-8,%fp),%d2
unlk %fp
rts
.globl SQR_$OUT
SQR_$OUT:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
ext.l %d0
ext.l %d1
subq.l #1,%d1
bpl.s 1f
addq.l #1,%d1
1:
asr.l #1,%d1
add.l %d1,%d0
move.l %d0,%d2
move.l %d2,-(%sp)
move.l %d2,-(%sp)
jsr (M$MIS$LLL).l
move.l (-8,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
