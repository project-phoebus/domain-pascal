.text
.globl TAKE
TAKE:
link.w %fp,#0
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl TAKE_W
TAKE_W:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl BITS
BITS:
link.w %fp,#0
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl THROUGH
THROUGH:
link.w %fp,#-8
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.s TAKE
addq.w #4,%sp
moveq #9,%d2
move.w %d2,%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.s TAKE
addq.w #4,%sp
andi.w #-2,%d2
move.w %d2,%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.s TAKE
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl REALS
REALS:
link.w %fp,#-8
movem.l %d2-%d5/%a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
pea (-8,%fp)
move.l (%a3),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x3f00,0x0000,0xff3e
pea (-8,%fp)
bsr.w BITS
addq.w #4,%sp
pea (-8,%fp)
move.l (%a3),-(%sp)
move.w (%a2),-(%sp)
jsr (FPP_$).l
.short 0x0054,0x0024,0xff3e
pea (-8,%fp)
bsr.w BITS
addq.w #4,%sp
pea (-8,%fp)
move.w (%a2),-(%sp)
jsr (FPP_$).l
.short 0x0054,0x002c,0x3f55,0x5555,0xff3e
move.l (-8,%fp),(-4,%fp)
pea (-4,%fp)
bsr.w BITS
movem.l (-0x20,%fp),%d2-%d5/%a2-%a3
unlk %fp
rts
.globl CA_$RUN
CA_$RUN:
link.w %fp,#-8
movem.l %d2-%d5/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w #0x4d,(2,%a5)
move.w #5,(%a5)
move.w (%a5),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.w TAKE
addq.w #4,%sp
move.w #-0x8000,(%a5)
move.w (%a5),%d0
ext.l %d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.w TAKE
addq.w #4,%sp
move.w #5,(%a5)
pea (%a5)
bsr.w THROUGH
addq.w #4,%sp
move.w #3,(%a5)
pea (%a5)
bsr.w TAKE_W
addq.w #4,%sp
pea (-4,%fp)
jsr (FPP_$ESLC).l
.short 0x4040,0x0000,0xff3e
pea (-4,%fp)
pea (.Lc0,%pc)
bsr.w REALS
movem.l (-0x1c,%fp),%d2-%d5/%a5
unlk %fp
rts
.Lc0:
.short 0x0003
.balignw 4,0x2048
.section ".bss.moddata.CONVERTED_ARGS","aw",@nobits
.balign 4
.Ldata:
.space 4
