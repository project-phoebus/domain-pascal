.text
.globl CLAMP
CLAMP:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
moveq #0x19,%d0
cmp.w (%a0),%d0
bge.s 1f
move.w %d0,(%a0)
1:
moveq #-7,%d0
cmp.w (2,%a0),%d0
ble.s 2f
move.w %d0,(2,%a0)
2:
move.w #-0x63c0,%d0
cmp.w (4,%a0),%d0
bcc.s 3f
move.w %d0,(4,%a0)
3:
moveq #0xc,%d0
cmp.w (6,%a0),%d0
bls.s 4f
move.w %d0,(6,%a0)
4:
move.l #0x110000,%d0
cmp.l (8,%a0),%d0
bne.s 5f
move.l %d0,(0xc,%a0)
5:
clr.w %d0
move.b (0x10,%a0),%d0
cmpi.w #0xc8,%d0
bcs.s 6f
move.b #0xc8,(0x10,%a0)
6:
moveq #2,%d0
move.w (%a1),%d1
add.w %d1,%d1
cmp.w (0x10,%a0,%d1.w),%d0
bne.s 7f
move.w %d0,(0x12,%a0)
bra.s 8f
7:
move.w #5,(0x12,%a0)
8:
moveq #4,%d0
move.w (%a1),%d1
add.w %d1,%d1
cmp.w (0x10,%a0,%d1.w),%d0
bne.s 9f
move.w %d0,(0x14,%a0)
bra.s 10f
9:
move.w #3,(0x14,%a0)
10:
moveq #9,%d0
move.w (%a1),%d1
add.w %d1,%d1
cmp.w (0x12,%a0,%d1.w),%d0
beq.s 11f
move.w (%a1),%d1
add.w %d1,%d1
move.w %d0,(0x12,%a0,%d1.w)
addi.l #0,(0xc,%a0)
moveq #9,%d0
move.l %d0,(8,%a0)
11:
unlk %fp
rts
.globl CS_$RUN
CS_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w #0x12c,(%a5)
move.w #-0x12c,(2,%a5)
move.w #-0x218,(4,%a5)
move.w #3,(6,%a5)
move.l #0x110000,(8,%a5)
move.l #1,(0xc,%a5)
st (0x10,%a5)
move.w #2,(0x16,%a5)
move.w #7,(0x18,%a5)
pea (.Lc0,%pc)
pea (%a5)
bsr.w CLAMP
addq.w #8,%sp
pea (%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (2,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.l %d0
move.w (4,%a5),%d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (6,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0xc,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d0
move.b (0x10,%a5),%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x12,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x14,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x18,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (8,%a5)
jsr (EXEC_$LOG_L).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0003
.balignw 4,0x2048
.section ".bss.moddata.CS","aw",@nobits
.balign 4
.Ldata:
.space 28
