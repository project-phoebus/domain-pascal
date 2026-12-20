.text
.globl CLASSIFY
CLASSIFY:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.w %d0
moveq #0x6f,%d1
move.b (%a5),%d0
sub.w %d0,%d1
bcs.s 2f
lsr.w #3,%d1
lea (.Lc0,%pc),%a0
btst %d0,(0,%a0,%d1.w)
2:
ble.s 1f
move.w #1,(2,%a5)
bra.s 5f
1:
cmpi.b #0x41,(%a5)
bne.s 4f
move.w #2,(2,%a5)
bra.s 5f
4:
move.w #3,(2,%a5)
5:
movea.l (-4,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x007e,0x0000,0x0000,0x03ff,0x0000,0x0000,0x0000
.balignw 4,0x2048
.section ".bss.moddata.ELSE_WIDENED_COPY","aw",@nobits
.balign 4
.Ldata:
.space 4
