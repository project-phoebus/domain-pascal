.text
.globl FLG_$RUN
FLG_$RUN:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.l %d0,%d2
move.l %d1,%d3
addq.l #1,%d2
sub.l %d2,%d3
bcs.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
addq.l #1,%d2
dbf %d3,2b
clr.w %d3
subq.l #1,%d3
bcc.s 2b
1:
subq.l #2,%sp
move.w #0x64,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl FLG_$DIFF
FLG_$DIFF:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.l %d0,%d2
move.l %d1,%d3
subq.l #1,%d3
sub.l %d2,%d3
bcs.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
addq.l #1,%d2
dbf %d3,2b
clr.w %d3
subq.l #1,%d3
bcc.s 2b
1:
subq.l #2,%sp
move.w #0xc8,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl FLG_$DOWN
FLG_$DOWN:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.l %d0,%d2
subq.l #1,%d2
move.l %d2,%d3
sub.l %d1,%d3
blt.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #1,%d2
dbf %d3,2b
clr.w %d3
subq.l #1,%d3
bcc.s 2b
1:
subq.l #2,%sp
move.w #0x12c,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
