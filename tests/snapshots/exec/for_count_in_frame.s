.text
.globl LEAD
LEAD:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0x10,%fp),%a1
movea.l (0xc,%fp),%a2
movea.l (0x14,%fp),%a3
move.w (%a2),%d1
move.w (%a3),%d2
clr.b %d0
cmp.w %d2,%d1
bgt.s 10f
tst.w %d1
ble.s 10f
move.w %d1,%d3
subq.w #1,%d3
bmi.s 2f
move.w %d3,(-0xe,%fp)
moveq #1,%d3
.balignw 4,0x2048
3:
move.b (-1,%a0,%d3.w),%d4
move.b (-1,%a1,%d3.w),%d5
clr.w %d6
moveq #0x5f,%d7
move.b %d4,%d6
sub.w %d6,%d7
bcs.s 6f
lsr.w #3,%d7
lea (.Lc0,%pc),%a2
btst %d6,(0,%a2,%d7.w)
6:
ble.s 5f
addi.b #0x20,%d4
5:
clr.w %d6
moveq #0x5f,%d7
move.b %d5,%d6
sub.w %d6,%d7
bcs.s 8f
lsr.w #3,%d7
lea (.Lc1,%pc),%a2
btst %d6,(0,%a2,%d7.w)
8:
ble.s 7f
addi.b #0x20,%d5
7:
cmp.b %d5,%d4
bne.s 10f
addq.w #1,%d3
subq.w #1,(-0xe,%fp)
bcc.s 3b
2:
cmp.w %d2,%d1
bge.s 11f
cmpi.b #0x3a,(0,%a1,%d1.w)
bne.s 10f
11:
move.w %d1,%d0
movea.l (0x18,%fp),%a2
addq.w #1,%d0
move.w %d0,(%a2)
st %d0
10:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a3
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x07ff,0xfffe,0x0000,0x0000,0x0000,0x0000
.Lc1:
.short 0x07ff,0xfffe,0x0000,0x0000,0x0000,0x0000
.globl FCF_$RUN
FCF_$RUN:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
lea (.Lc2,%pc),%a0
lea (%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
lea (.Lc3,%pc),%a0
lea (0x10,%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
lea (.Lc4,%pc),%a0
lea (0x20,%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
clr.l %d2
clr.w (-0xa,%fp)
pea (-0xa,%fp)
pea (.Lc5,%pc)
pea (0x10,%a5)
pea (.Lc6,%pc)
pea (%a5)
bsr.w LEAD
lea (0x14,%sp),%sp
move.w (-0xa,%fp),%d1
tst.b %d0
bpl.s 1f
cmpi.w #5,%d1
bne.s 1f
addq.l #1,%d2
1:
clr.w (-0xa,%fp)
pea (-0xa,%fp)
pea (.Lc5,%pc)
pea (0x20,%a5)
pea (.Lc6,%pc)
pea (%a5)
bsr.w LEAD
lea (0x14,%sp),%sp
move.w (-0xa,%fp),%d1
tst.b %d0
bmi.s 2f
tst.w %d1
bne.s 2f
addi.l #0xa,%d2
2:
pea (-0xa,%fp)
pea (.Lc5,%pc)
pea (0x10,%a5)
pea (.Lc7,%pc)
pea (%a5)
bsr.w LEAD
lea (0x14,%sp),%sp
move.w (-0xa,%fp),%d1
tst.b %d0
bmi.s 3f
tst.w %d1
bne.s 3f
addi.l #0x64,%d2
3:
pea (-0xa,%fp)
pea (.Lc6,%pc)
pea (0x10,%a5)
pea (.Lc6,%pc)
pea (%a5)
bsr.w LEAD
lea (0x14,%sp),%sp
move.w (-0xa,%fp),%d1
tst.b %d0
bpl.s 4f
cmpi.w #5,%d1
bne.s 4f
pea (-0xa,%fp)
pea (.Lc6,%pc)
pea (0x10,%a5)
pea (.Lc8,%pc)
pea (%a5)
bsr.w LEAD
lea (0x14,%sp),%sp
tst.b %d0
bmi.s 4f
addi.l #0x3e8,%d2
4:
move.l %d2,%d0
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.Lc5:
.short 0x0006
.Lc8:
.short 0x0000
.Lc7:
.short 0x0003
.Lc6:
.short 0x0004
.balignw 4,0x2048
.Lc2:
.short 0x4162,0x4364,0x2020,0x2020,0x2020,0x2020,0x2020,0x2020
.Lc4:
.short 0x6162,0x6365,0x3a20,0x2020,0x2020,0x2020,0x2020,0x2020
.Lc3:
.short 0x6142,0x6344,0x3a78,0x2020,0x2020,0x2020,0x2020,0x2020
.balignw 4,0x2048
.section ".bss.moddata.FOR_COUNT_IN_FRAME","aw",@nobits
.balign 4
.Ldata:
.space 48
