.text
SETUP:
move.l #1,(8,%a5)
moveq #2,%d0
move.l %d0,(0xc,%a5)
lea (0x14,%a5),%a0
move.l %a0,(0x10,%a5)
move.l #3,(0x14,%a5)
moveq #4,%d0
move.l %d0,(0x18,%a5)
lea (0x20,%a5),%a0
move.l %a0,(0x1c,%a5)
move.l #5,(0x20,%a5)
move.l #6,(0x24,%a5)
move.l #0,(0x28,%a5)
lea (8,%a5),%a0
move.l %a0,(%a5)
lea (0x14,%a5),%a0
move.l %a0,(4,%a5)
rts
JOIN:
link.w %fp,#-8
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.l (0xc,%fp),%d1
move.l (8,%fp),%d0
move.l %d0,%d2
move.l %d0,%d3
lsl.l #3,%d2
lsl.l #1,%d3
add.l %d3,%d2
add.l %d1,%d2
move.l %d2,%d0
move.l (-0x10,%fp),%d2
move.l (-0xc,%fp),%d3
unlk %fp
rts
PUT:
move.l (0x10,%sp),%d0
move.l (0xc,%sp),%d1
movea.l (8,%sp),%a0
movea.l (4,%sp),%a1
move.l %a0,(%a1)
move.l %d1,(%a0)
movea.l (%a1),%a0
move.l %d0,(4,%a0)
rts
.globl HPR_$TWICE
HPR_$TWICE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (%a0),-(%sp)
bsr.s JOIN
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl HPR_$STEP
HPR_$STEP:
link.w %fp,#-0xc
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a2
move.l (4,%a2),-(%sp)
move.l (%a2),-(%sp)
bsr.w JOIN
addq.w #8,%sp
move.l %d0,(-8,%fp)
movea.l (8,%a2),%a2
move.l (%a2),-(%sp)
move.l %d0,-(%sp)
bsr.w JOIN
movea.l (-0x14,%fp),%a2
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl HPR_$OVER
HPR_$OVER:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
move.l (%a0),(-4,%fp)
move.l (8,%a0),(%a5)
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (-4,%fp),-(%sp)
bsr.w JOIN
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl HPR_$SWAP
HPR_$SWAP:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
move.l (4,%a5),(%a5)
move.l %a0,(4,%a5)
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (%a0),-(%sp)
bsr.w JOIN
addq.w #8,%sp
move.l %d0,(-8,%fp)
movea.l (4,%a5),%a0
move.l (4,%a0),-(%sp)
move.l (%a0),-(%sp)
move.l %d0,-(%sp)
bsr.w JOIN
addq.w #8,%sp
move.l %d0,-(%sp)
bsr.w JOIN
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl HPR_$BRANCH
HPR_$BRANCH:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w SETUP
movea.l (%a5),%a0
move.l (%a0),(-4,%fp)
tst.w %d2
beq.s 1f
move.l (4,%a5),(%a5)
movea.l (%a5),%a0
move.l (%a0),(-4,%fp)
1:
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (-4,%fp),-(%sp)
bsr.w JOIN
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl HPR_$COPY
HPR_$COPY:
link.w %fp,#-0x18
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
movea.l %a0,%a1
lea (-0x10,%fp),%a0
move.l (%a1)+,(%a0)+
move.l (%a1)+,(%a0)+
move.l (%a1),(%a0)
move.l (-0xc,%fp),-(%sp)
movea.l (%a5),%a0
move.l (%a0),-(%sp)
bsr.w JOIN
addq.w #8,%sp
move.l %d0,(-0x14,%fp)
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (%a0),-(%sp)
pea (-0x10,%fp)
pea (4,%a5)
bsr.w PUT
lea (0x10,%sp),%sp
move.l (-0xc,%fp),-(%sp)
movea.l (4,%a5),%a0
move.l (%a0),-(%sp)
move.l (-0x14,%fp),-(%sp)
bsr.w JOIN
addq.w #8,%sp
move.l %d0,-(%sp)
bsr.w JOIN
movea.l (-0x1c,%fp),%a5
unlk %fp
rts
.globl HPR_$SUM
HPR_$SUM:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
clr.l %d0
movea.l (%a5),%a0
bra.s 2f
.balignw 4,0x2048
1:
add.l (%a0),%d0
movea.l (8,%a0),%a0
2:
cmpa.w #0,%a0
bne.s 1b
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.HELD_POINTER_REV889","aw",@nobits
.balign 4
.Ldata:
.space 44
