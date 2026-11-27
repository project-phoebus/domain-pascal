.text
.globl STRING_PAD_COMPARE_$EQ
STRING_PAD_COMPARE_$EQ:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
beq.s 2f
cmpi.w #1,%d0
beq.s 3f
bra.s 4f
2:
lea (%a5),%a0
move.l #0x7374646f,(%a0)+
move.w #0x7574,(%a0)+
move.l #0x20202020,%d0
move.l %d0,(%a0)+
move.w %d0,(%a0)+
bra.s 1f
3:
lea (.Lc0,%pc),%a0
lea (%a5),%a1
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
move.b (%a0)+,(%a1)+
move.l #0x20202020,%d0
move.b %d0,(%a1)+
move.l %d0,(%a1)+
bra.s 1f
4:
lea (.Lc1,%pc),%a0
lea (%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
1:
lea (%a5),%a0
lea (.Lc2,%pc),%a1
moveq #0xb,%d0
.balignw 4,0x2048
7:
cmpm.b (%a1)+,(%a0)+
dbne %d0,7b
bne.s 5f
moveq #1,%d0
bra.s 8f
5:
clr.w %d0
8:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x7374,0x646f,0x7574,0x7800
.Lc2:
.short 0x7374,0x646f,0x7574,0x2020,0x2020,0x2020
.Lc1:
.short 0x7374,0x646f,0x7574,0x2020,0x2020,0x2078
.globl STRING_PAD_COMPARE_$NE
STRING_PAD_COMPARE_$NE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
tst.w (%a0)
bne.s 1f
lea (%a5),%a0
move.w #0x6162,(%a0)+
move.l #0x20202020,%d0
move.l %d0,(%a0)+
move.l %d0,(%a0)+
move.w %d0,(%a0)+
bra.s 2f
1:
lea (%a5),%a0
move.w #0x6162,(%a0)+
move.b #0x63,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
move.l %d0,(%a0)+
move.l %d0,(%a0)+
2:
lea (.Lc3,%pc),%a0
lea (%a5),%a1
moveq #0xb,%d0
.balignw 4,0x2048
5:
cmpm.b (%a1)+,(%a0)+
dbne %d0,5b
beq.s 3f
moveq #1,%d0
bra.s 6f
3:
clr.w %d0
6:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc3:
.short 0x6162,0x2020,0x2020,0x2020,0x2020,0x2020
.balignw 4,0x2048
.section ".bss.moddata.STRING_PAD_COMPARE","aw",@nobits
.balign 4
.Ldata:
.space 12
