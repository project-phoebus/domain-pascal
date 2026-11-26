.text
STEP:
link.w %fp,#-4
movea.l (-4,%a5),%a0
move.w (%a0),%d0
movea.l (-8,%a5),%a0
cmp.w (%a0),%d0
bne.s 1f
movea.l (-4,%a5),%a0
move.w #0xb,(%a0)
bra.s 2f
1:
movea.l (-4,%a5),%a0
move.w (%a0),%d0
movea.l (-0xc,%a5),%a0
cmp.w (%a0),%d0
bne.s 3f
movea.l (-4,%a5),%a0
move.w #0x16,(%a0)
bra.s 4f
3:
movea.l (-4,%a5),%a0
move.w (%a0),%d0
movea.l (-0x10,%a5),%a0
cmp.w (%a0),%d0
bne.s 5f
movea.l (-4,%a5),%a0
move.w #0x21,(%a0)
5:
4:
2:
unlk %fp
rts
.globl PROGRAM_CELLS_ORDER
PROGRAM_CELLS_ORDER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bsr.s STEP
.balignw 4,0x2048
1:
movea.l (-4,%a5),%a0
movea.l (-0x14,%a5),%a1
move.w (%a0),%d0
movea.l (-4,%a5),%a0
add.w (%a1),%d0
move.w %d0,(%a0)
movea.l (-0x18,%a5),%a0
cmp.w (%a0),%d0
blt.s 1b
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_CELLS_ORDER","aw",@progbits
.balign 4
.long PCO_$E
.long PCO_$D
.long PCO_$C
.long PCO_$B
.long PCO_$A
.long PCO_$X
.Ldata:
