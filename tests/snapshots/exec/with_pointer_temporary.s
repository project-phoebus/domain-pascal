.text
SHOW:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
ADVANCE:
link.w %fp,#-4
movea.l (8,%fp),%a0
movea.l (8,%fp),%a1
movea.l (%a0),%a0
move.l (0xa,%a0),(%a1)
unlk %fp
rts
PLAIN:
link.w %fp,#-0xc
movem.l %d2/%a2,-(%sp)
move.l (8,%fp),%d0
move.b (0xc,%fp),%d2
move.l %d0,%d1
beq.s 1f
movea.l %d1,%a2
pea (%a2)
bsr.s SHOW
addq.w #4,%sp
tst.b %d2
bpl.s 2f
moveq #0x64,%d0
add.l %d0,(4,%a2)
bra.s 3f
2:
clr.l (4,%a2)
3:
pea (%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a2)
jsr (EXEC_$LOG_L).l
1:
movem.l (-0x14,%fp),%d2/%a2
unlk %fp
rts
STEP:
link.w %fp,#-0xc
movem.l %a2-%a3,-(%sp)
move.l (8,%fp),%d0
movea.l %d0,%a2
movea.l %a2,%a3
movea.l (0xa,%a3),%a2
pea (%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a3)
jsr (EXEC_$LOG_L).l
movem.l (-0x14,%fp),%a2-%a3
unlk %fp
rts
SWAPPED:
link.w %fp,#-0xc
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a0
move.l (0xa,%a0),%d2
movea.l %d2,%a2
move.l #0xcd,(4,%a2)
move.l %d2,(-8,%fp)
pea (-8,%fp)
bsr.w ADVANCE
addq.w #4,%sp
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a2)
jsr (EXEC_$LOG_L).l
movem.l (-0x14,%fp),%d2/%a2
unlk %fp
rts
INNER:
link.w %fp,#-4
movea.l (%fp),%a0
movea.l (-8,%a0),%a1
move.l (0xa,%a1),(-8,%a0)
unlk %fp
rts
NESTED:
link.w %fp,#-0xc
pea (%a2)
movea.l (8,%fp),%a0
move.l (0xa,%a0),(-8,%fp)
movea.l (-8,%fp),%a2
bsr.s INNER
addq.l #1,(4,%a2)
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a2)
jsr (EXEC_$LOG_L).l
movea.l (-0x10,%fp),%a2
unlk %fp
rts
TWICE:
link.w %fp,#-0x14
movem.l %a2-%a4,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xa,%a0),%a2
movea.l %a2,%a3
addq.l #1,(4,%a3)
movea.l (0xa,%a3),%a4
pea (%a4)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a3)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l (0xa,%a2),-(%sp)
bsr.w SHOW
movem.l (-0x20,%fp),%a2-%a4
unlk %fp
rts
PARAM_ONCE:
link.w %fp,#-4
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.l (%a1)
move.l (%a0),(%a1)
st (8,%a0)
unlk %fp
rts
PARAM_AGAIN:
link.w %fp,#-8
pea (%a2)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a0
clr.l (%a0)
movea.l %a2,%a1
addq.l #1,(4,%a1)
move.l (4,%a1),(%a0)
pea (4,%a2)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
PARAM_CHANGED:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
pea (%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (8,%fp)
bsr.w ADVANCE
addq.w #4,%sp
pea (%a2)
jsr (EXEC_$LOG_L).l
movea.l (-8,%fp),%a2
unlk %fp
rts
FIELD:
link.w %fp,#-8
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xa,%a0),%a2
pea (%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a2)
bsr.w SHOW
addq.w #4,%sp
moveq #0x1e,%d0
move.l %d0,(4,%a2)
pea (4,%a2)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
FIELD_SET:
link.w %fp,#-0x10
movem.l %a2-%a3,-(%sp)
move.l (8,%fp),%d0
movea.l %d0,%a0
movea.l %d0,%a2
movea.l (0xa,%a2),%a3
move.l (0xa,%a3),(0xa,%a0)
move.l (0xa,%a2),-(%sp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a3)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
lea (%a3),%a0
move.l %a0,(0xa,%a2)
pea (%a0)
jsr (EXEC_$LOG_L).l
movem.l (-0x18,%fp),%a2-%a3
unlk %fp
rts
RECORD_SET:
link.w %fp,#-0x20
movem.l %a2-%a4,-(%sp)
movea.l (8,%fp),%a2
lea (-0x18,%fp),%a1
lea (%a2),%a0
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
movea.l %a2,%a3
movea.l (0xa,%a3),%a4
lea (%a3),%a1
lea (%a4),%a0
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
move.l (0xa,%a3),-(%sp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a4)
jsr (EXEC_$LOG_L).l
lea (-0x18,%fp),%a0
lea (%a2),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
movem.l (-0x2c,%fp),%a2-%a4
unlk %fp
rts
FIELD_PASSED:
link.w %fp,#-0x10
movem.l %d2/%a2-%a4,-(%sp)
movea.l (8,%fp),%a2
move.l (0xa,%a2),%d2
movea.l %a2,%a3
movea.l (0xa,%a3),%a4
pea (0xa,%a3)
bsr.w ADVANCE
addq.w #4,%sp
move.l (0xa,%a3),-(%sp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (%a4)
jsr (EXEC_$LOG_L).l
move.l %d2,(0xa,%a2)
movem.l (-0x20,%fp),%d2/%a2-%a4
unlk %fp
rts
LOOP:
link.w %fp,#-0xc
movem.l %a2-%a3,-(%sp)
move.l (8,%fp),%d0
movea.l %d0,%a2
bra.s 2f
.balignw 4,0x2048
1:
movea.l %a2,%a3
pea (%a3)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
movea.l (0xa,%a2),%a2
2:
cmpa.w #0,%a2
bne.s 1b
movem.l (-0x14,%fp),%a2-%a3
unlk %fp
rts
.globl RUN
RUN:
link.w %fp,#-0x34
move.l #1,(-0x10,%fp)
moveq #5,%d0
move.l %d0,(-0xc,%fp)
lea (-0x20,%fp),%a0
move.l %a0,(-6,%fp)
move.l #2,(-0x20,%fp)
clr.l (-0x1c,%fp)
lea (-0x30,%fp),%a0
move.l %a0,(-0x16,%fp)
move.l #3,(-0x30,%fp)
clr.l (-0x2c,%fp)
clr.l (-0x26,%fp)
subq.l #2,%sp
st -(%sp)
pea (-0x10,%fp)
bsr.w PLAIN
addq.w #8,%sp
pea (-0x10,%fp)
bsr.w STEP
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w SWAPPED
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w NESTED
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w TWICE
addq.w #4,%sp
pea (-0x34,%fp)
pea (-0x30,%fp)
bsr.w PARAM_ONCE
addq.w #8,%sp
pea (-0x34,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x34,%fp)
pea (-0x20,%fp)
bsr.w PARAM_AGAIN
addq.w #8,%sp
pea (-0x34,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x20,%fp)
bsr.w PARAM_CHANGED
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w FIELD
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w FIELD_SET
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w RECORD_SET
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w FIELD_PASSED
addq.w #4,%sp
pea (-0x10,%fp)
bsr.w LOOP
unlk %fp
rts
.balignw 4,0x2048
