.text
.globl PUT
PUT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.l %d0
movea.l (8,%fp),%a0
move.w (%a5),%d0
add.l %d0,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
lsl.l #6,%d1
add.l %d1,%d0
lea (0,%a5,%d0.l),%a1
move.l (%a0),(-0x102,%a1)
clr.l %d0
move.w (%a5),%d0
add.l %d0,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
lsl.l #3,%d1
add.l %d1,%d0
lea (0,%a5,%d0.l),%a1
move.l (%a0),(0x663a,%a1)
move.w (2,%a5),%d0
muls.w #0x106,%d0
lea (0,%a5,%d0.l),%a1
move.l (%a0),(-0x102,%a1)
move.w (%a5),%d0
mulu.w #0x520,%d0
lea (0,%a5,%d0.l),%a1
move.l (%a0),(0x7ef0,%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WIDE_INDEX_REV8_7_127","aw",@nobits
.balign 4
.Ldata:
.space 53488
