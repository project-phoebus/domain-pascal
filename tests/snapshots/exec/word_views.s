.text
.globl PICK
PICK:
link.w %fp,#-4
movea.l (0xc,%fp),%a0
clr.l %d0
move.w (%a0),%d0
movea.l (8,%fp),%a0
add.l %d0,%d0
move.w (-2,%a0,%d0.l),%d0
unlk %fp
rts
.globl MOVE_MEMBERS
MOVE_MEMBERS:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
move.w (%a2),%d0
bmi.s 1f
move.w %d0,%d0
clr.w %d1
.balignw 4,0x2048
2:
moveq #0xf,%d2
cmp.w %d1,%d2
bcs.s 4f
move.w (%a0),%d2
btst %d1,%d2
bls.s 4f
clr.l %d2
move.w (%a1),%d2
clr.l %d3
bset %d1,%d3
or.l %d3,%d2
move.w %d2,(%a1)
clr.l %d2
bset %d1,%d2
clr.l %d3
not.l %d2
move.w (%a0),%d3
and.l %d3,%d2
move.w %d2,(%a0)
4:
addq.w #1,%d1
dbf %d0,2b
1:
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl LEFT
LEFT:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w (%a0),%d0
move.w (%a1),%d1
bmi.s 1f
move.w %d1,%d1
clr.w %d2
.balignw 4,0x2048
2:
andi.l #0xffff,%d0
clr.l %d3
bset %d2,%d3
addq.w #1,%d2
not.l %d3
and.l %d3,%d0
dbf %d1,2b
1:
move.w %d0,(-6,%fp)
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
.globl ABOVE
ABOVE:
link.w %fp,#-8
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
clr.w %d0
moveq #7,%d1
clr.w %d2
.balignw 4,0x2048
2:
cmp.w (%a0),%d2
bcs.s 4f
addq.w #1,%d0
4:
addq.w #1,%d2
dbf %d1,2b
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl SUMS
SUMS:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
clr.w %d0
clr.l %d1
clr.l %d2
move.w (%a0),%d1
move.w (%a1),%d2
addq.l #1,%d2
cmp.l %d2,%d1
beq.s 1f
addq.w #1,%d0
1:
clr.l %d1
move.w (%a2),%d2
move.w (%a0),%d1
ext.l %d2
subq.l #1,%d2
cmp.l %d2,%d1
bgt.s 2f
addq.w #2,%d0
2:
clr.l %d1
clr.l %d2
move.w (%a1),%d1
move.w (%a0),%d2
add.l %d2,%d1
move.w (%a2),%d2
ext.l %d2
cmp.l %d2,%d1
ble.s 3f
addq.w #4,%d0
3:
move.w (%a2),%d1
clr.l %d2
ext.l %d1
move.w (%a0),%d2
subq.l #1,%d1
cmp.l %d2,%d1
bge.s 4f
addq.w #8,%d0
4:
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.globl WV_$RUN
WV_$RUN:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w #0x4d,(%a5)
move.w #0x58,(0x7ffe,%a5)
pea (.Lc0,%pc)
pea (%a5)
bsr.w PICK
addq.w #8,%sp
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc1,%pc)
pea (%a5)
bsr.w PICK
addq.w #8,%sp
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #0x1f,(-2,%fp)
clr.w (-4,%fp)
moveq #-0x16,%d0
and.w %d0,(-2,%fp)
move.w (-2,%fp),(-6,%fp)
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w #0x215,(-2,%fp)
pea (.Lc2,%pc)
pea (-4,%fp)
pea (-2,%fp)
bsr.w MOVE_MEMBERS
lea (0xc,%sp),%sp
move.w (-4,%fp),(-6,%fp)
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc3,%pc)
bsr.w ABOVE
addq.w #4,%sp
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc4,%pc)
bsr.w ABOVE
addq.w #4,%sp
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc5,%pc)
pea (.Lc6,%pc)
bsr.w LEFT
addq.w #8,%sp
andi.w #3,%d0
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc7,%pc)
move.l (%sp),-(%sp)
move.l (%sp),-(%sp)
bsr.w SUMS
lea (0xc,%sp),%sp
andi.w #5,%d0
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (.Lc8,%pc)
pea (.Lc9,%pc)
pea (.Lc10,%pc)
bsr.w SUMS
lea (0xc,%sp),%sp
andi.w #0xd,%d0
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0001
.Lc10:
.short 0x0005
.Lc9:
.short 0x0004
.Lc8:
.short 0x8000
.Lc7:
.short 0x7fff
.Lc6:
.short 0x1003
.Lc5:
.short 0xffff
.Lc4:
.short 0x9c40
.Lc3:
.short 0x0003
.Lc2:
.short 0x0007
.Lc1:
.short 0x4000
.balignw 4,0x2048
.section ".bss.moddata.WV","aw",@nobits
.balign 4
.Ldata:
.space 32768
