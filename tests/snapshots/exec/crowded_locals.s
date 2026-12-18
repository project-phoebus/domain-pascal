.text
.globl REALS_IN
REALS_IN:
link.w %fp,#-0x48
movem.l %d2-%d7/%a2,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a0
move.l (%a0),(-0x2c,%fp)
moveq #9,%d0
clr.w (-0x36,%fp)
.balignw 4,0x2048
2:
move.w (-0x36,%fp),%d1
lsl.w #2,%d1
move.l #0x3f800000,(-0x28,%fp,%d1.w)
addq.w #1,(-0x36,%fp)
dbf %d0,2b
move.w #3,(-0x32,%fp)
move.l #0x186a0,(-0x3c,%fp)
clr.b (-0x3e,%fp)
move.b #0xfa,(-0x40,%fp)
clr.w (-0x38,%fp)
move.w (%a2),%d0
move.w %d0,%d6
subq.w #1,%d6
bmi.w 4f
move.w %d0,(-0x36,%fp)
.balignw 4,0x2048
5:
move.w (-0x32,%fp),%d7
subq.w #1,(-0x32,%fp)
bpl.s 7f
move.w #9,(-0x32,%fp)
7:
pea (-0x44,%fp)
move.w %d7,%d0
lsl.w #2,%d0
move.l (-0x28,%fp,%d0.w),-(%sp)
move.l (-0x2c,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x44,%fp),(-0x30,%fp)
pea (-0x44,%fp)
move.l (-0x30,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x3f80,0x0000,0xff3e
move.w (-0x32,%fp),%d0
lsl.w #2,%d0
move.l (-0x44,%fp),(-0x28,%fp,%d0.w)
pea (-0x44,%fp)
move.w %d7,%d0
lsl.w #2,%d0
move.l (-0x28,%fp,%d0.w),-(%sp)
move.l (-0x30,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0030,0xff3e
move.l (-0x44,%fp),(-0x2c,%fp)
move.w (-0x38,%fp),%d0
add.w (-0x36,%fp),%d0
add.w %d7,%d0
move.w %d0,(-0x38,%fp)
tst.w %d7
bne.s 8f
st (-0x3e,%fp)
8:
addq.b #1,(-0x40,%fp)
addq.l #1,(-0x3c,%fp)
cmpi.l #0x186a3,(-0x3c,%fp)
bne.s 9f
move.l (-0x3c,%fp),(-0x3c,%fp)
9:
subq.w #1,(-0x36,%fp)
dbf %d6,5b
4:
move.w (-0x38,%fp),%d0
ext.l %d0
move.l %d0,(-0x48,%fp)
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w (-0x32,%fp),%d0
ext.l %d0
move.l %d0,(-0x48,%fp)
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l (-0x2c,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0154,0x0068
move.w (%a2),%d1
ext.l %d1
add.l %d1,%d1
add.l %d0,%d1
addq.l #4,%d1
move.l %d1,(-0x48,%fp)
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
tst.b (-0x3e,%fp)
bpl.s 10f
clr.l %d0
move.b (-0x40,%fp),%d0
move.l %d0,(-0x48,%fp)
pea (-0x48,%fp)
bra.s 12f
10:
pea (.Lc0,%pc)
12:
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
11:
move.l (-0x3c,%fp),%d0
subq.l #2,%d0
move.l %d0,(-0x48,%fp)
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x64,%fp),%d2-%d7/%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000
.globl CL_$REALS
CL_$REALS:
link.w %fp,#-4
movem.l %d2-%d5,-(%sp)
pea (-4,%fp)
jsr (FPP_$ESLC).l
.short 0x3f80,0x0000,0xff3e
pea (-4,%fp)
pea (.Lc1,%pc)
bsr.w REALS_IN
movem.l (-0x14,%fp),%d2-%d5
unlk %fp
rts
.Lc1:
.short 0x0005
.globl IN_LOOPS
IN_LOOPS:
link.w %fp,#-0x40
movem.l %d2-%d7/%a2,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a0
moveq #7,%d0
move.w #1,(-0x26,%fp)
.balignw 4,0x2048
2:
move.w (-0x26,%fp),%d1
lsl.w #2,%d1
move.l (%a0),(-0x24,%fp,%d1.w)
addq.w #1,(-0x26,%fp)
dbf %d0,2b
move.l (%a0),(-0x24,%fp)
clr.w (-0x32,%fp)
clr.w (-0x34,%fp)
moveq #7,%d6
move.w #1,(-0x26,%fp)
.balignw 4,0x2048
5:
pea (-0x3c,%fp)
move.w (-0x26,%fp),%d0
lsl.w #2,%d0
move.l (-0x24,%fp,%d0.w),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
move.w (-0x26,%fp),%d0
add.w %d0,(-0x32,%fp)
addq.w #1,(-0x34,%fp)
addq.w #1,(-0x26,%fp)
dbf %d6,5b
move.w (-0x32,%fp),%d0
ext.l %d0
move.l %d0,(-0x40,%fp)
pea (-0x40,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
moveq #0x19,%d6
move.b #0x41,(-0x2c,%fp)
.balignw 4,0x2048
8:
pea (-0x3c,%fp)
move.l (-0x20,%fp),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
clr.w %d7
move.b (-0x2c,%fp),%d7
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0050,0x42c8,0x0000
blt.s 7f
addq.w #1,(-0x32,%fp)
addq.b #1,(-0x2c,%fp)
dbf %d6,8b
7:
move.w %d7,%d0
ext.l %d0
move.l %d0,(-0x40,%fp)
pea (-0x40,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w (-0x32,%fp)
tst.w (%a2)
ble.s 10f
move.w (%a2),%d0
move.w %d0,%d6
subq.w #1,%d6
bmi.s 11f
move.w %d0,(-0x26,%fp)
.balignw 4,0x2048
12:
move.w (-0x26,%fp),%d0
move.w (%a2),%d7
sub.w %d0,%d7
blt.s 14f
move.w %d0,(-0x28,%fp)
.balignw 4,0x2048
15:
pea (-0x3c,%fp)
move.w (-0x28,%fp),%d0
lsl.w #2,%d0
move.l (-0x24,%fp,%d0.w),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
addq.w #1,(-0x32,%fp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0050,0x4000,0x0000
ble.s 17f
clr.w (-0x32,%fp)
17:
addq.w #1,(-0x28,%fp)
dbf %d7,15b
14:
subq.w #1,(-0x26,%fp)
dbf %d6,12b
11:
10:
move.w (-0x32,%fp),%d0
ext.l %d0
move.l %d0,(-0x40,%fp)
pea (-0x40,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w (-0x34,%fp)
moveq #7,%d6
move.w #1,(-0x26,%fp)
.balignw 4,0x2048
19:
pea (-0x3c,%fp)
move.w (-0x26,%fp),%d0
lsl.w #2,%d0
move.l (-0x24,%fp,%d0.w),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
cmpi.w #3,(-0x26,%fp)
beq.s 18f
move.w (-0x26,%fp),%d0
add.w %d0,(-0x34,%fp)
addq.w #1,(-0x26,%fp)
dbf %d6,19b
18:
move.w (-0x34,%fp),%d0
ext.l %d0
move.l %d0,(-0x40,%fp)
pea (-0x40,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-0x38,%fp)
move.w (%a2),%d0
cmpi.w #1,%d0
beq.s 22f
cmpi.w #3,%d0
beq.s 23f
bra.s 24f
22:
pea (.Lc0,%pc)
bra.s 30f
23:
move.w (%a2),%d6
ext.l %d6
subq.l #1,%d6
bmi.s 25f
moveq #1,%d7
.balignw 4,0x2048
26:
pea (-0x3c,%fp)
move.l (-0x1c,%fp),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
move.l (-0x38,%fp),%d0
add.l %d7,%d0
add.l %d7,%d0
move.l %d0,(-0x38,%fp)
addq.l #1,%d7
dbf %d6,26b
clr.w %d6
subq.l #1,%d6
bcc.s 26b
25:
pea (-0x38,%fp)
bra.s 30f
24:
pea (.Lc2,%pc)
30:
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
21:
clr.l (-0x38,%fp)
moveq #2,%d6
move.l #0x8234,%d7
.balignw 4,0x2048
29:
pea (-0x3c,%fp)
move.l (-0x1c,%fp),-(%sp)
move.l (-0x24,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xff3e
move.l (-0x3c,%fp),(-0x24,%fp)
move.l (-0x38,%fp),%d0
add.l %d7,%d0
add.l %d7,%d0
move.l %d0,(-0x38,%fp)
move.w (-0x32,%fp),%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
add.w (-0x34,%fp),%d0
addq.w #1,%d0
move.w %d0,(-0x34,%fp)
addq.l #1,%d7
dbf %d6,29b
ext.l %d0
move.l %d0,(-0x40,%fp)
pea (-0x40,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x38,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x5c,%fp),%d2-%d7/%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc2:
.short 0x0000,0x0001
.globl CL_$INDICES
CL_$INDICES:
link.w %fp,#-4
movem.l %d2-%d5,-(%sp)
pea (-4,%fp)
jsr (FPP_$ESLC).l
.short 0x3f80,0x0000,0xff3e
pea (-4,%fp)
pea (.Lc3,%pc)
bsr.w IN_LOOPS
movem.l (-0x14,%fp),%d2-%d5
unlk %fp
rts
.Lc3:
.short 0x0003
.globl CL_$PARAMS
CL_$PARAMS:
link.w %fp,#-0x1c
movem.l %d2-%d7,-(%sp)
move.w (8,%fp),%d6
move.l (0xa,%fp),%d0
move.b (0xe,%fp),%d0
move.l (0x10,%fp),%d0
move.l #0x40000000,(-4,%fp)
move.w #0xc,(-6,%fp)
clr.w (-0xa,%fp)
clr.w (-0xc,%fp)
clr.l (-0x10,%fp)
clr.l (-0x14,%fp)
moveq #3,%d7
.balignw 4,0x2048
2:
pea (-0x18,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0xff3e
move.l (-0x18,%fp),(-4,%fp)
addq.w #3,(-0xa,%fp)
clr.w %d0
move.b (0xe,%fp),%d1
move.b %d1,%d0
add.w (-0xc,%fp),%d0
move.w %d0,(-0xc,%fp)
move.l (0xa,%fp),%d0
add.l %d0,(-0x10,%fp)
move.l (0x10,%fp),%d0
add.l %d0,(-0x14,%fp)
lsl.w (-6,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0050,0x447a,0x0000
ble.s 4f
moveq #1,%d6
4:
dbf %d7,2b
move.w (-6,%fp),%d0
bpl.s 5f
addq.w #7,%d0
5:
asr.w #3,%d0
ext.l %d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d6,%d0
ext.l %d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0xa,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l %d0
move.b (0xe,%fp),%d1
move.b %d1,%d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x10,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w (-0xa,%fp),%d0
ext.l %d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w (-0xc,%fp),%d0
ext.l %d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x14,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x34,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
