.text
.globl WAIT
WAIT:
link.w %fp,#-8
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (%a0),%a2
move.l (%a2),%d0
add.l (%a1),%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
.globl INVOKE
INVOKE:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a0
movea.l (%a0),%a2
pea (%a2)
jsr (EXEC_$LOG_L).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl AUI_$RUN
AUI_$RUN:
link.w %fp,#-0x38
pea (%a2)
moveq #0x28,%d0
move.l %d0,(-8,%fp)
lea (-0x30,%fp),%a2
pea (.Lc0,%pc)
lea (0x28,%a2),%a0
move.l %a0,(-0x38,%fp)
pea (-0x38,%fp)
bsr.s WAIT
addq.w #8,%sp
moveq #7,%d0
move.l %d0,(-8,%fp)
lea (-8,%fp),%a0
move.l %a0,(-0x38,%fp)
pea (-0x38,%fp)
bsr.s INVOKE
addq.w #4,%sp
moveq #0x28,%d0
move.l %d0,(-8,%fp)
pea (.Lc1,%pc)
lea (0x28,%a2),%a0
move.l %a0,(-0x38,%fp)
pea (-0x38,%fp)
bsr.w WAIT
movea.l (-0x3c,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000
.Lc1:
.short 0x0000,0x0001
.balignw 4,0x2048
