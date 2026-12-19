.text
.globl WORK
WORK:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),(%a1)
unlk %fp
rts
.globl PUT
PUT:
link.w %fp,#-4
pea (-4,%fp)
move.l (8,%fp),-(%sp)
bsr.s WORK
addq.w #8,%sp
move.l (-4,%fp),%d0
beq.s 1f
movea.l (0xc,%fp),%a0
move.l %d0,(%a0)
1:
unlk %fp
rts
.globl TLX_$STORED
TLX_$STORED:
link.w %fp,#-4
moveq #0x64,%d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
pea (8,%fp)
bsr.s PUT
addq.w #8,%sp
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl TLX_$COMPARED
TLX_$COMPARED:
link.w %fp,#-4
pea (-4,%fp)
pea (8,%fp)
bsr.s WORK
addq.w #8,%sp
move.l (-4,%fp),%d0
beq.s 2f
cmpi.l #0x50008,%d0
bne.s 1f
2:
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 4f
1:
subq.l #2,%sp
move.w #2,-(%sp)
4:
jsr (EXEC_$MARK).l
3:
unlk %fp
rts
.globl ADD
ADD:
link.w %fp,#-8
pea (%a2)
movea.l (0x14,%fp),%a2
pea (-4,%fp)
move.l (8,%fp),-(%sp)
bsr.w WORK
addq.w #8,%sp
movea.l (0xc,%fp),%a0
move.w (%a0),%d0
addq.w #1,%d0
move.l (-4,%fp),%d1
beq.s 1f
cmpi.l #9,%d1
bne.s 2f
moveq #-1,%d1
move.l %d1,(%a2)
bra.s 3f
2:
move.l (-4,%fp),(%a2)
3:
1:
movea.l (0x10,%fp),%a1
move.w %d0,(%a1)
movea.l (-0xc,%fp),%a2
unlk %fp
rts
.globl TLX_$BOTH
TLX_$BOTH:
link.w %fp,#-8
moveq #0x64,%d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
pea (-6,%fp)
pea (0xc,%fp)
pea (8,%fp)
bsr.s ADD
lea (0x10,%sp),%sp
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w (-6,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl WORD
WORD:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (%a0),%d0
beq.s 1f
cmpi.w #4,%d0
bne.s 2f
move.w #0x28,(%a0)
2:
1:
unlk %fp
rts
.globl TLX_$WORD
TLX_$WORD:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
bsr.s WORD
addq.w #4,%sp
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.balignw 4,0x2048
