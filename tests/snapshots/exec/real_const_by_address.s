.text
.globl SHOW_D
SHOW_D:
link.w %fp,#-4
movem.l %d2-%d5,-(%sp)
move.l (8,%fp),-(%sp)
jsr (FPP_$).l
.short 0x0074,0x00a0,0x4024,0x0000,0x0000,0x0000,0x00d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2-%d5
unlk %fp
rts
.globl SHOW_S
SHOW_S:
link.w %fp,#-4
movem.l %d2-%d5,-(%sp)
movea.l (8,%fp),%a0
move.l (%a0),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4120,0x0000,0x0068
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2-%d5
unlk %fp
rts
.globl PASS
PASS:
link.w %fp,#0
move.l (8,%fp),-(%sp)
bsr.s SHOW_D
unlk %fp
rts
.globl RC_$RUN
RC_$RUN:
link.w %fp,#0
pea (.Lc0,%pc)
bsr.w SHOW_D
addq.w #4,%sp
pea (.Lc1,%pc)
bsr.w SHOW_D
addq.w #4,%sp
pea (.Lc2,%pc)
bsr.s SHOW_S
addq.w #4,%sp
pea (.Lc3,%pc)
bsr.w SHOW_D
addq.w #4,%sp
pea (.Lc4,%pc)
bsr.s PASS
addq.w #4,%sp
pea (.Lc5,%pc)
bsr.s SHOW_S
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000,0x0000,0x0000
.Lc5:
.short 0xc0e0,0x0000
.Lc4:
.short 0x3ff8,0x0000,0x0000,0x0000
.Lc3:
.short 0x401c,0x0000,0x0000,0x0000
.Lc2:
.short 0x3fc0,0x0000
.Lc1:
.short 0xc004,0x0000,0x0000,0x0000
.balignw 4,0x2048
