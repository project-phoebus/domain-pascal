.text
.globl SET_BITS
SET_BITS:
link.w %fp,#0
movea.l (8,%fp),%a0
bset #4,(3,%a0)
bset #7,(3,%a0)
bset #0,(2,%a0)
bset #7,(2,%a0)
unlk %fp
rts
.globl CLEAR_BITS
CLEAR_BITS:
link.w %fp,#0
movea.l (8,%fp),%a0
bclr #4,(3,%a0)
bclr #7,(3,%a0)
bclr #0,(2,%a0)
bclr #7,(2,%a0)
unlk %fp
rts
.globl ELEMENTS
ELEMENTS:
link.w %fp,#-0x10
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d2
move.b (0xc,%fp),%d1
moveq #3,%d3
lea (%fp),%a0
.balignw 4,0x2048
2:
moveq #-1,%d4
and.w %d2,%d4
move.w %d4,(-8,%a0)
addq.l #2,%a0
dbf %d3,2b
tst.b %d1
bpl.s 4f
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
ori.w #0x10,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
ori.w #0x80,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
bset #8,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
bset #15,(-8,%fp,%d1.l)
bra.s 5f
4:
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
andi.w #-0x11,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
andi.w #-0x81,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
bclr #8,(-8,%fp,%d1.l)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
bclr #15,(-8,%fp,%d1.l)
5:
move.w %d0,%d1
add.w %d1,%d1
move.w (-0xa,%fp,%d1.w),%d2
cmp.w (-8,%fp),%d2
sne %d2
move.w (-6,%fp,%d1.w),%d1
cmp.w (-8,%fp),%d1
sne %d1
or.b %d1,%d2
bpl.s 6f
moveq #-1,%d0
bra.s 7f
6:
move.w %d0,%d1
clr.l %d0
ext.l %d1
add.l %d1,%d1
move.w (-8,%fp,%d1.l),%d0
7:
movem.l (-0x1c,%fp),%d2-%d4
unlk %fp
rts
.globl WB_$RUN
WB_$RUN:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d2
move.w %d2,(-6,%fp)
moveq #-1,%d1
and.w %d2,%d1
move.w %d1,(-4,%fp)
move.w %d2,(-2,%fp)
move.l (-6,%fp),(%a5)
move.w %d2,(4,%a5)
move.w %d0,%d1
subq.w #1,%d1
cmpi.w #8,%d1
bcc.w 1f
add.w %d1,%d1
move.w (10f,%pc,%d1.w),%d1
jmp (10f,%pc,%d1.w)
10:
.short 2f-10b
.short 3f-10b
.short 4f-10b
.short 5f-10b
.short 6f-10b
.short 7f-10b
.short 8f-10b
.short 9f-10b
2:
pea (-6,%fp)
bsr.w SET_BITS
bra.s 18f
3:
pea (-6,%fp)
bsr.w CLEAR_BITS
18:
addq.w #4,%sp
bra.s 1f
4:
bset #4,(3,%a5)
bset #7,(3,%a5)
bset #0,(2,%a5)
bset #7,(2,%a5)
bra.s 19f
5:
bclr #4,(3,%a5)
bclr #7,(3,%a5)
bclr #0,(2,%a5)
bclr #7,(2,%a5)
19:
move.l (%a5),(-6,%fp)
move.w (4,%a5),(-2,%fp)
bra.s 1f
6:
subq.l #2,%sp
st -(%sp)
bra.s 20f
7:
subq.l #2,%sp
clr.w -(%sp)
20:
move.w %d2,-(%sp)
move.w #2,-(%sp)
bsr.w ELEMENTS
bra.s 17f
8:
tst.b (3,%a5)
bmi.s 21f
bra.s 14f
9:
tst.w (2,%a5)
bpl.s 14f
21:
moveq #1,%d0
bra.s 17f
14:
clr.l %d0
bra.s 17f
1:
cmp.w (-6,%fp),%d2
sne %d0
cmp.w (-2,%fp),%d2
sne %d1
or.b %d1,%d0
bpl.s 16f
moveq #-1,%d0
bra.s 17f
16:
clr.l %d0
move.w (-4,%fp),%d0
17:
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WB","aw",@nobits
.balign 4
.Ldata:
.space 8
