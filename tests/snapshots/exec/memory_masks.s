.text
.globl FLIP
FLIP:
link.w %fp,#0
movea.l (8,%fp),%a0
not.l (%a0)
not.w (4,%a0)
not.b (6,%a0)
unlk %fp
rts
.globl GET
GET:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
movea.l (8,%fp),%a1
move.l %a0,(%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl SAME
SAME:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
movea.l (8,%fp),%a1
cmpa.l (%a1),%a0
seq %d0
movea.l (0xc,%fp),%a0
move.b %d0,(%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PASSED
PASSED:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
pea (-4,%fp)
bsr.s GET
addq.w #4,%sp
move.l (-4,%fp),(0xc,%a5)
pea (-6,%fp)
pea (-4,%fp)
bsr.s SAME
addq.w #8,%sp
move.b (-6,%fp),%d2
pea (-8,%fp)
pea (0xc,%a5)
bsr.s SAME
addq.w #8,%sp
move.b (-8,%fp),%d0
and.b %d0,%d2
bpl.s 1f
moveq #7,%d0
bra.s 2f
1:
clr.w %d0
2:
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.globl MASK
MASK:
link.w %fp,#0
movea.l (8,%fp),%a0
andi.l #0x110004,(8,%a0)
unlk %fp
rts
.globl BOTH
BOTH:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
ori.w #0x4000,%d0
move.l %d0,(%a1)
move.l (%a0),%d0
ori.w #0x80,%d0
movea.l (0x10,%fp),%a2
tst.l %d0
sne %d0
move.b %d0,(%a2)
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl MM_$RUN
MM_$RUN:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l #0x12345678,(%a5)
move.w #0x1234,(4,%a5)
st (6,%a5)
pea (%a5)
bsr.w FLIP
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.b (6,%a5),%d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (%a5)
bsr.w FLIP
addq.w #4,%sp
move.b (6,%a5),%d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
bsr.w PASSED
move.w %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.l #-0x7ffeffdb,(8,%a5)
pea (%a5)
bsr.w MASK
addq.w #4,%sp
move.l (8,%a5),(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0xa,%fp)
pea (-8,%fp)
pea (.Lc0,%pc)
bsr.w BOTH
lea (0xc,%sp),%sp
move.b (-0xa,%fp),%d2
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.w %d0
lsr.b #7,%d2
move.b %d2,%d0
move.w %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x1234,0x3f7c
.balignw 4,0x2048
.section ".bss.moddata.MM","aw",@nobits
.balign 4
.Ldata:
.space 16
