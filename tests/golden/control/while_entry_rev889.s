.text
.globl COPY
COPY:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l %d0,%d1
ble.s 3f
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
subq.l #1,%d1
2:
tst.l %d1
bgt.s 1b
3:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl CLEAR
CLEAR:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d0
move.l (0xc,%fp),%d1
movea.l (8,%fp),%a0
add.l %d0,%d1
bra.s 2f
.balignw 4,0x2048
1:
clr.l (%a0)+
subq.l #1,%d1
2:
tst.l %d1
bgt.s 1b
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WHILE_ENTRY_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
