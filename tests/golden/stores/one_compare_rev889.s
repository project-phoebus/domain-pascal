.text
.globl ORDER
ORDER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l (LIMIT).l,%d1
cmp.l %d1,%d0
bgt.s 3f
bne.s 2f
pea (1).w
bra.s 4f
2:
pea (2).w
4:
jsr (TAKE).l
3:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ONE_COMPARE_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
