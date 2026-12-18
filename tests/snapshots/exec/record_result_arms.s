.text
BY_CASE:
link.w %fp,#-8
move.l (8,%fp),%d0
move.l %d0,%d1
cmpi.l #1,%d1
beq.s 2f
cmpi.l #2,%d1
beq.s 3f
bra.s 4f
2:
moveq #0x65,%d0
bra.s 4f
3:
moveq #0x66,%d0
bra.w 4f
4:
move.l %d0,(-8,%fp)
1:
move.l (-8,%fp),%d0
unlk %fp
rts
BY_IF:
link.w %fp,#-8
move.l (8,%fp),%d0
cmpi.l #1,%d0
bne.s 1f
moveq #0xb,%d0
bra.w 1f
1:
move.l %d0,(-8,%fp)
2:
move.l (-8,%fp),%d0
unlk %fp
rts
WITH_RETURN:
link.w %fp,#-8
cmpi.l #1,(8,%fp)
bne.s 1f
move.l #0xc9,(-8,%fp)
bra.s 4f
1:
cmpi.w #2,(0xa,%fp)
bne.s 3f
clr.w (-8,%fp)
move.w #0xca,(-6,%fp)
bra.s 4f
3:
move.l (8,%fp),(-8,%fp)
4:
move.l (-8,%fp),%d0
2:
unlk %fp
rts
FIELD_AFTER:
link.w %fp,#-8
move.l (8,%fp),%d0
move.l %d0,(-8,%fp)
move.w #1,(-8,%fp)
move.l (-8,%fp),%d0
unlk %fp
rts
WHOLE_AFTER:
link.w %fp,#-8
move.w #1,(-8,%fp)
move.l (8,%fp),(-8,%fp)
cmpi.w #2,(0xa,%fp)
bne.s 1f
move.w #3,(-8,%fp)
1:
move.l (-8,%fp),%d0
unlk %fp
rts
TICK:
link.w %fp,#-4
move.l (%a5),%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
add.l (8,%fp),%d0
move.l %d0,(%a5)
unlk %fp
rts
CALL_AFTER:
link.w %fp,#-8
move.l %d2,-(%sp)
move.l (8,%fp),%d2
move.l %d2,(-8,%fp)
cmpi.l #4,%d2
bne.s 1f
moveq #0x28,%d0
move.l %d0,(-8,%fp)
1:
move.l %d2,-(%sp)
bsr.s TICK
move.l (-8,%fp),%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
SET_IT:
link.w %fp,#-4
movea.l (%fp),%a0
move.l (8,%fp),(-8,%a0)
unlk %fp
rts
NESTED:
link.w %fp,#-8
move.l (8,%fp),%d0
move.l %d0,(-8,%fp)
cmpi.l #3,%d0
bne.s 1f
pea (0x12f).w
bsr.s SET_IT
addq.w #4,%sp
1:
pea (1).w
bsr.s TICK
move.l (-8,%fp),%d0
unlk %fp
rts
LOOPED:
link.w %fp,#-0xc
move.w (8,%fp),%d0
clr.l (-8,%fp)
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
cmpi.w #3,%d1
bne.s 4f
move.w #6,(-6,%fp)
4:
addq.w #1,%d1
dbf %d0,2b
1:
pea (2).w
bsr.w TICK
move.l (-8,%fp),%d0
unlk %fp
rts
SHOW:
link.w %fp,#-4
pea (8,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
SHOW2:
link.w %fp,#-4
pea (8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0xa,%fp)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.globl RECORD_RESULT_ARMS_$RUN
RECORD_RESULT_ARMS_$RUN:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (%a5)
moveq #1,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w BY_CASE
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.s SHOW
addq.w #4,%sp
moveq #2,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w BY_CASE
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.s SHOW
addq.w #4,%sp
moveq #7,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w BY_CASE
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.s SHOW
addq.w #4,%sp
moveq #1,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w BY_IF
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
moveq #7,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w BY_IF
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
moveq #1,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w WITH_RETURN
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
clr.w (-4,%fp)
move.w #2,(-2,%fp)
move.l (-4,%fp),-(%sp)
bsr.w WITH_RETURN
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW2
addq.w #4,%sp
moveq #9,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w WITH_RETURN
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
clr.w (-4,%fp)
move.w #3,(-2,%fp)
move.l (-4,%fp),-(%sp)
bsr.w FIELD_AFTER
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW2
addq.w #4,%sp
move.w #2,(-2,%fp)
move.l (-4,%fp),-(%sp)
bsr.w WHOLE_AFTER
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW2
addq.w #4,%sp
moveq #5,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w CALL_AFTER
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
moveq #4,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w CALL_AFTER
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
moveq #3,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w NESTED
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
moveq #8,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
bsr.w NESTED
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW
addq.w #4,%sp
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.w LOOPED
addq.w #4,%sp
move.l %d0,-(%sp)
bsr.w SHOW2
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.RECORD_RESULT_ARMS","aw",@nobits
.balign 4
.Ldata:
.space 4
