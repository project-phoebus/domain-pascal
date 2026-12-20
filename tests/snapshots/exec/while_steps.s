.text
LAST:
link.w %fp,#-0x10
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
moveq #1,%d2
clr.l (-0xc,%fp)
lea (4,%a0),%a1
bra.s 2f
.balignw 4,0x2048
1:
move.l (-4,%a1),%d1
add.l %d1,(-0xc,%fp)
subq.w #1,%d0
addq.w #1,%d2
addq.l #4,%a1
2:
tst.w %d0
bgt.s 1b
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0x10,%fp)
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
move.l (-0x14,%fp),%d2
unlk %fp
rts
FIRST:
link.w %fp,#-0x10
movem.l %d2-%d4/%a2,-(%sp)
movea.l (8,%fp),%a2
move.w (0xc,%fp),%d0
clr.w %d2
clr.l %d3
lea (%a2),%a0
.balignw 4,0x2048
1:
addq.w #1,%d2
addq.l #4,%a0
cmp.w %d0,%d2
bgt.s 2f
cmpi.l #3,(-4,%a0)
beq.s 1b
move.l (-4,%a0),%d1
add.l %d1,%d1
move.l %d1,%d4
lsl.l #2,%d4
add.l %d4,%d1
add.l %d1,%d3
cmpi.l #0x19,%d3
ble.s 1b
move.w %d2,%d4
move.l %d3,%d0
ext.l %d4
lsl.l #2,%d4
add.l (-4,%a2,%d4.l),%d0
subq.l #4,%d0
move.l %d0,(-0x10,%fp)
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d2,%d0
lsl.w #2,%d0
move.l (0,%a2,%d0.w),%d3
add.l (-4,%a2,%d4.l),%d3
2:
move.l %d3,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x20,%fp),%d2-%d4/%a2
unlk %fp
rts
DOWN:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
clr.l %d2
move.w %d0,%d1
move.w %d1,%d0
ext.l %d0
lsl.l #2,%d0
lea (0,%a0,%d0.l),%a0
bra.s 2f
.balignw 4,0x2048
1:
move.l %d2,%d0
add.l %d0,%d0
move.l %d0,%d3
lsl.l #2,%d3
add.l %d3,%d0
subq.w #1,%d1
add.l (-4,%a0),%d0
subq.l #4,%a0
move.l %d0,%d2
2:
tst.w %d1
bgt.s 1b
move.l %d2,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
TWOS:
link.w %fp,#-8
movem.l %d2-%d3/%a2-%a3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a2
moveq #1,%d0
clr.w %d1
lea (4,%a0),%a1
lea (4,%a2),%a3
bra.s 2f
.balignw 4,0x2048
1:
move.w %d0,%d2
move.l (-4,%a1),%d3
lsl.w #2,%d2
add.l (0,%a0,%d2.w),%d3
move.l %d3,(-4,%a3)
addq.w #2,%d0
addq.l #8,%a3
addq.l #8,%a1
addq.w #1,%d1
move.w %d1,%d2
ext.l %d2
move.l %d2,%d3
neg.l %d2
lsl.l #3,%d3
add.l %d3,%d2
move.w %d0,%d3
lsl.w #2,%d3
move.l %d2,(0,%a2,%d3.w)
2:
move.w %d0,%d2
ext.l %d2
lsl.l #2,%d2
cmpi.l #5,(-4,%a0,%d2.l)
blt.s 1b
pea (%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x14,%a2)
jsr (EXEC_$LOG_L).l
movem.l (-0x18,%fp),%d2-%d3/%a2-%a3
unlk %fp
rts
BYTES:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
clr.w %d2
.balignw 4,0x2048
1:
move.b (0x40,%a5,%d2.w),%d3
addq.w #1,%d2
cmpi.b #0x68,%d3
bne.s 1b
clr.w %d0
move.b %d3,%d0
move.w %d0,(-0xa,%fp)
pea (-0xa,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w %d2,(-6,%fp)
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
RECS:
link.w %fp,#-0x10
movem.l %d2-%d3,-(%sp)
moveq #2,%d0
clr.l %d2
lea (0x20,%a5),%a0
bra.s 2f
.balignw 4,0x2048
1:
lea (%a0),%a1
move.l (0x48,%a1),%d1
add.l %d1,%d1
move.l %d1,%d3
lsl.l #2,%d3
add.l %d3,%d1
add.l %d2,%d1
add.l (0x4c,%a1),%d1
move.l %d1,%d2
move.w %d0,(0x56,%a1)
addq.w #1,%d0
lea (0x10,%a0),%a0
2:
move.w %d0,%d1
ext.l %d1
lsl.l #4,%d1
tst.w (0x50,%a5,%d1.l)
bne.s 1b
move.l %d2,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x96,%a5)
jsr (EXEC_$LOG_W).l
movem.l (-0x18,%fp),%d2-%d3
unlk %fp
rts
MOVING:
link.w %fp,#-0xc
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
moveq #1,%d0
clr.l %d2
bra.s 2f
.balignw 4,0x2048
1:
move.w %d0,%d1
ext.l %d1
lsl.l #2,%d1
addq.w #1,%d0
add.l (-4,%a0,%d1.l),%d2
lea (0x20,%a5),%a0
2:
cmpi.w #4,%d0
blt.s 1b
move.l (0x24,%a5),%d0
addq.l #1,%d0
add.l (0x28,%a5),%d0
cmp.l %d0,%d2
bne.s 4f
pea (.Lc0,%pc)
bra.s 6f
4:
move.l %d2,(-0xc,%fp)
pea (-0xc,%fp)
6:
jsr (EXEC_$LOG_L).l
move.l (-0x10,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0003
FIND:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.l (0xc,%fp),%d0
moveq #1,%d1
lea (4,%a0),%a1
.balignw 4,0x2048
1:
cmp.l (-4,%a1),%d0
bne.s 2f
move.w %d1,%d0
bra.s 3f
2:
addq.w #1,%d1
addq.l #4,%a1
bra.s 1b
3:
unlk %fp
rts
NESTED:
link.w %fp,#-0xc
movem.l %d2-%d3/%a2-%a3,-(%sp)
moveq #1,%d1
clr.l %d2
lea (4,%a5),%a1
lea (4,%a5),%a2
bra.s 2f
.balignw 4,0x2048
1:
moveq #1,%d3
lea (4,%a5),%a3
bra.s 5f
.balignw 4,0x2048
4:
move.l (-4,%a3),-(%sp)
move.l (-4,%a1),-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
add.l %d0,%d2
cmpi.w #3,%d3
bne.s 7f
move.l %d2,%d0
add.l (0x1c,%a2),%d0
sub.l (0x1c,%a2),%d0
move.l %d0,%d2
7:
addq.w #1,%d3
addq.l #4,%a3
5:
cmpi.w #3,%d3
ble.s 4b
addi.l #0xa,%d2
addq.w #1,%d1
addq.l #4,%a2
addq.l #4,%a1
2:
cmpi.w #3,%d1
ble.s 1b
move.l %d2,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x1c,%fp),%d2-%d3/%a2-%a3
unlk %fp
rts
.globl WS_$T
WS_$T:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #7,%d0
moveq #1,%d1
lea (4,%a5),%a0
lea (4,%a5),%a1
.balignw 4,0x2048
2:
move.w %d1,%d2
ext.l %d2
move.l %d2,(-4,%a0)
moveq #0x64,%d2
muls.w %d1,%d2
move.l %d2,(0x1c,%a1)
moveq #0x61,%d2
add.b %d1,%d2
subq.b #1,%d2
move.b %d2,(0x3f,%a5,%d1.w)
addq.w #1,%d1
addq.l #4,%a1
addq.l #4,%a0
dbf %d0,2b
moveq #7,%d0
clr.w %d1
lea (%a5),%a0
.balignw 4,0x2048
5:
move.w %d1,%d2
ext.l %d2
move.l %d2,(0x48,%a0)
move.w %d1,%d2
ext.l %d2
move.l %d2,%d3
lsl.l #2,%d3
add.l %d3,%d2
move.l %d2,(0x4c,%a0)
moveq #6,%d2
sub.w %d1,%d2
move.w %d2,(0x50,%a0)
clr.w (0x56,%a0)
addq.w #1,%d1
lea (0x10,%a0),%a0
dbf %d0,5b
subq.l #2,%sp
move.w (8,%fp),-(%sp)
pea (%a5)
bsr.w LAST
addq.w #8,%sp
subq.l #2,%sp
move.w (8,%fp),-(%sp)
pea (%a5)
bsr.w FIRST
addq.w #8,%sp
subq.l #2,%sp
move.w (8,%fp),-(%sp)
pea (%a5)
bsr.w DOWN
addq.w #8,%sp
pea (0x20,%a5)
pea (%a5)
bsr.w TWOS
addq.w #8,%sp
bsr.w BYTES
bsr.w RECS
move.l #0xc8,(0x24,%a5)
move.l #0x12c,(0x28,%a5)
pea (%a5)
bsr.w MOVING
addq.w #4,%sp
pea (7).w
pea (%a5)
bsr.w FIND
addq.w #8,%sp
move.w %d0,(-6,%fp)
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
bsr.w NESTED
pea (4).w
pea (%a5)
bsr.w FIND
addq.w #8,%sp
move.w %d0,(-6,%fp)
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WHILE_STEPS","aw",@nobits
.balign 4
.Ldata:
.space 200
