.text
.globl P
P:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
moveq #7,%d0
and.w (2,%a0),%d0
beq.s 1f
move.w #1,(%a5)
1:
moveq #7,%d0
and.w (2,%a0),%d0
cmpi.w #6,%d0
bne.s 2f
move.w #2,(%a5)
2:
move.w (2,%a0),%d0
andi.w #0xd8,%d0
bne.s 3f
move.w #3,(%a5)
3:
move.w #0x1ff,%d0
and.w (2,%a0),%d0
move.w %d0,(2,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WORD_MASK_UNSIGNED","aw",@nobits
.balign 4
.Ldata:
.space 4
