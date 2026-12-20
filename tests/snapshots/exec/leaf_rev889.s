.text
SUM:
link.w %fp,#-8
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xe,%fp),%d2
move.l (0xa,%fp),%d0
move.w (8,%fp),%d1
move.w %d2,%d3
ext.l %d1
ext.l %d3
add.l %d0,%d1
add.l %d3,%d1
move.l %d1,%d0
move.l (-0x10,%fp),%d2
move.l (-0xc,%fp),%d3
unlk %fp
rts
PICK:
link.w %fp,#-0x14
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
move.l (%a0)+,(-0x10,%fp)
move.l (%a0),(-0xc,%fp)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
move.w (-0x12,%fp,%d1.l),%d0
unlk %fp
rts
IS_KIND:
link.w %fp,#-8
move.l %d2,-(%sp)
move.b (0xe,%fp),%d1
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
cmp.w (4,%a0),%d0
seq %d2
cmp.b %d1,%d2
sne %d2
move.b %d2,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
LAST_OF:
movea.l (4,%sp),%a0
bra.s 2f
.balignw 4,0x2048
1:
movea.l (%a0),%a0
2:
tst.l (%a0)
bne.s 1b
rts
ADD:
link.w %fp,#-4
move.l %d2,-(%sp)
movea.l (0xc,%fp),%a0
move.w (0xa,%fp),%d0
move.w (8,%fp),%d1
move.w %d1,%d2
add.w %d0,%d2
move.w %d2,(%a0)
move.l (-8,%fp),%d2
unlk %fp
rts
FACT:
link.w %fp,#-0xc
move.l %d2,-(%sp)
move.w (8,%fp),%d2
moveq #1,%d1
bra.s 2f
.balignw 4,0x2048
1:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d0,%d1
subq.w #1,%d2
2:
cmpi.w #1,%d2
bgt.s 1b
move.l %d1,%d0
move.l (-0x10,%fp),%d2
unlk %fp
rts
.globl LEAF_$RUN
LEAF_$RUN:
link.w %fp,#-0x20
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
lea (-0x10,%fp),%a0
move.l %a0,(-8,%fp)
move.w #5,(-4,%fp)
clr.l (-0x10,%fp)
move.w #7,(-0xc,%fp)
pea (-8,%fp)
bsr.w LAST_OF
addq.w #4,%sp
movea.l %a0,%a2
subq.l #2,%sp
move.w (4,%a2),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
move.w #1,-(%sp)
pea (1).w
move.w #-5,-(%sp)
bsr.w SUM
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w #5,-(%sp)
move.l #0x11170,-(%sp)
move.w #-5,-(%sp)
bsr.w SUM
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w #0xb,(-0x18,%fp)
move.w #0x16,(-0x16,%fp)
move.w #0x21,(-0x14,%fp)
move.w #0x2c,(-0x12,%fp)
subq.l #2,%sp
subq.l #2,%sp
move.w #3,-(%sp)
pea (-0x18,%fp)
bsr.w PICK
addq.w #8,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.l #2,%sp
move.l #0x70000,-(%sp)
pea (%a2)
bsr.w IS_KIND
addq.w #8,%sp
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.l #2,%sp
st -(%sp)
move.w #7,-(%sp)
pea (%a2)
bsr.w IS_KIND
addq.w #8,%sp
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (-0x1a,%fp)
move.l #0x70008,-(%sp)
bsr.w ADD
addq.l #6,%sp
move.w (-0x1a,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.l #2,%sp
move.w #5,-(%sp)
bsr.w FACT
addq.w #4,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-0x28,%fp),%a2
movea.l (-0x24,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LEAF_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
