.text
.globl MEMBER
MEMBER:
link.w %fp,#-4
tst.b (9,%fp)
smi %d0
unlk %fp
rts
.globl MS_$RUN
MS_$RUN:
link.w %fp,#-0x14
movem.l %d2-%d4,-(%sp)
clr.l (-8,%fp)
clr.l (-0xc,%fp)
clr.l (-0x10,%fp)
moveq #5,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
subq.w #1,%d0
cmpi.w #6,%d0
bcc.s 4f
add.w %d0,%d0
move.w (11f,%pc,%d0.w),%d0
jmp (11f,%pc,%d0.w)
11:
.short 5f-11b
.short 6f-11b
.short 7f-11b
.short 8f-11b
.short 9f-11b
.short 10f-11b
5:
move.w #0x80,%d4
bra.s 4f
6:
move.w #-0x81,%d4
bra.s 4f
7:
moveq #-1,%d4
bra.s 4f
8:
move.w #-0x7fff,%d4
bra.s 4f
9:
move.w #0x180,%d4
bra.s 4f
10:
clr.w %d4
4:
move.l (-8,%fp),%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.l %d0,(-8,%fp)
tst.b %d4
bpl.s 12f
addq.l #1,(-8,%fp)
12:
move.l (-0xc,%fp),%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w %d4,-(%sp)
bsr.w MEMBER
addq.w #4,%sp
tst.b %d0
bpl.s 13f
addq.l #1,(-0xc,%fp)
13:
addq.w #1,%d3
dbf %d2,2b
moveq #1,%d0
clr.w %d1
.balignw 4,0x2048
15:
move.l #-0x7f7f8000,%d2
tst.w %d1
bne.s 17f
move.l %d2,%d3
ori.l #0x80,%d3
move.l %d3,%d2
17:
move.l (-0x10,%fp),%d3
add.l %d3,%d3
move.l %d3,%d4
lsl.l #2,%d4
add.l %d4,%d3
move.l %d3,(-0x10,%fp)
tst.b %d2
bpl.s 18f
addq.l #1,(-0x10,%fp)
18:
addq.w #1,%d1
dbf %d0,15b
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x20,%fp),%d2-%d4
unlk %fp
rts
.balignw 4,0x2048
