.text
.globl READ_ENTRY
READ_ENTRY:
link.w %fp,#-8
movem.l %d2-%d3/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.b %d0
cmpi.w #2,(0x52,%a5)
bge.s 1f
moveq #7,%d0
moveq #1,%d1
.balignw 4,0x2048
3:
move.w (0x52,%a5),%d2
addq.w #1,%d2
muls.w %d1,%d2
move.b %d2,(-1,%a5,%d1.w)
move.w %d1,%d2
add.w %d2,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
add.b (0x53,%a5),%d2
move.b %d2,(7,%a5,%d1.w)
addq.w #1,%d1
dbf %d0,3b
lea (%a5),%a0
movea.l (8,%fp),%a1
move.l %a0,(%a1)
lea (8,%a5),%a0
movea.l (0x10,%fp),%a2
move.l %a0,(%a2)
move.w (0x52,%a5),%d0
movea.l (0xc,%fp),%a0
addq.w #3,%d0
move.w %d0,(%a0)
moveq #2,%d0
movea.l (0x14,%fp),%a3
sub.w (0x52,%a5),%d0
move.w %d0,(%a3)
st %d0
1:
movem.l (-0x1c,%fp),%d2-%d3/%a2-%a3/%a5
unlk %fp
rts
.globl ALLOC
ALLOC:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
addq.w #1,(0x52,%a5)
moveq #0x16,%d0
muls.w (0x52,%a5),%d0
lea (-6,%a5,%d0.l),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl FILL
FILL:
link.w %fp,#-0x1c
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
lea (0x3c,%a5),%a2
bra.s 7f
.balignw 4,0x2048
1:
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
addq.l #8,%d0
move.l %d0,(-0x1c,%fp)
pea (-0x1c,%fp)
bsr.s ALLOC
addq.w #4,%sp
movea.l %a0,%a1
move.l %a1,(%a2)
movea.l %a1,%a2
move.w %d3,(4,%a1)
move.w %d3,%d0
subq.w #1,%d0
bmi.s 4f
moveq #1,%d1
.balignw 4,0x2048
5:
movea.l (-4,%fp),%a0
move.b (-1,%a0,%d1.w),(5,%a1,%d1.w)
addq.w #1,%d1
dbf %d0,5b
4:
move.w %d2,%d0
subq.w #1,%d0
bmi.s 7f
moveq #1,%d1
.balignw 4,0x2048
8:
move.w %d3,%d2
movea.l (-8,%fp),%a0
add.w %d1,%d2
move.b (-1,%a0,%d1.w),(5,%a1,%d2.w)
addq.w #1,%d1
dbf %d0,8b
7:
pea (-0x14,%fp)
pea (-8,%fp)
pea (-0x12,%fp)
pea (-4,%fp)
bsr.w READ_ENTRY
lea (0x10,%sp),%sp
move.w (-0x14,%fp),%d2
move.w (-0x12,%fp),%d3
tst.b %d0
bmi.s 1b
movem.l (-0x2c,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.globl SHOW
SHOW:
link.w %fp,#-0xc
movem.l %d2-%d4/%a2,-(%sp)
movea.l (8,%fp),%a2
movea.l (%a2),%a0
move.w (4,%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.l %d2
movea.l (%a2),%a0
move.w (4,%a0),%d0
subq.w #1,%d0
bmi.s 1f
moveq #1,%d1
.balignw 4,0x2048
2:
movea.l (%a2),%a0
clr.w %d3
move.b (5,%a0,%d1.w),%d3
addq.w #1,%d1
ext.l %d3
add.l %d3,%d2
dbf %d0,2b
1:
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.l %d2
movea.l (0xc,%fp),%a0
move.w (%a0),%d0
subq.w #1,%d0
bmi.s 4f
moveq #1,%d1
.balignw 4,0x2048
5:
movea.l (%a2),%a0
move.w (4,%a0),%d3
movea.l (%a2),%a0
add.w %d1,%d3
clr.w %d4
move.b (5,%a0,%d3.w),%d4
addq.w #1,%d1
ext.l %d4
add.l %d4,%d2
dbf %d0,5b
4:
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x1c,%fp),%d2-%d4/%a2
unlk %fp
rts
.globl HOP_$RUN
HOP_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
clr.w (0x52,%a5)
bsr.w FILL
pea (.Lc0,%pc)
lea (0x10,%a5),%a0
move.l %a0,(-4,%fp)
pea (-4,%fp)
bsr.w SHOW
addq.w #8,%sp
pea (.Lc1,%pc)
lea (0x26,%a5),%a0
move.l %a0,(-4,%fp)
pea (-4,%fp)
bsr.w SHOW
addq.w #8,%sp
lea (0x26,%a5),%a0
cmpa.l (0x10,%a5),%a0
seq %d0
clr.l %d1
lsr.b #7,%d0
move.b %d0,%d1
move.l %d1,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0002
.Lc1:
.short 0x0001
.balignw 4,0x2048
.section ".bss.moddata.HELD_OUT_POINTERS","aw",@nobits
.balign 4
.Ldata:
.space 84
