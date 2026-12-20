.text
.globl CLEAR
CLEAR:
link.w %fp,#0
movea.l (8,%fp),%a0
andi.b #0xf,(2,%a0)
ori.b #0x60,(2,%a0)
unlk %fp
rts
.globl SLASHES
SLASHES:
link.w %fp,#-0xc
move.l %d2,-(%sp)
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.w (%a0),%d0
lea (%a1),%a0
clr.w %d1
move.w %d0,%d2
subq.w #1,%d2
bmi.s 1f
move.w %d2,%d0
.balignw 4,0x2048
2:
cmpi.b #0x2f,(%a0)
bne.s 4f
addq.w #1,%d1
4:
addq.l #1,%a0
dbf %d0,2b
1:
move.w %d1,%d0
move.l (-0x10,%fp),%d2
unlk %fp
rts
.globl BSR_$RUN
BSR_$RUN:
link.w %fp,#-0xc
move.w #7,(-4,%fp)
ori.b #0xf8,(-2,%fp)
pea (-4,%fp)
bsr.s CLEAR
addq.w #4,%sp
tst.w (-2,%fp)
smi %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w (-2,%fp),%d0
btst #14,%d0
sne %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w (-2,%fp),%d0
btst #13,%d0
sne %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w (-2,%fp),%d0
btst #12,%d0
sne %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w (-2,%fp),%d0
btst #11,%d0
sne %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.l #0x612f622f,(-0xa,%fp)
move.w #0x2f63,(-6,%fp)
pea (.Lc0,%pc)
pea (-0xa,%fp)
bsr.w SLASHES
addq.w #8,%sp
move.w %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.Lc0:
.short 0x0006
.balignw 4,0x2048
