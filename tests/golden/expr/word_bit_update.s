.text
.globl MARK
MARK:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
bra.s 2f
.balignw 4,0x2048
1:
jsr (WAIT).l
2:
move.w (8,%a2),%d0
btst #4,%d0
bne.s 1b
bset #4,(9,%a2)
bset #7,(8,%a2)
ori.l #0x10,(4,%a2)
tst.b (9,%a2)
bpl.s 4f
jsr (WAIT).l
4:
bclr #4,(9,%a2)
ori.w #0x180,(8,%a2)
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl MARK_GLOBAL
MARK_GLOBAL:
link.w %fp,#0
bset #15,(FLAGS).l
ori.w #0x40,(FLAGS).l
andi.w #-0x41,(FLAGS).l
unlk %fp
rts
.balignw 4,0x2048
