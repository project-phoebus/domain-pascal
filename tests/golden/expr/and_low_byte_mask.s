.text
.globl P
P:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
addq.l #7,%d0
andi.b #-8,%d0
move.l %d0,(%a5)
move.l (4,%a5),%d0
addq.l #1,%d0
andi.b #-2,%d0
move.l %d0,(4,%a5)
move.w (8,%a5),%d0
addq.w #3,%d0
andi.w #-4,%d0
move.w %d0,(8,%a5)
move.l (0xa,%a5),%d0
andi.l #-0x21,%d0
move.l %d0,(0xa,%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_LOW_BYTE_MASK","aw",@nobits
.balign 4
.Ldata:
.space 16
