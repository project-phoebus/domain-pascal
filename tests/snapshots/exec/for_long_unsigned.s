.text
.globl FOR_LONG_UNSIGNED_$RUN
FOR_LONG_UNSIGNED_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
clr.l %d4
move.l %d2,%d0
subq.l #1,%d0
subq.l #1,%d0
bmi.s 1f
.balignw 4,0x2048
2:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 1f
dbf %d0,2b
clr.w %d0
subq.l #1,%d0
bcc.s 2b
1:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
subq.l #1,%d0
bmi.s 4f
.balignw 4,0x2048
5:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 4f
dbf %d0,5b
clr.w %d0
subq.l #1,%d0
bcc.s 5b
4:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
subq.l #1,%d0
bmi.s 7f
.balignw 4,0x2048
8:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 7f
dbf %d0,8b
clr.w %d0
subq.l #1,%d0
bcc.s 8b
7:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
subq.l #1,%d0
bmi.s 10f
.balignw 4,0x2048
11:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 10f
dbf %d0,11b
clr.w %d0
subq.l #1,%d0
bcc.s 11b
10:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
subq.l #1,%d0
bmi.s 13f
.balignw 4,0x2048
14:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 13f
dbf %d0,14b
clr.w %d0
subq.l #1,%d0
bcc.s 14b
13:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x1c,%fp),%d2-%d4
unlk %fp
rts
.globl FOR_LONG_UNSIGNED_$HIGH
FOR_LONG_UNSIGNED_$HIGH:
link.w %fp,#-0x10
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d2
clr.l %d4
move.l %d2,%d3
move.l %d3,%d0
sub.l %d2,%d0
bcs.s 1f
.balignw 4,0x2048
2:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 1f
dbf %d0,2b
clr.w %d0
subq.l #1,%d0
bcc.s 2b
1:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
bcs.s 4f
.balignw 4,0x2048
5:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 4f
dbf %d0,5b
clr.w %d0
subq.l #1,%d0
bcc.s 5b
4:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d4
move.l %d2,%d0
sub.l %d3,%d0
blt.s 7f
.balignw 4,0x2048
8:
addq.l #1,%d4
cmpi.l #5,%d4
beq.s 7f
dbf %d0,8b
clr.w %d0
subq.l #1,%d0
bcc.s 8b
7:
move.l %d4,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d2
move.l %d3,%d0
sub.l %d3,%d0
bcs.s 10f
.balignw 4,0x2048
11:
addq.l #1,%d2
cmpi.l #5,%d2
beq.s 10f
dbf %d0,11b
clr.w %d0
subq.l #1,%d0
bcc.s 11b
10:
move.l %d2,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x1c,%fp),%d2-%d4
unlk %fp
rts
.balignw 4,0x2048
