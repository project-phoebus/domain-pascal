.text
.globl BUMP
BUMP:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
move.w #1,-(%sp)
pea (%a2)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa71,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
addq.l #1,(%a2)
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl TWO
TWO:
link.w %fp,#0
move.w #1,-(%sp)
move.l (8,%fp),-(%sp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa71,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
pea (.Lc0,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #1,-(%sp)
move.l (0xc,%fp),-(%sp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa71,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
unlk %fp
rts
.Lc0:
.short 0x2000
.globl WORK
WORK:
link.w %fp,#0
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a0
movea.l (%a0),%a1
movea.l (%a1),%a2
move.l (4,%a2),-(%sp)
bsr.w BUMP
addq.w #4,%sp
movea.l (0xc,%fp),%a0
movea.l (%a0),%a1
movea.l (%a1),%a2
movea.l (2,%a2),%a3
pea (%a3)
bsr.w BUMP
movem.l (-8,%fp),%a2-%a3
unlk %fp
rts
.globl PAIR
PAIR:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (%a0),%a0
movea.l (%a0),%a0
move.l (4,%a0),-(%sp)
movea.l (8,%fp),%a0
movea.l (%a0),%a0
movea.l (%a0),%a0
move.l (8,%a0),-(%sp)
bsr.w TWO
unlk %fp
rts
INNER:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
movea.l (8,%a2),%a0
movea.l (%a0),%a1
pea (%a1)
bsr.w BUMP
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#0
movea.l (8,%fp),%a0
move.l (%a0),-(%sp)
bsr.w BUMP
addq.w #4,%sp
bsr.s INNER
unlk %fp
rts
.globl POINTER_TARGETS_CHAIN_$RUN
POINTER_TARGETS_CHAIN_$RUN:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #0xb,%d0
move.l %d0,(%a5)
moveq #0x16,%d1
move.l %d1,(8,%a5)
moveq #0x21,%d2
move.l %d2,(0x10,%a5)
lea (%a5),%a0
move.l %a0,(0x1c,%a5)
lea (0x10,%a5),%a0
move.l %a0,(0x20,%a5)
lea (0x18,%a5),%a0
move.l %a0,(0x24,%a5)
lea (8,%a5),%a0
move.l %a0,(0x2a,%a5)
lea (0x28,%a5),%a0
move.l %a0,(0x30,%a5)
lea (0x30,%a5),%a0
move.l %a0,(-4,%fp)
pea (-4,%fp)
lea (0x24,%a5),%a1
move.l %a1,(-8,%fp)
pea (-8,%fp)
bsr.w WORK
addq.w #8,%sp
subq.l #1,(%a5)
lea (0x24,%a5),%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
bsr.w PAIR
addq.w #4,%sp
addq.l #1,(%a5)
lea (0x30,%a5),%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
lea (0x24,%a5),%a1
move.l %a1,(-4,%fp)
pea (-4,%fp)
bsr.w WORK
addq.w #8,%sp
lea (%a5),%a0
move.l %a0,(-4,%fp)
pea (-4,%fp)
bsr.w OUTER
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTER_TARGETS_CHAIN","aw",@nobits
.balign 4
.Ldata:
.space 52
