.text
.globl SAME
SAME:
link.w %fp,#-4
move.w (8,%fp),%d0
unlk %fp
rts
.globl FOR_TRANSFER_$RUN
FOR_TRANSFER_$RUN:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d2
clr.l (-4,%fp)
move.w %d2,%d0
subq.w #2,%d0
bmi.s 1f
.balignw 4,0x2048
2:
addq.l #1,(-4,%fp)
dbf %d0,2b
1:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
move.w %d2,%d0
subq.w #1,%d0
subq.w #1,%d0
bmi.s 4f
.balignw 4,0x2048
5:
addq.l #1,(-4,%fp)
dbf %d0,5b
4:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
move.w %d2,%d0
subq.w #1,%d0
addq.w #2,%d0
subq.w #1,%d0
bmi.s 7f
.balignw 4,0x2048
8:
addq.l #1,(-4,%fp)
dbf %d0,8b
7:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.w %d0,%d1
subq.w #1,%d1
bmi.s 10f
move.w %d1,%d0
.balignw 4,0x2048
11:
addq.l #1,(-4,%fp)
dbf %d0,11b
10:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
move.w %d2,%d0
subq.w #1,%d0
subi.w #-6,%d0
bcs.s 13f
.balignw 4,0x2048
14:
addq.l #1,(-4,%fp)
dbf %d0,14b
13:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d2,%d0
subq.w #1,%d0
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
