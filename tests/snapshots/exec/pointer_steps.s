.text
.globl COPY
COPY:
link.w %fp,#-0xc
move.l %d2,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.w (0x10,%fp),%d2
movea.l %d0,%a0
movea.l %d1,%a1
move.w %d2,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d0
.balignw 4,0x2048
2:
move.l (%a0)+,(%a1)+
dbf %d0,2b
1:
move.l (-0x10,%fp),%d2
unlk %fp
rts
.globl CHARS
CHARS:
link.w %fp,#-0x10
movem.l %d2-%d3/%a2,-(%sp)
move.l (8,%fp),%d0
move.w (0xc,%fp),%d1
movea.l %d0,%a2
move.w %d1,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d2
.balignw 4,0x2048
2:
move.b (%a2)+,%d3
clr.w %d0
move.b %d3,%d0
ext.l %d0
move.l %d0,(-0x10,%fp)
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
addq.l #1,%a2
dbf %d2,2b
1:
movem.l (-0x1c,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl CLEAR
CLEAR:
link.w %fp,#-8
move.l (8,%fp),%d0
move.w (0xc,%fp),%d1
movea.l %d0,%a0
move.w %d1,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d0
.balignw 4,0x2048
2:
clr.l (%a0)+
dbf %d0,2b
1:
unlk %fp
rts
.globl SPARSE
SPARSE:
link.w %fp,#-0xc
movem.l %d2/%a2,-(%sp)
move.l (8,%fp),%d0
move.w (0xc,%fp),%d1
movea.l %d0,%a2
move.w %d1,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d2
.balignw 4,0x2048
2:
move.l (%a2),(-8,%fp)
addq.l #8,%a2
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
dbf %d2,2b
1:
movem.l (-0x14,%fp),%d2/%a2
unlk %fp
rts
.globl PS_$RUN
PS_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l #0xb,(%a5)
move.l #0x16,(4,%a5)
move.l #0x21,(8,%a5)
moveq #0x2c,%d0
move.l %d0,(0xc,%a5)
subq.l #2,%sp
move.w #3,-(%sp)
pea (0x10,%a5)
pea (%a5)
bsr.w COPY
lea (0xc,%sp),%sp
pea (0x10,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x14,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x18,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.b #0x68,(0x20,%a5)
move.b #0x2d,(0x21,%a5)
move.b #0x65,(0x22,%a5)
move.b #0x2d,(0x23,%a5)
subq.l #2,%sp
move.w #2,-(%sp)
pea (0x20,%a5)
bsr.w CHARS
addq.w #8,%sp
subq.l #2,%sp
move.w #2,-(%sp)
pea (0x10,%a5)
bsr.w CLEAR
addq.w #8,%sp
pea (0x10,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x14,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x18,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #2,-(%sp)
pea (4,%a5)
bsr.w SPARSE
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTER_STEPS","aw",@nobits
.balign 4
.Ldata:
.space 36
