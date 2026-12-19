.text
.globl MIX
MIX:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.w %d0
movea.l (0x10,%fp),%a2
move.b (1,%a0),%d0
or.w %d0,(%a2)
clr.w %d0
move.b (1,%a0),%d0
andi.w #3,%d0
or.w %d0,(%a2)
moveq #3,%d0
and.b (1,%a2),%d0
or.b %d0,(1,%a0)
moveq #-4,%d0
and.b %d0,(1,%a0)
moveq #3,%d0
and.b (1,%a1),%d0
or.b %d0,(1,%a0)
clr.w %d0
move.b (1,%a0),%d0
andi.w #0xc,%d0
beq.s 1f
jsr (SEEN).l
1:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
