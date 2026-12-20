.text
.globl ZERO
ZERO:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d0
movea.l (8,%fp),%a0
beq.s 1f
addq.l #3,%d0
lsr.l #2,%d0
.balignw 4,0x2048
2:
clr.l (%a0)+
subq.l #1,%d0
bne.s 2b
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ENTRY_FLAGS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
