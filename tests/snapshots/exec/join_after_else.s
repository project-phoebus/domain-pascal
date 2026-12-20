.text
COUNT:
link.w %fp,#-0x10
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a0
clr.b %d0
moveq #7,%d1
move.l #0x200,%d2
.balignw 4,0x2048
2:
move.l %d2,%d3
lsl.l #2,%d3
lea (0,%a5,%d3.l),%a1
move.w (-0x800,%a1),%d3
btst #14,%d3
bne.s 5f
tst.w %d3
bpl.s 4f
5:
tst.b %d0
bmi.s 6f
st %d0
addq.l #1,(0x58,%a5)
6:
move.l %d2,%d3
subi.l #0x200,%d3
lsl.l #4,%d3
bpl.s 7f
addi.l #0xfff,%d3
7:
asr.l #8,%d3
asr.l #4,%d3
lsl.w #2,%d3
clr.l (0,%a0,%d3.w)
bra.s 8f
4:
clr.b %d0
8:
move.w (-0x800,%a1),%d3
btst #14,%d3
beq.s 9f
addq.l #1,(0x5c,%a5)
9:
addq.l #1,%d2
dbf %d1,2b
movem.l (-0x18,%fp),%d2-%d3
unlk %fp
rts
WAYS:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
movea.l (0xc,%fp),%a0
cmpi.w #3,%d0
beq.s 4f
move.w %d0,%d1
addq.w #1,%d1
4:
move.w %d1,(%a0)
cmpi.w #3,%d0
bne.s 3f
addq.w #1,(%a0)
3:
unlk %fp
rts
.globl JAE_$T
JAE_$T:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w #0x4000,(4,%a5)
move.w #0x4008,(8,%a5)
move.w #-0x8000,(0x10,%a5)
move.w #0x4000,(0x14,%a5)
pea (0x20,%a5)
bsr.w COUNT
addq.w #4,%sp
pea (0x58,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x5c,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-2,%fp)
move.l #0x30003,-(%sp)
bsr.s WAYS
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-2,%fp)
pea (7).w
bsr.w WAYS
addq.w #8,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.JOIN_AFTER_ELSE","aw",@progbits
.balign 4
.Ldata:
.space 96
