.text
.globl PUT
PUT:
link.w %fp,#0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),(%a1)
unlk %fp
rts
.globl LARGE_STATICS_$RUN
LARGE_STATICS_$RUN:
link.w %fp,#-0x204
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
st (0x12,%a5)
move.w #7,(0x10,%a5)
moveq #5,%d0
move.l %d0,(4,%a5)
move.w #3,(.Ldata+0x202c).l
move.w (%a2),%d0
movea.l #.Ldata+36,%a0
lsl.w #2,%d0
move.l #0xf4240,(0,%a0,%d0.w)
move.w (%a2),%d0
ext.l %d0
lsl.l #4,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
lea (0,%a0,%d0.l),%a0
move.b #0x7a,(0x400f,%a0)
move.w (%a2),%d0
movea.l #.Ldata+120036,%a0
ext.l %d0
lsl.l #8,%d0
lsl.l #1,%d0
lea (0,%a0,%d0.l),%a1
move.l #0x30d40,(0x734c,%a1)
pea (.Lc0,%pc)
move.w (%a2),%d0
movea.l #.Ldata+120036,%a0
ext.l %d0
lsl.l #8,%d0
lsl.l #1,%d0
lea (0,%a0,%d0.l),%a1
pea (0x7350,%a1)
bsr.w PUT
addq.w #8,%sp
move.l #0x11d7,(.Ldata+0x4030).l
move.w (%a2),%d0
movea.l #.Ldata+120036,%a0
ext.l %d0
lsl.l #8,%d0
lsl.l #1,%d0
lea (0,%a0,%d0.l),%a1
moveq #0x7f,%d0
lea (0x7150,%a1),%a0
lea (-0x200,%fp),%a1
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
dbf %d0,1b
lea (-0x200,%fp),%a0
lea (.Ldata+0x1e234).l,%a1
moveq #0x7f,%d0
.balignw 4,0x2048
2:
move.l (%a0)+,(%a1)+
dbf %d0,2b
move.b (0x12,%a5),%d0
cmpi.w #7,(0x10,%a5)
seq %d1
and.b %d1,%d0
cmpi.l #5,(4,%a5)
seq %d1
and.b %d1,%d0
move.w (%a2),%d1
movea.l #.Ldata+36,%a0
ext.l %d1
lsl.l #4,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
lea (0,%a0,%d1.l),%a1
cmpi.b #0x7a,(0x400f,%a1)
seq %d2
and.b %d2,%d0
cmpi.w #3,(.Ldata+0x202c).l
seq %d1
and.b %d1,%d0
bpl.s 3f
move.w (%a2),%d0
movea.l #.Ldata+36,%a0
lsl.w #2,%d0
move.w (%a2),%d1
move.l (0,%a0,%d0.w),%d0
ext.l %d1
add.l (.Ldata+0x1e430).l,%d0
movea.l #.Ldata+120036,%a0
lsl.l #8,%d1
lsl.l #1,%d1
lea (0,%a0,%d1.l),%a0
add.l (0x7350,%a0),%d0
add.l (.Ldata+0x4030).l,%d0
bra.s 4f
3:
moveq #-1,%d0
4:
movem.l (-0x210,%fp),%d2/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x7530
.globl LARGE_STATICS_$SUM
LARGE_STATICS_$SUM:
link.w %fp,#-0xc
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
move.w %d1,%d2
ext.l %d2
add.l %d2,%d2
move.l %d2,%d3
lsl.l #2,%d3
add.l %d3,%d2
move.w %d1,%d3
addi.l #0x64,%d2
ext.l %d3
movea.l #.Ldata+120036,%a1
lsl.l #8,%d3
lsl.l #1,%d3
lea (0,%a1,%d3.l),%a1
move.l %d2,(0x7150,%a1)
addq.w #1,%d1
dbf %d0,2b
1:
clr.l %d1
move.w (%a0),%d0
subq.w #1,%d0
bmi.s 4f
move.w %d0,%d0
moveq #1,%d2
.balignw 4,0x2048
5:
move.w %d2,%d3
movea.l #.Ldata+120036,%a0
ext.l %d3
lsl.l #8,%d3
lsl.l #1,%d3
addq.w #1,%d2
lea (0,%a0,%d3.l),%a0
add.l (0x7150,%a0),%d1
dbf %d0,5b
4:
move.l (4,%a5),%d0
add.l %d0,%d0
move.l %d0,%d2
lsl.l #2,%d2
add.l %d2,%d0
add.l %d1,%d0
subi.l #0x32,%d0
movem.l (-0x18,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LARGE_STATICS","aw",@nobits
.balign 4
.Ldata:
.space 200756
