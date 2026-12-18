.text
.globl STEP
STEP:
link.w %fp,#-4
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),%d0
add.w %d0,(%a1)
unlk %fp
rts
.globl BACK
BACK:
link.w %fp,#-4
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),%d0
sub.w %d0,(%a1)
unlk %fp
rts
.globl OTHER
OTHER:
link.w %fp,#-4
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),%d0
move.w %d0,%d1
add.w (%a1),%d1
movea.l (8,%fp),%a1
move.w %d1,(%a1)
unlk %fp
rts
.globl EXPR
EXPR:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (%a0),%d0
movea.l (0xc,%fp),%a0
ext.l %d0
move.l (%a0),%d1
movea.l (8,%fp),%a0
subq.l #1,%d1
add.l %d1,%d0
move.w %d0,(%a0)
unlk %fp
rts
.globl WP_$RUN
WP_$RUN:
link.w %fp,#-4
move.w #0x64,(-2,%fp)
pea (.Lc0,%pc)
pea (-2,%fp)
bsr.s STEP
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #-1,(-2,%fp)
pea (.Lc1,%pc)
pea (-2,%fp)
bsr.w STEP
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #0x64,(-2,%fp)
pea (.Lc2,%pc)
pea (-2,%fp)
bsr.w BACK
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #1,(-2,%fp)
pea (.Lc3,%pc)
pea (-2,%fp)
bsr.w OTHER
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #0x64,(-2,%fp)
pea (.Lc0,%pc)
pea (-2,%fp)
bsr.w EXPR
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0005
.Lc3:
.short 0x0002,0x0005
.Lc2:
.short 0x0003,0x0005
.Lc1:
.short 0x0001,0x0005
.balignw 4,0x2048
