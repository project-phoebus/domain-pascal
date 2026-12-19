.text
FILL:
link.w %fp,#-0xc
movem.l %d2-%d7,-(%sp)
moveq #9,%d0
clr.w %d1
clr.l %d2
.balignw 4,0x2048
2:
moveq #7,%d3
moveq #1,%d4
lea (0,%a5,%d2.l),%a0
moveq #8,%d5
.balignw 4,0x2048
5:
moveq #0x64,%d6
move.w %d4,%d7
muls.w %d1,%d6
ext.l %d7
add.l %d7,%d6
move.l %d6,(-8,%a0,%d5.l)
move.w %d1,%d6
ext.l %d6
move.l %d6,(-4,%a0,%d5.l)
addq.w #1,%d4
addq.l #8,%d5
dbf %d3,5b
addq.w #1,%d1
addi.l #0x40,%d2
dbf %d0,2b
movem.l (-0x24,%fp),%d2-%d7
unlk %fp
rts
.globl ROWS
ROWS:
link.w %fp,#-0x10
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.s FILL
clr.l %d1
moveq #3,%d0
move.w %d2,%d3
ext.l %d3
moveq #8,%d2
lsl.l #6,%d3
lea (0,%a5,%d3.l),%a0
.balignw 4,0x2048
2:
add.l (-8,%a0,%d2.l),%d1
addq.l #8,%d2
dbf %d0,2b
moveq #0x1a,%d0
add.l %d1,%d0
movem.l (-0x1c,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl NEST
NEST:
link.w %fp,#-0x10
movem.l %d2-%d6/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
clr.l %d1
moveq #9,%d0
clr.l %d3
.balignw 4,0x2048
2:
moveq #8,%d4
sub.w %d2,%d4
bmi.s 4f
move.w %d4,%d5
move.w %d2,%d4
lea (0,%a5,%d3.l),%a0
.balignw 4,0x2048
5:
move.w %d4,%d6
ext.l %d6
addq.w #1,%d4
lsl.l #3,%d6
add.l (-4,%a0,%d6.l),%d1
dbf %d5,5b
4:
addi.l #0x40,%d3
dbf %d0,2b
moveq #4,%d0
moveq #0x40,%d2
.balignw 4,0x2048
8:
moveq #4,%d3
lea (0,%a5,%d2.l),%a0
moveq #8,%d4
.balignw 4,0x2048
11:
add.l (-4,%a0,%d4.l),%d1
addq.l #8,%d4
dbf %d3,11b
addi.l #0x40,%d2
dbf %d0,8b
moveq #0x32,%d0
add.l %d1,%d0
movem.l (-0x28,%fp),%d2-%d6/%a5
unlk %fp
rts
INNER:
link.w %fp,#-8
movem.l %d2-%d4,-(%sp)
movea.l (%fp),%a0
moveq #3,%d0
moveq #1,%d1
moveq #4,%d2
.balignw 4,0x2048
2:
move.w %d1,%d3
ext.l %d3
add.l %d3,%d3
move.l %d3,%d4
lsl.l #2,%d4
add.l %d4,%d3
move.w (8,%a0),%d4
ext.l %d4
add.l %d4,%d3
move.l %d3,(-0x14,%a0,%d2.l)
addq.w #1,%d1
addq.l #4,%d2
dbf %d0,2b
moveq #3,%d0
moveq #4,%d1
.balignw 4,0x2048
5:
move.l (-0x14,%a0,%d1.l),%d2
add.l %d2,(-0x14,%a0)
addq.l #4,%d1
dbf %d0,5b
movem.l (-0x14,%fp),%d2-%d4
unlk %fp
rts
.globl ENCL
ENCL:
link.w %fp,#-0x18
moveq #-0xa,%d0
move.l %d0,(-0x14,%fp)
bsr.s INNER
move.l (-0x14,%fp),%d0
unlk %fp
rts
.globl LIST
LIST:
link.w %fp,#-0x14
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
moveq #3,%d1
movea.l %a5,%a0
moveq #1,%d2
lea (0x14,%a0),%a0
.balignw 4,0x2048
2:
move.w %d2,%d3
ext.l %d3
move.l %d3,(0x270,%a0)
move.w %d2,%d3
ext.l %d3
add.l %d3,%d3
move.l %d3,%d4
lsl.l #2,%d4
add.l %d4,%d3
move.l %d3,(0x274,%a0)
moveq #0x64,%d3
muls.w %d2,%d3
move.l %d3,(0x278,%a0)
move.w %d2,%d3
muls.w #0x3e8,%d3
move.l %d3,(0x27c,%a0)
cmp.w %d0,%d2
bge.s 4f
lea (0x280,%a0),%a1
move.l %a1,(0x26c,%a0)
bra.s 5f
4:
clr.l (0x26c,%a0)
5:
addq.w #1,%d2
lea (0x14,%a0),%a0
dbf %d1,2b
lea (0x280,%a5),%a0
clr.l %d0
moveq #2,%d1
moveq #4,%d2
.balignw 4,0x2048
7:
add.l (0,%a0,%d2.l),%d0
movea.l (%a0),%a0
addq.l #4,%d2
dbf %d1,7b
addi.l #0x2b1,%d0
movem.l (-0x24,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl DOWN
DOWN:
link.w %fp,#-0x10
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
clr.l %d1
moveq #3,%d0
move.w %d2,%d3
ext.l %d3
moveq #0x40,%d2
lsl.l #6,%d3
lea (0,%a5,%d3.l),%a0
.balignw 4,0x2048
2:
move.l %d1,%d3
add.l (-8,%a0,%d2.l),%d3
subq.l #8,%d2
move.l %d3,%d1
dbf %d0,2b
moveq #0xa,%d0
add.l %d1,%d0
movem.l (-0x1c,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl BIG
BIG:
link.w %fp,#-0x10
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l %a5,%a0
move.w #0x12b,%d0
lea (0x96,%a0),%a0
.balignw 4,0x2048
2:
move.w #2,(0x2ce,%a0)
lea (0x96,%a0),%a0
dbf %d0,2b
clr.l %d0
movea.l %a5,%a0
move.w #0x12b,%d1
lea (0x96,%a0),%a0
.balignw 4,0x2048
5:
move.w (0x2ce,%a0),%d2
lea (0x96,%a0),%a0
ext.l %d2
add.l %d2,%d0
dbf %d1,5b
movem.l (-0x18,%fp),%d2/%a5
unlk %fp
rts
.globl EMPTY
EMPTY:
link.w %fp,#-0x10
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
moveq #7,%d0
move.w %d2,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d1
move.w %d2,%d3
ext.l %d3
moveq #8,%d2
lsl.l #6,%d3
lea (0,%a5,%d3.l),%a0
.balignw 4,0x2048
2:
add.l (-8,%a0,%d2.l),%d0
addq.l #8,%d2
dbf %d1,2b
1:
movem.l (-0x1c,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl CHANGED
CHANGED:
link.w %fp,#-0x10
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
clr.l %d1
moveq #1,%d0
moveq #8,%d3
.balignw 4,0x2048
2:
move.w %d2,%d4
ext.l %d4
lsl.l #6,%d4
subq.w #1,%d2
lea (0,%a5,%d4.l),%a0
add.l (-8,%a0,%d3.l),%d1
addq.l #8,%d3
dbf %d0,2b
moveq #0x75,%d0
add.l %d1,%d0
movem.l (-0x20,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SCALED_INDEX_T","aw",@nobits
.balign 4
.Ldata:
.space 45720
