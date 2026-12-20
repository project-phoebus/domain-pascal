.text
.globl TABLES
TABLES:
link.w %fp,#-4
move.l (8,%fp),%d0
move.l (0xc,%fp),-(%sp)
lsr.l #6,%d0
move.l %d0,-(%sp)
jsr (M$MIU$LLL).l
unlk %fp
rts
.globl ROUND_DOWN
ROUND_DOWN:
link.w %fp,#-4
move.l (0xc,%fp),-(%sp)
move.l (8,%fp),-(%sp)
jsr (M$DIU$LLL).l
addq.w #8,%sp
move.l (0xc,%fp),-(%sp)
move.l %d0,-(%sp)
jsr (M$MIU$LLL).l
unlk %fp
rts
.globl OFFSET_PRODUCT
OFFSET_PRODUCT:
link.w %fp,#-4
move.l (8,%fp),%d0
move.l (0xc,%fp),-(%sp)
addq.l #1,%d0
move.l %d0,-(%sp)
jsr (M$MIU$LLL).l
unlk %fp
rts
.globl SIGNED_FACTOR
SIGNED_FACTOR:
link.w %fp,#-4
move.l (0xc,%fp),-(%sp)
move.l (8,%fp),-(%sp)
jsr (M$DIS$LLL).l
addq.w #8,%sp
move.l (0xc,%fp),-(%sp)
move.l %d0,-(%sp)
jsr (M$MIS$LLL).l
unlk %fp
rts
.balignw 4,0x2048
