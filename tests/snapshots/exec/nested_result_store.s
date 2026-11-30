.text
BAD_SPEC:
link.w %fp,#-8
movea.l (%fp),%a0
clr.b (-8,%a0)
unlk %fp
rts
GET_INPUT:
link.w %fp,#-8
move.w (8,%fp),%d0
st (-8,%fp)
move.w %d0,%d1
bmi.s 4f
1:
cmpi.w #0xa,%d1
ble.s 3f
4:
bsr.s BAD_SPEC
3:
move.b (-8,%fp),%d0
2:
unlk %fp
rts
.globl NESTED_RESULT_STORE
NESTED_RESULT_STORE:
link.w %fp,#0
subq.l #2,%sp
subq.l #2,%sp
move.w #5,-(%sp)
bsr.s GET_INPUT
addq.w #4,%sp
move.b %d0,%d1
ext.w %d1
andi.w #1,%d1
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
subq.l #2,%sp
move.w #-1,-(%sp)
bsr.s GET_INPUT
addq.w #4,%sp
move.b %d0,%d1
ext.w %d1
andi.w #1,%d1
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
subq.l #2,%sp
move.w #0x14,-(%sp)
bsr.s GET_INPUT
addq.w #4,%sp
move.b %d0,%d1
ext.w %d1
andi.w #1,%d1
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.balignw 4,0x2048
