.text
.globl COPY_CHANGE
COPY_CHANGE:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
moveq #0x11,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
unlk %fp
rts
.globl COPY_WORDS
COPY_WORDS:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
moveq #0xb,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
unlk %fp
rts
.globl FILL
FILL:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
moveq #0x3f,%d0
clr.w %d1
.balignw 4,0x2048
2:
move.b %d1,(0,%a5,%d1.w)
addq.w #1,%d1
dbf %d0,2b
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl MOVED
MOVED:
link.w %fp,#-8
movem.l %d2-%d7/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d1
move.w (0xa,%fp),%d2
move.w (0xc,%fp),%d3
clr.w %d0
move.w %d2,%d4
move.b (-1,%a5,%d2.w),%d0
ext.l %d4
ext.l %d0
move.l %d4,%d5
subq.l #1,%d5
cmp.l %d5,%d0
bne.s 1f
move.w %d2,%d0
clr.w %d5
add.w %d3,%d0
move.b (0,%a5,%d0.w),%d5
move.w %d3,%d0
ext.l %d5
ext.l %d0
add.l %d4,%d0
cmp.l %d0,%d5
seq %d0
bra.s 2f
1:
clr.b %d0
2:
move.w %d3,%d4
subq.w #1,%d4
bmi.s 3f
move.w %d4,%d3
clr.w %d4
.balignw 4,0x2048
4:
move.w %d2,%d5
clr.w %d6
add.w %d4,%d5
move.b (0,%a5,%d5.w),%d6
move.w %d1,%d5
ext.l %d6
ext.l %d5
move.w %d4,%d7
ext.l %d7
add.l %d7,%d5
cmp.l %d5,%d6
beq.s 6f
clr.b %d0
6:
addq.w #1,%d4
dbf %d3,4b
3:
movem.l (-0x24,%fp),%d2-%d7/%a5
unlk %fp
rts
.globl BAC_$RUN
BAC_$RUN:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l %d2
bsr.w FILL
pea (0x1f,%a5)
pea (3,%a5)
bsr.w COPY_CHANGE
addq.w #8,%sp
subq.l #2,%sp
move.l #0x1f0012,-(%sp)
move.w #3,-(%sp)
bsr.w MOVED
addq.w #8,%sp
tst.b %d0
bpl.s 1f
addq.l #1,%d2
1:
bsr.w FILL
pea (0x21,%a5)
pea (2,%a5)
bsr.w COPY_CHANGE
addq.w #8,%sp
subq.l #2,%sp
move.l #0x210012,-(%sp)
move.w #2,-(%sp)
bsr.w MOVED
addq.w #8,%sp
tst.b %d0
bpl.s 2f
addi.l #0xa,%d2
2:
bsr.w FILL
pea (0x28,%a5)
pea (5,%a5)
bsr.w COPY_WORDS
addq.w #8,%sp
subq.l #2,%sp
move.l #0x28000c,-(%sp)
move.w #5,-(%sp)
bsr.w MOVED
addq.w #8,%sp
tst.b %d0
bpl.s 3f
addi.l #0x64,%d2
3:
bsr.w FILL
pea (0x14,%a5)
pea (4,%a5)
bsr.w COPY_WORDS
addq.w #8,%sp
subq.l #2,%sp
move.l #0x14000c,-(%sp)
move.w #4,-(%sp)
bsr.w MOVED
addq.w #8,%sp
tst.b %d0
bpl.s 4f
addi.l #0x3e8,%d2
4:
move.l %d2,%d0
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BYTE_ALIGNED_COPY","aw",@nobits
.balign 4
.Ldata:
.space 64
