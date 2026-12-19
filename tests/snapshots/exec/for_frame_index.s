.text
TICK:
link.w %fp,#-4
move.w (8,%fp),%d0
ext.l %d0
add.l (%a5),%d0
move.l %d0,(%a5)
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-0x18
movem.l %d2-%d7/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d3
move.w (0xc,%fp),%d2
move.w (0xe,%fp),%d1
move.w (0x10,%fp),%d0
clr.l (-0x18,%fp)
move.w %d3,(-0xa,%fp)
move.w %d2,(-0xc,%fp)
move.w %d1,%d2
move.w %d0,%d3
move.w (0x12,%fp),%d4
move.w (0x14,%fp),%d5
move.w (8,%fp),%d6
add.w (0x16,%fp),%d5
subq.w #3,%d6
bmi.s 1f
move.w #2,(-6,%fp)
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w (-6,%fp),-(%sp)
bsr.s TICK
addq.w #4,%sp
moveq #1,%d7
.balignw 4,0x2048
5:
subq.l #2,%sp
clr.w -(%sp)
bsr.s TICK
addq.w #4,%sp
move.w (-0xc,%fp),%d0
add.w %d0,(-0xa,%fp)
add.w %d2,(-0xc,%fp)
add.w %d3,%d2
add.w %d4,%d3
add.w %d5,%d4
add.w (-0xa,%fp),%d5
dbf %d7,5b
move.w (-0xa,%fp),%d0
move.w (-0xc,%fp),%d1
ext.l %d0
ext.l %d1
add.l (-0x18,%fp),%d0
add.l %d1,%d0
move.w %d2,%d1
ext.l %d1
add.l %d1,%d0
move.w %d3,%d1
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.l %d0,(-0x18,%fp)
addq.w #1,(-6,%fp)
dbf %d6,2b
1:
move.l (-0x18,%fp),%d0
movem.l (-0x34,%fp),%d2-%d7/%a5
unlk %fp
rts
.globl PICK
PICK:
link.w %fp,#-8
movem.l %d2-%d3/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
movea.l (0x1a,%fp),%a2
clr.l (%a2)
move.w %d0,%d1
subq.w #3,%d1
bmi.s 1f
move.w %d1,%d2
moveq #2,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
subq.w #2,%d0
cmpi.w #4,%d0
bcc.s 4f
add.w %d0,%d0
move.w (9f,%pc,%d0.w),%d0
jmp (9f,%pc,%d0.w)
9:
.short 5f-9b
.short 6f-9b
.short 7f-9b
.short 8f-9b
5:
movea.l (0xa,%fp),%a0
bra.s 10f
6:
movea.l (0xe,%fp),%a0
bra.s 10f
7:
movea.l (0x12,%fp),%a0
bra.s 10f
8:
movea.l (0x16,%fp),%a0
10:
lea (%a0),%a3
4:
subq.l #2,%sp
clr.w -(%sp)
bsr.w TICK
addq.w #4,%sp
subq.l #2,%sp
move.w #0x64,-(%sp)
move.l (%a2),-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
add.l (%a3),%d0
add.l (0xc,%a3),%d0
move.l %d0,(%a2)
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0x1c,%fp),%d2-%d3/%a2-%a3/%a5
unlk %fp
rts
.globl FF_$RUN
FF_$RUN:
link.w %fp,#-0x4c
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #3,%d0
moveq #1,%d1
lea (0x10,%fp),%a0
.balignw 4,0x2048
2:
moveq #0x16,%d2
muls.w %d1,%d2
subi.l #0xb,%d2
move.l %d2,(-0x50,%a0)
move.w %d1,%d2
ext.l %d2
subq.l #1,%d2
move.l %d2,(-0x44,%a0)
addq.w #1,%d1
lea (0x10,%a0),%a0
dbf %d0,2b
move.l #0x60007,-(%sp)
move.l #0x40005,-(%sp)
move.l #0x20003,-(%sp)
move.l #0x20001,-(%sp)
bsr.w SUM
lea (0x10,%sp),%sp
move.l %d0,(-0x4c,%fp)
pea (-0x4c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #0x60007,-(%sp)
move.l #0x40005,-(%sp)
move.l #0x20003,-(%sp)
move.l #0x30001,-(%sp)
bsr.w SUM
lea (0x10,%sp),%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (%a5)
move.l #0x60007,-(%sp)
move.l #0x40005,-(%sp)
move.l #0x20003,-(%sp)
move.l #0x60001,-(%sp)
bsr.w SUM
lea (0x10,%sp),%sp
move.l %d0,(-0x4c,%fp)
pea (-0x4c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
pea (-0x48,%fp)
pea (-0x10,%fp)
pea (-0x20,%fp)
pea (-0x30,%fp)
pea (-0x40,%fp)
move.w #6,-(%sp)
bsr.w PICK
lea (0x18,%sp),%sp
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
pea (-0x48,%fp)
pea (-0x10,%fp)
pea (-0x20,%fp)
pea (-0x30,%fp)
pea (-0x40,%fp)
move.w #2,-(%sp)
bsr.w PICK
lea (0x18,%sp),%sp
pea (-0x48,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x54,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.FF","aw",@progbits
.balign 4
.Ldata:
.space 4
