.text
BUMP:
link.w %fp,#-4
addq.w #1,(%a5)
unlk %fp
rts
.globl IF_$NEST
IF_$NEST:
link.w %fp,#-8
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d2
clr.w (%a5)
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d3
.balignw 4,0x2048
2:
move.w %d2,%d0
subq.w #1,%d0
bmi.s 4f
move.w %d0,%d4
.balignw 4,0x2048
5:
bsr.s BUMP
dbf %d4,5b
4:
dbf %d3,2b
1:
move.w (%a5),%d0
movem.l (-0x18,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl IF_$TWO_DEPTHS
IF_$TWO_DEPTHS:
link.w %fp,#-0xc
movem.l %d2-%d5/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d2
move.w (0xc,%fp),%d3
clr.w (%a5)
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d4
.balignw 4,0x2048
2:
move.w %d2,%d0
subq.w #1,%d0
bmi.s 4f
move.w %d0,%d5
.balignw 4,0x2048
5:
bsr.s BUMP
dbf %d5,5b
4:
dbf %d4,2b
1:
move.w %d3,%d0
subq.w #1,%d0
bmi.s 7f
move.w %d0,%d3
.balignw 4,0x2048
8:
move.w %d2,%d0
subq.w #1,%d0
bmi.s 10f
move.w %d0,%d4
.balignw 4,0x2048
11:
bsr.w BUMP
dbf %d4,11b
10:
dbf %d3,8b
7:
move.w (%a5),%d0
movem.l (-0x20,%fp),%d2-%d5/%a5
unlk %fp
rts
INNER:
link.w %fp,#-8
movem.l %d2/%a2,-(%sp)
movea.l (%fp),%a2
move.w (0xa,%a2),%d2
subq.w #1,%d2
bmi.s 1f
move.w #1,(-2,%a2)
.balignw 4,0x2048
2:
bsr.w BUMP
addq.w #1,(-2,%a2)
dbf %d2,2b
1:
movem.l (-0x10,%fp),%d2/%a2
unlk %fp
rts
.globl IF_$UPLEVEL
IF_$UPLEVEL:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
clr.w (%a5)
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d2
.balignw 4,0x2048
2:
bsr.w BUMP
bsr.s INNER
dbf %d2,2b
1:
move.w (%a5),%d0
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.globl IF_$SHIFT
IF_$SHIFT:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
moveq #6,%d1
moveq #1,%d2
lea (4,%a5),%a0
.balignw 4,0x2048
2:
move.w %d2,%d3
ext.l %d3
move.l %d3,(0,%a0)
addq.w #1,%d2
addq.l #4,%a0
dbf %d1,2b
moveq #6,%d1
sub.w %d0,%d1
bmi.s 4f
move.w %d1,%d2
move.w %d0,%d1
.balignw 4,0x2048
5:
move.w %d1,%d0
move.w %d1,%d3
ext.l %d0
lsl.w #2,%d3
lsl.l #2,%d0
move.l (4,%a5,%d3.w),(0,%a5,%d0.l)
addq.w #1,%d1
dbf %d2,5b
4:
clr.w %d0
moveq #3,%d1
lea (8,%a5),%a0
.balignw 4,0x2048
8:
move.w %d0,%d2
ext.l %d2
add.l %d2,%d2
move.l %d2,%d0
lsl.l #2,%d0
add.l %d0,%d2
add.l (0,%a0),%d2
addq.l #4,%a0
move.w %d2,%d0
dbf %d1,8b
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl IF_$SHIFT_NEG
IF_$SHIFT_NEG:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
moveq #8,%d1
moveq #-4,%d2
lea (-8,%a5),%a0
.balignw 4,0x2048
2:
move.w %d2,%d3
addq.w #7,%d3
move.w %d3,(0x28,%a0)
addq.w #1,%d2
addq.l #2,%a0
dbf %d1,2b
move.w %d0,%d1
move.w %d0,%d2
ext.l %d1
add.w %d2,%d2
add.l %d1,%d1
move.w (0x2a,%a5,%d2.w),(0x28,%a5,%d1.l)
move.w (0x28,%a5,%d1.l),%d0
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl IF_$FACTORS
IF_$FACTORS:
link.w %fp,#-0xc
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d1
moveq #0x26,%d2
move.w %d1,%d0
addq.w #1,%d0
move.w %d1,%d3
muls.w %d0,%d2
muls.w #0x118,%d3
subi.w #0x26,%d2
move.w %d1,%d0
subq.w #1,%d0
muls.w #0x114,%d0
move.w %d1,%d4
add.w %d0,%d3
muls.w #0x1e00,%d4
addi.w #0x114,%d3
divs.w #0x1e00,%d4
move.w %d2,%d0
move.w %d3,%d2
ext.l %d0
ext.l %d2
add.l %d2,%d0
move.w %d4,%d2
ext.l %d2
lsl.l #3,%d2
add.l %d2,%d0
moveq #7,%d2
and.w %d1,%d2
move.w %d4,%d1
muls.w #0,%d2
ext.l %d1
add.l %d2,%d0
add.l %d1,%d0
movem.l (-0x18,%fp),%d2-%d4
unlk %fp
rts
.globl IF_$ELEMS
IF_$ELEMS:
link.w %fp,#-8
movem.l %d2-%d4/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d1
moveq #7,%d0
clr.w %d2
movea.l %a5,%a0
movea.l %a5,%a1
lea (%a5),%a2
.balignw 4,0x2048
2:
move.w %d2,(0x32,%a2)
move.w %d2,%d3
add.w %d3,%d3
move.w %d3,%d4
lsl.w #2,%d4
add.w %d4,%d3
move.w %d3,(0x262,%a0)
moveq #0x64,%d3
muls.w %d2,%d3
move.w %d3,(0x4c2,%a1)
addq.w #1,%d2
lea (0x114,%a1),%a1
lea (0x4c,%a0),%a0
lea (0x46,%a2),%a2
dbf %d0,2b
moveq #0x46,%d0
moveq #7,%d2
muls.w %d1,%d0
and.w %d1,%d2
moveq #0x4c,%d3
move.w (0x32,%a5,%d0.l),%d0
mulu.w %d2,%d3
move.w %d1,%d2
lea (0,%a5,%d3.w),%a0
muls.w #0x114,%d2
add.w (0x262,%a0),%d0
lea (0,%a5,%d2.l),%a0
add.w (0x4c2,%a0),%d0
movem.l (-0x1c,%fp),%d2-%d4/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.INDEX_FORMS","aw",@nobits
.balign 4
.Ldata:
.space 3428
