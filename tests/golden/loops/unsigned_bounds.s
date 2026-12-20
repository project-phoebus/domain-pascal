.text
.globl FROM_TWO
FROM_TWO:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
addq.w #1,%d1
cmpi.w #2,%d1
bcs.s 1f
subq.w #2,%d1
moveq #2,%d3
move.w %d1,%d2
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (USE).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl LOW_FIRST
LOW_FIRST:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d2
addq.w #1,%d2
cmpi.w #0x20,%d2
bhi.s 1f
moveq #0x20,%d0
sub.w %d2,%d0
move.w %d0,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (USE).l
addq.w #4,%sp
addq.w #1,%d2
dbf %d3,2b
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl FROM_ONE
FROM_ONE:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
beq.s 1f
subq.w #1,%d1
moveq #1,%d3
move.w %d1,%d2
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (USE).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl FROM_ZERO
FROM_ZERO:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
clr.w %d3
subq.w #1,%d1
move.w %d1,%d2
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (USE).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
