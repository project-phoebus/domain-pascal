.text
THREE:
link.w %fp,#-0x14
movea.l (%fp),%a0
movea.l (%a0),%a0
movea.l (-4,%a0),%a1
move.w (-6,%a0),%d0
add.w %d0,(-2,%a1)
addq.w #1,(-4,%a1)
addq.w #1,(-6,%a0)
move.w (-6,%a0),%d0
add.w %d0,(-2,%a1)
unlk %fp
rts
TWO:
link.w %fp,#-0xc
movem.l %a2-%a3,-(%sp)
movea.l (%fp),%a2
movea.l (-4,%a2),%a3
move.w (-6,%a2),%d0
add.w %d0,(-2,%a3)
bsr.s THREE
move.w (-6,%a2),%d0
add.w %d0,(-2,%a3)
movem.l (-0x14,%fp),%a2-%a3
unlk %fp
rts
ONE:
link.w %fp,#-8
move.w (8,%fp),%d0
move.l %a1,(-4,%fp)
move.w %d0,(-6,%fp)
bsr.s TWO
unlk %fp
rts
OTHER:
link.w %fp,#-4
pea (%a2)
movea.l %a1,%a2
subq.l #2,%sp
move.w #2,-(%sp)
movea.l %a2,%a1
bsr.s ONE
movea.l (-8,%fp),%a2
unlk %fp
rts
INNER:
link.w %fp,#-0xc
movem.l %a2-%a3,-(%sp)
movea.l (%fp),%a2
movea.l (%a2),%a3
addq.w #1,(-2,%a3)
movea.l (-4,%a2),%a1
bsr.s OTHER
move.w (-4,%a3),%d0
sub.w %d0,(-2,%a3)
addq.w #1,(-4,%a3)
movem.l (-0x14,%fp),%a2-%a3
unlk %fp
rts
PLAIN:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
move.l (%fp),(-4,%fp)
bsr.s INNER
addq.w #1,(-4,%a2)
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl WORK
WORK:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.w (%a0),(-2,%fp)
clr.w (-4,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
movea.l %fp,%a1
bsr.w ONE
addq.w #4,%sp
move.w (-2,%fp),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
bsr.s PLAIN
move.w (-2,%fp),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w (-4,%fp),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #1,-(%sp)
movea.l %fp,%a1
bsr.w ONE
addq.w #4,%sp
move.w (-2,%fp),%d0
ext.l %d0
addq.l #1,%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
NOTE:
link.w %fp,#-0x10
movem.l %a2-%a3,-(%sp)
movea.l (%fp),%a2
movea.l (-4,%a2),%a3
move.w (-6,%a2),%d0
ext.l %d0
move.l %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
move.w (-6,%a2),%d0
add.w %d0,(-2,%a3)
moveq #0x64,%d0
add.w %d0,(-6,%a2)
movem.l (-0x18,%fp),%a2-%a3
unlk %fp
rts
WALK:
link.w %fp,#-8
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l %a1,%a2
move.l %a1,(-4,%fp)
move.w %d2,(-6,%fp)
cmpi.w #1,%d2
ble.s 1f
subq.l #2,%sp
move.w %d2,%d0
subq.w #1,%d0
move.w %d0,-(%sp)
movea.l %a2,%a1
bsr.s WALK
addq.w #4,%sp
1:
bsr.s NOTE
movem.l (-0x10,%fp),%d2/%a2
unlk %fp
rts
.globl DEEP
DEEP:
link.w %fp,#-8
clr.w (-2,%fp)
subq.l #2,%sp
movea.l (8,%fp),%a0
move.w (%a0),-(%sp)
movea.l %fp,%a1
bsr.s WALK
addq.w #4,%sp
move.w (-2,%fp),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl OF_$RUN
OF_$RUN:
link.w %fp,#0
pea (.Lc0,%pc)
bsr.w WORK
addq.w #4,%sp
pea (.Lc1,%pc)
bsr.s DEEP
unlk %fp
rts
.Lc0:
.short 0x0005
.Lc1:
.short 0x0003
.balignw 4,0x2048
