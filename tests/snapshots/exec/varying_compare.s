.text
.globl RELS
RELS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w #1,-(%sp)
move.l (8,%fp),-(%sp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
pea (.Lc0,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
move.l (0xc,%fp),-(%sp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #7,-(%sp)
pea (.Lc1,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
clr.w -(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 1f
subq.l #2,%sp
pea (.Lc0,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
1:
subq.l #2,%sp
move.w #1,-(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 2f
move.w #3,-(%sp)
pea (.Lc2,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
2:
subq.l #2,%sp
move.w #2,-(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 3f
move.w #3,-(%sp)
pea (.Lc3,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
3:
subq.l #2,%sp
move.w #3,-(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 4f
move.w #3,-(%sp)
pea (.Lc4,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
4:
subq.l #2,%sp
move.w #4,-(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 5f
move.w #2,-(%sp)
pea (.Lc5,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
5:
subq.l #2,%sp
move.w #5,-(%sp)
pea (0x2e,%a5)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 6f
move.w #2,-(%sp)
pea (.Lc6,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
6:
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x2000
.Lc6:
.short 0x203e
.Lc5:
.short 0x203c
.balignw 4,0x2048
.Lc1:
.short 0x2e2e,0x2e2e,0x2e2e,0x2000
.Lc4:
.short 0x203e,0x3d00
.Lc3:
.short 0x203c,0x3d00
.Lc2:
.short 0x203c,0x3e00
.globl TEST
TEST:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a0
tst.b (%a0)
bpl.s 1f
move.w #4,-(%sp)
pea (.Lc7,%pc)
bra.s 3f
1:
move.w #3,-(%sp)
pea (.Lc8,%pc)
3:
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #1,-(%sp)
pea (%a2)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
2:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc7:
.short 0x7965,0x7320
.Lc8:
.short 0x6e6f,0x2000
.globl VARYING_COMPARE_$RUN
VARYING_COMPARE_$RUN:
link.w %fp,#-0x3c
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
move.l #0x36162,(%a5)
move.w #0x6300,(4,%a5)
move.l #0x36162,(0x2e,%a5)
move.w #0x6300,(0x32,%a5)
pea (.Lc9,%pc)
pea (.Lc10,%pc)
bsr.w RELS
addq.w #8,%sp
move.l #0x36162,(%a5)
move.w #0x6300,(4,%a5)
move.l #0x36162,(0x2e,%a5)
move.w #0x6400,(0x32,%a5)
pea (.Lc11,%pc)
pea (.Lc12,%pc)
bsr.w RELS
addq.w #8,%sp
move.l #0x46162,(%a5)
move.l #0x63780000,(4,%a5)
move.l #0x36162,(0x2e,%a5)
move.w #0x6300,(0x32,%a5)
pea (.Lc13,%pc)
pea (.Lc14,%pc)
bsr.w RELS
addq.w #8,%sp
move.l #0x66162,(%a5)
move.l #0x63202020,(4,%a5)
clr.w (8,%a5)
move.l #0x36162,(0x2e,%a5)
move.w #0x6300,(0x32,%a5)
pea (.Lc9,%pc)
pea (.Lc15,%pc)
bsr.w RELS
addq.w #8,%sp
move.l #0x36162,(%a5)
move.w #0x6300,(4,%a5)
move.l #0x36162,(0x2e,%a5)
move.w #0x6300,(0x32,%a5)
move.b #1,(0x32,%a5)
move.b #0xc8,(4,%a5)
pea (.Lc13,%pc)
pea (.Lc16,%pc)
bsr.w RELS
addq.w #8,%sp
lea (.Lc17,%pc),%a0
lea (0x3e,%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
move.b (%a0)+,(%a1)+
move.l #0x20202020,%d0
move.b %d0,(%a1)+
move.l %d0,(%a1)+
move.l %d0,(%a1)+
subq.l #2,%sp
clr.w -(%sp)
pea (.Lc18,%pc)
move.w %d2,-(%sp)
move.l #0x140001,-(%sp)
pea (0x3e,%a5)
pea (-0x20,%fp)
jsr (PAS_$CTOV).l
lea (0xa,%sp),%sp
pea (-0x20,%fp)
pea (-0x3c,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
pea (-0x3c,%fp)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc10,%pc)
bsr.w TEST
addq.w #8,%sp
move.l #0x17800,(%a5)
subq.l #2,%sp
clr.w -(%sp)
pea (.Lc19,%pc)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc12,%pc)
bsr.w TEST
addq.w #8,%sp
subq.l #2,%sp
move.w #4,-(%sp)
pea (%a5)
pea (.Lc20,%pc)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc14,%pc)
bsr.w TEST
addq.w #8,%sp
clr.w (%a5)
subq.l #2,%sp
clr.w -(%sp)
pea (.Lc21,%pc)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc15,%pc)
bsr.w TEST
addq.w #8,%sp
move.l #0xa436f,(%a5)
move.l #0x6d6d616e,(4,%a5)
move.l #0x64434952,(8,%a5)
clr.w (0xc,%a5)
subq.l #2,%sp
clr.w -(%sp)
pea (.Lc22,%pc)
pea (%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
not.b %d0
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc16,%pc)
bsr.w TEST
addq.w #8,%sp
tst.w %d2
ble.s 1f
subq.l #2,%sp
clr.w -(%sp)
pea (.Lc23,%pc)
move.l #0x80003,-(%sp)
pea (%a5)
pea (-0x34,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
pea (-0x34,%fp)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bpl.s 1f
st %d0
bra.s 2f
1:
clr.b %d0
2:
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc24,%pc)
bsr.w TEST
addq.w #8,%sp
move.l #0x26d6d,(0x2e,%a5)
clr.w (0x32,%a5)
subq.l #2,%sp
move.l #0x20000,-(%sp)
move.w #3,-(%sp)
pea (%a5)
pea (-0x34,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
pea (-0x34,%fp)
pea (0x2e,%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc25,%pc)
bsr.w TEST
addq.w #8,%sp
subq.l #2,%sp
move.w #3,-(%sp)
pea (%a5)
pea (.Lc26,%pc)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
move.b %d0,(-4,%fp)
pea (-4,%fp)
pea (.Lc27,%pc)
bsr.w TEST
addq.w #8,%sp
clr.w (-2,%fp)
clr.w (0x2e,%a5)
bra.s 4f
.balignw 4,0x2048
3:
pea (.Lc28,%pc)
pea (0x2e,%a5)
move.l #0x3000a,-(%sp)
jsr (PAS_$APPEND).l
lea (0xc,%sp),%sp
addq.w #1,(-2,%fp)
4:
subq.l #2,%sp
move.w #1,-(%sp)
pea (.Lc29,%pc)
pea (0x2e,%a5)
jsr (PAS_$STR_COMPARE).l
lea (0xc,%sp),%sp
tst.b %d0
bmi.s 3b
move.w #6,-(%sp)
pea (.Lc30,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #1,-(%sp)
pea (-2,%fp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
movem.l (-0x44,%fp),%d2/%a5
unlk %fp
rts
.Lc9:
.short 0x3d00
.Lc30:
.short 0x636f,0x756e,0x7420
.Lc27:
.short 0x0008
.Lc26:
.short 0x0002,0x437a,0x0000
.Lc25:
.short 0x0007
.Lc24:
.short 0x0006
.Lc23:
.short 0x0003,0x4349,0x5200
.Lc22:
.short 0x000a,0x436f,0x6d6d,0x616e,0x6443,0x4952,0x0000
.Lc18:
.short 0x000a,0x436f,0x6d6d,0x616e,0x6443,0x4952,0x0000
.Lc16:
.short 0x0005
.Lc15:
.short 0x0004
.Lc14:
.short 0x0003
.Lc13:
.short 0x3e00
.Lc12:
.short 0x0002
.Lc11:
.short 0x3c00
.Lc10:
.short 0x0001
.balignw 4,0x2048
.Lc17:
.short 0x436f,0x6d6d,0x616e,0x6443,0x4952,0x7800
.Lc29:
.short 0x0004,0x6161,0x6161,0x0000
.Lc28:
.short 0x0001,0x6100
.Lc21:
.short 0x0000,0x0000
.Lc20:
.short 0x0001,0x7700
.Lc19:
.short 0x0001,0x7800
.balignw 4,0x2048
.section ".bss.moddata.VARYING_COMPARE","aw",@nobits
.balign 4
.Ldata:
.space 84
