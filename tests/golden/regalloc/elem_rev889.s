.text
.globl MERGE
MERGE:
link.w %fp,#0
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
movea.l (0xa,%fp),%a0
move.w (8,%fp),%d0
move.w %d0,%d1
lsl.w #4,%d1
lea (0,%a5,%d1.w),%a1
move.w (0xd0,%a1),%d2
cmp.w (8,%a0),%d2
ble.s 2f
lea (0,%a5,%d1.w),%a1
move.w (0xd2,%a1),%d0
cmp.w (0xa,%a0),%d0
beq.s 2f
lea (0,%a5,%d1.w),%a1
move.w (0xd6,%a1),(0xe,%a0)
2:
move.l (-8,%fp),%d2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ELEM889","aw",@nobits
.balign 4
.Ldata:
.space 456
