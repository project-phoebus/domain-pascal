.text
.globl FILL
FILL:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w #0x270f,%d1
move.l (%a1),%d0
clr.w %d2
lea (%a0),%a1
.balignw 4,0x2048
2:
move.w %d2,%d3
ext.l %d3
move.l %d3,(0,%a1)
addq.w #1,%d2
addq.l #4,%a1
dbf %d1,2b
move.l %d0,(%a0)
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl SCAN
SCAN:
link.w %fp,#-8
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w #-1,(-4,%fp)
moveq #0xf,%d0
moveq #0xf,%d1
.balignw 4,0x2048
2:
move.w %d1,%d2
ext.l %d2
add.l %d2,%d2
lea (0,%a0,%d2.l),%a1
adda.l #0x9c42,%a1
cmpi.w #-1,(%a1)
beq.s 4f
move.w %d1,(-4,%fp)
4:
subq.w #1,%d1
dbf %d0,2b
subq.l #2,%sp
move.w (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl BIG_LOCAL_$FAR
BIG_LOCAL_$FAR:
link.w %fp,#-8
suba.l #0x9c64,%sp
movem.l %d2-%d3,-(%sp)
lea (8,%sp),%a0
move.l %a0,(-4,%fp)
move.w (8,%fp),%d0
moveq #0xf,%d1
clr.w %d2
.balignw 4,0x2048
2:
move.w %d2,%d3
movea.l (-4,%fp),%a0
ext.l %d3
add.l %d3,%d3
lea (0,%a0,%d3.l),%a1
adda.l #0x9c42,%a1
move.w #-1,(%a1)
addq.w #1,%d2
dbf %d1,2b
move.w %d0,%d1
movea.l (-4,%fp),%a0
ext.l %d1
add.l %d1,%d1
lea (0,%a0,%d1.l),%a1
adda.l #0x9c42,%a1
clr.w (%a1)
move.l (-4,%fp),-(%sp)
bsr.w SCAN
movea.l %fp,%a1
adda.l #-0x9c74,%a1
movem.l (%a1),%d2-%d3
unlk %fp
rts
POKE:
link.w %fp,#-4
movea.l (%fp),%a0
move.w (8,%fp),%d0
movea.l (-4,%a0),%a1
ext.l %d0
lsl.l #2,%d0
addi.l #0x3e8,(0,%a1,%d0.l)
unlk %fp
rts
.globl BIG_LOCAL_$RUN
BIG_LOCAL_$RUN:
link.w %fp,#-0xc
suba.l #0x9c40,%sp
move.l %d2,-(%sp)
lea (4,%sp),%a0
move.l %a0,(-4,%fp)
move.w (8,%fp),%d2
pea (.Lc0,%pc)
move.l (-4,%fp),-(%sp)
bsr.w FILL
addq.w #8,%sp
movea.l (-4,%fp),%a0
move.l (%a0),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-4,%fp),%a0
adda.l #0x9c3c,%a0
move.l (%a0),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,%d0
movea.l (-4,%fp),%a0
ext.l %d0
lsl.l #2,%d0
move.l (0,%a0,%d0.l),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-4,%fp),%a0
clr.l (%a0)
clr.l %d2
move.w #0x270f,%d0
movea.l (-4,%fp),%a0
lea (%a0),%a1
.balignw 4,0x2048
2:
add.l (0,%a1),%d2
addq.l #4,%a1
dbf %d0,2b
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x270e,-(%sp)
bsr.w POKE
addq.w #4,%sp
movea.l (-4,%fp),%a0
adda.l #0x9c38,%a0
move.l (%a0),-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l %fp,%a1
adda.l #-0x9c50,%a1
move.l (%a1),%d2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0007
.balignw 4,0x2048
