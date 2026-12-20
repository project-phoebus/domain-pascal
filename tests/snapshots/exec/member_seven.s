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
link.w %fp,#-0x18
movem.l %d2-%d7,-(%sp)
clr.l %d2
clr.l %d3
clr.l %d4
moveq #5,%d5
moveq #1,%d6
.balignw 4,0x2048
2:
move.w %d6,%d0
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
move.w #0x80,%d7
bra.s 4f
6:
move.w #-0x81,%d7
bra.s 4f
7:
moveq #-1,%d7
bra.s 4f
8:
move.w #-0x7fff,%d7
bra.s 4f
9:
move.w #0x180,%d7
bra.s 4f
10:
clr.w %d7
4:
move.l %d2,%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.l %d0,%d2
tst.b %d7
bpl.s 12f
addq.l #1,%d2
12:
move.l %d3,%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
subq.l #2,%sp
add.l %d1,%d0
move.w %d7,-(%sp)
move.l %d0,%d3
bsr.w MEMBER
addq.w #4,%sp
tst.b %d0
bpl.s 13f
addq.l #1,%d3
13:
addq.w #1,%d6
dbf %d5,2b
moveq #1,%d0
clr.w %d1
.balignw 4,0x2048
15:
move.l #-0x7f7f8000,%d5
tst.w %d1
bne.s 17f
ori.l #0x80,%d5
17:
move.l %d4,%d6
add.l %d6,%d6
move.l %d6,%d7
lsl.l #2,%d7
add.l %d7,%d6
move.l %d6,%d4
tst.b %d5
bpl.s 18f
addq.l #1,%d4
18:
addq.w #1,%d1
dbf %d0,15b
move.l %d2,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l %d3,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l %d4,(-0x10,%fp)
pea (-0x10,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x30,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
