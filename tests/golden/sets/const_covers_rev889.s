.text
.globl CCR_$COVERS
CCR_$COVERS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (0xa,%fp),%a0
move.w (8,%fp),%d0
moveq #0x5f,%d1
lea (.Lc0,%pc),%a1
sub.w %d0,%d1
lsr.w #3,%d1
btst %d0,(0,%a1,%d1.w)
beq.s 1f
addq.w #1,(%a0)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0002,0x0000,0x0000,0x0100,0x0000,0x0008
.globl CCR_$SHORTER
CCR_$SHORTER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (0xa,%fp),%a0
move.w (8,%fp),%d0
moveq #0x4f,%d1
sub.w %d0,%d1
bcs.s 2f
lsr.w #3,%d1
lea (.Lc1,%pc),%a1
btst %d0,(0,%a1,%d1.w)
2:
ble.s 1f
addq.w #1,(%a0)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.Lc1:
.short 0x8000,0x0000,0x0100,0x0000,0x0008
.balignw 4,0x2048
.section ".bss.moddata.CONST_COVERS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
