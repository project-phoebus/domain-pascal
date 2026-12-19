.text
.globl ZT_$SHIFT
ZT_$SHIFT:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d1
move.w (0xc,%fp),%d0
clr.w %d2
move.l %d1,%d3
bpl.s 1f
addq.l #3,%d3
1:
asr.l #2,%d3
ble.s 2f
addq.w #1,%d2
2:
move.w %d0,%d1
bpl.s 3f
addq.w #7,%d1
3:
asr.w #3,%d1
ble.s 4f
addi.w #0x10,%d2
4:
move.w %d2,%d0
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
.globl ZT_$AND
ZT_$AND:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d1
move.w (0xa,%fp),%d0
clr.w %d2
move.w %d1,%d3
and.w %d0,%d3
bne.s 1f
addq.w #1,%d2
1:
move.w %d1,%d3
and.w %d0,%d3
ble.s 2f
addq.w #2,%d2
2:
move.w %d1,%d3
and.w %d0,%d3
bpl.s 3f
addi.w #0x10,%d2
3:
move.w %d1,%d3
and.w %d0,%d3
ble.s 4f
addi.w #0x20,%d2
4:
move.w %d2,%d0
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl ZT_$REM
ZT_$REM:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d1
move.w (0xc,%fp),%d2
clr.w %d3
subq.l #2,%sp
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
tst.w %d0
bne.s 1f
addq.w #1,%d3
1:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
tst.w %d0
ble.s 2f
addq.w #2,%d3
2:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
tst.w %d0
bpl.s 3f
addi.w #0x10,%d3
3:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
tst.w %d0
ble.s 4f
addi.w #0x20,%d3
4:
move.w %d3,%d0
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
