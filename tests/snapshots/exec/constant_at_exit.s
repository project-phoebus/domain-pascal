.text
.globl CAE_$LAST
CAE_$LAST:
link.w %fp,#-4
move.l %d2,-(%sp)
subq.l #2,%sp
move.w (8,%fp),%d2
move.w #1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
tst.w %d2
bmi.s 1f
subq.l #2,%sp
move.w #2,-(%sp)
jsr (EXEC_$MARK).l
1:
moveq #0x4d,%d0
move.l (-8,%fp),%d2
unlk %fp
rts
.globl CAE_$LOOP
CAE_$LOOP:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
moveq #4,%d1
moveq #1,%d2
.balignw 4,0x2048
2:
cmp.w %d0,%d2
beq.s 4f
addq.w #1,%d2
dbf %d1,2b
subq.l #2,%sp
move.w #3,-(%sp)
jsr (EXEC_$MARK).l
4:
moveq #0x2a,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl CAE_$CASE
CAE_$CASE:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
cmpi.w #4,%d1
bcc.s 1f
add.w %d1,%d1
move.w (6f,%pc,%d1.w),%d1
jmp (6f,%pc,%d1.w)
6:
.short 2f-6b
.short 7f-6b
.short 4f-6b
.short 7f-6b
2:
subq.l #2,%sp
move.w #0xb,-(%sp)
bra.s 8f
4:
subq.l #2,%sp
move.w #0xd,-(%sp)
bra.s 8f
1:
subq.l #2,%sp
move.w #4,-(%sp)
8:
jsr (EXEC_$MARK).l
7:
moveq #5,%d0
unlk %fp
rts
.globl CAE_$ARM
CAE_$ARM:
link.w %fp,#-4
move.w (8,%fp),%d0
bne.s 1f
subq.l #2,%sp
move.w #5,-(%sp)
jsr (EXEC_$MARK).l
1:
moveq #9,%d0
unlk %fp
rts
.balignw 4,0x2048
