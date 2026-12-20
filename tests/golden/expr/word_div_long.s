.text
.globl P
P:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
moveq #1,%d2
move.w (%a1),%d1
cmp.l %d0,%d2
bcc.s 1f
clr.l %d2
1:
divu.w %d0,%d2
add.w %d1,%d2
subq.w #1,%d2
move.w %d2,(4,%a5)
move.l #0x400,%d0
cmp.l (%a5),%d0
bcc.s 2f
clr.l %d0
2:
divu.w (2,%a5),%d0
clr.l %d1
move.w %d0,%d1
move.l %d1,(8,%a5)
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WORD_DIV_LONG","aw",@nobits
.balign 4
.Ldata:
.space 12
