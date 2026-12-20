.text
.globl WE_$SUM
WE_$SUM:
link.w %fp,#-0xc
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xa,%fp),%d2
move.w (8,%fp),%d0
clr.l %d1
move.l %d2,%d3
ble.s 3f
.balignw 4,0x2048
1:
add.l %d3,%d1
move.w %d0,%d2
ext.l %d2
cmp.l %d2,%d3
beq.s 3f
subq.l #1,%d3
2:
tst.l %d3
bgt.s 1b
3:
move.l %d1,%d0
move.l (-0x18,%fp),%d2
move.l (-0x14,%fp),%d3
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl WE_$NEST
WE_$NEST:
link.w %fp,#-0x10
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d2
move.l (8,%fp),%d0
clr.l %d1
move.l %d0,%d3
ble.s 6f
.balignw 4,0x2048
1:
addi.l #0x64,%d1
move.l %d2,%d0
ble.s 7f
.balignw 4,0x2048
4:
addq.l #1,%d1
subq.l #1,%d0
5:
tst.l %d0
bgt.s 4b
7:
subq.l #1,%d3
2:
tst.l %d3
bgt.s 1b
6:
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
movea.l (-0x14,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WHILE_ENTRY_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
