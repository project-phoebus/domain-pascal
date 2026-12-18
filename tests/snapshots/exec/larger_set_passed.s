.text
.globl BITS
BITS:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a0
clr.l %d0
moveq #0xf,%d1
moveq #0xf,%d2
.balignw 4,0x2048
2:
move.l %d0,%d3
add.l %d3,%d3
move.l %d3,%d0
moveq #0xf,%d3
cmp.w %d2,%d3
bcs.s 4f
move.w (%a0),%d3
btst %d2,%d3
bls.s 4f
addq.l #1,%d0
4:
subq.w #1,%d2
dbf %d1,2b
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
.globl BY_VALUE
BY_VALUE:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.w (%a0),(-6,%fp)
andi.w #0x7fff,(-6,%fp)
pea (-6,%fp)
bsr.s BITS
unlk %fp
rts
.globl WORK
WORK:
link.w %fp,#-8
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
move.l (%a2),(-4,%fp)
pea (-2,%fp)
bsr.s BITS
addq.w #4,%sp
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (2,%a2)
bsr.w BITS
addq.w #4,%sp
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a3)
bsr.s BY_VALUE
addq.w #4,%sp
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a3)
bsr.w BITS
addq.w #4,%sp
move.l %d0,%d1
subq.l #1,%d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x10,%fp),%a2-%a3
unlk %fp
rts
.globl LS_$RUN
LS_$RUN:
link.w %fp,#-0xc
move.w #5,(-6,%fp)
move.l #0x18001,(-4,%fp)
move.l #-0x7ffdffdb,(-0xa,%fp)
pea (-6,%fp)
pea (-0xa,%fp)
bsr.w WORK
unlk %fp
rts
.balignw 4,0x2048
