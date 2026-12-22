.text
.globl BOTH
BOTH:
link.w %fp,#-0x14
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.w (0xc,%fp),%d0
ext.l %d0
move.l %d0,(-4,%fp)
moveq #0xa,%d1
add.l %d0,%d1
move.l %d1,(-8,%fp)
moveq #0x14,%d1
add.l %d0,%d1
move.l %d1,(-0xc,%fp)
move.l %d0,%d1
movea.l (8,%fp),%a0
lsl.l #3,%d1
lea (0,%a0,%d1.l),%a1
move.l %a1,(-0x10,%fp)
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
move.w %d0,%d1
lsl.w #3,%d1
lea (0,%a0,%d1.w),%a1
move.l %a1,(-0x14,%fp)
moveq #0x1e,%d0
movea.l (-0x10,%fp),%a0
move.l %d0,(-8,%a0)
moveq #0x28,%d1
movea.l %a1,%a0
move.l %d1,(%a0)
jsr (AWN_$MARK).l
tst.l %d0
beq.s 1f
movea.l (-0x10,%fp),%a0
clr.l (-8,%a0)
1:
move.w (0xc,%fp),%d0
movea.l (-0x10,%fp),%a0
ext.l %d0
add.l %d0,(-8,%a0)
movea.l (-0x14,%fp),%a0
add.l %d0,(%a0)
jsr (AWN_$MARK).l
tst.l %d0
beq.s 2f
movea.l (-0x14,%fp),%a0
clr.l (%a0)
2:
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (-0xc,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-0x10,%fp),%a0
move.l (-8,%a0),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-0x14,%fp),%a0
move.l (%a0),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x38,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl AWN_$RUN
AWN_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),-(%sp)
pea (%a5)
bsr.w BOTH
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AWN","aw",@nobits
.balign 4
.Ldata:
.space 40
