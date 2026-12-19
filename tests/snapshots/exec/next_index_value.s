.text
.globl SAME
SAME:
link.w %fp,#-4
move.w (8,%fp),%d0
unlk %fp
rts
.globl WORK
WORK:
link.w %fp,#-0x1c
movem.l %d2-%d7/%a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
clr.w %d2
move.w (%a2),%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d3
moveq #1,%d4
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d4,%d5
addq.w #1,%d5
move.w %d5,-(%sp)
bsr.s SAME
addq.w #4,%sp
add.w %d0,%d2
move.w %d5,%d4
dbf %d3,2b
1:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d2
move.w (%a2),%d3
move.w %d3,%d4
subq.w #1,%d4
bmi.s 4f
.balignw 4,0x2048
5:
subq.l #2,%sp
move.w %d3,%d5
subq.w #1,%d5
move.w %d5,-(%sp)
bsr.s SAME
addq.w #4,%sp
cmpi.w #2,%d0
ble.s 7f
addi.w #0x64,%d2
7:
subq.l #2,%sp
move.w %d5,-(%sp)
bsr.s SAME
addq.w #4,%sp
add.w %d0,%d2
cmpi.w #0x64,%d2
blt.s 8f
subi.w #0x64,%d2
8:
move.w %d5,%d3
dbf %d4,5b
4:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-0x10,%fp)
move.l (%a3),%d2
move.l %d2,%d3
addq.l #2,%d3
sub.l %d2,%d3
blt.s 9f
.balignw 4,0x2048
10:
cmp.l (%a3),%d2
bgt.s 11f
move.l (-0x10,%fp),%d4
subq.l #2,%sp
add.l %d2,%d4
move.w #8,-(%sp)
addq.l #1,%d4
bsr.w SAME
addq.w #4,%sp
move.w %d0,%d1
ext.l %d1
add.l %d1,%d4
move.l %d4,(-0x10,%fp)
11:
addq.l #1,%d2
dbf %d3,10b
clr.w %d3
subq.l #1,%d3
bcc.s 10b
9:
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d2
move.w (%a2),%d0
subq.w #1,%d0
bmi.s 12f
move.w %d0,%d3
moveq #1,%d4
.balignw 4,0x2048
13:
cmpi.w #2,%d4
beq.s 14f
subq.l #2,%sp
move.w %d4,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w SAME
addq.w #4,%sp
add.w %d0,%d2
move.w %d4,%d0
addq.w #1,%d0
add.w %d0,%d2
14:
addq.w #1,%d4
dbf %d3,13b
12:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d2
move.w (%a2),%d0
subq.w #1,%d0
bmi.s 15f
move.w %d0,%d3
moveq #1,%d4
.balignw 4,0x2048
16:
btst #0,%d4
beq.s 18f
subq.l #2,%sp
move.w %d4,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w SAME
addq.w #4,%sp
add.w %d0,%d2
18:
addq.w #1,%d2
addq.w #1,%d4
dbf %d3,16b
15:
move.w %d2,%d0
ext.l %d0
addq.l #2,%d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d2
moveq #2,%d3
moveq #1,%d4
.balignw 4,0x2048
20:
move.w %d4,%d0
move.w %d4,%d1
addq.w #2,%d0
addq.w #1,%d1
sub.w %d1,%d0
blt.s 22f
move.w %d0,%d5
move.w %d1,%d6
.balignw 4,0x2048
23:
subq.l #2,%sp
move.w %d6,%d7
addq.w #1,%d7
move.w %d7,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.w %d2,%d1
add.w %d0,%d1
move.w %d1,(-0x1a,%fp)
subq.l #2,%sp
move.w %d4,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.w %d0,%d2
move.w %d7,%d6
add.w (-0x1a,%fp),%d2
dbf %d5,23b
22:
addq.w #1,%d4
dbf %d3,20b
move.w %d2,%d0
ext.l %d0
subi.l #9,%d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
moveq #9,%d4
moveq #1,%d3
.balignw 4,0x2048
26:
subq.l #2,%sp
move.w %d3,%d5
addq.w #1,%d5
move.w %d5,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.w %d0,%d2
cmpi.w #5,%d2
beq.s 25f
move.w %d5,%d3
dbf %d4,26b
25:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d3,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d2
move.w #0xc7,%d3
move.w #0xc8,%d4
.balignw 4,0x2048
29:
subq.l #2,%sp
move.w %d4,%d5
subq.w #1,%d5
move.w %d5,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.w %d0,%d2
cmpi.w #0xc7,%d2
beq.s 28f
move.w %d5,%d4
dbf %d3,29b
28:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x3c,%fp),%d2-%d7/%a2-%a3
unlk %fp
rts
.globl NX_$RUN
NX_$RUN:
link.w %fp,#0
pea (.Lc0,%pc)
pea (.Lc1,%pc)
bsr.w WORK
unlk %fp
rts
.Lc1:
.short 0x0004
.balignw 4,0x2048
.Lc0:
.short 0x0001,0x1170
.balignw 4,0x2048
