.text
.globl USC_$LONG
USC_$LONG:
link.w %fp,#0
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.w (0x10,%fp),%d2
move.l %d0,%d3
clr.l %d4
add.l %d3,%d3
move.w %d2,%d4
add.l %d4,%d3
cmp.l %d1,%d3
bls.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 3f
1:
subq.l #2,%sp
move.w #2,-(%sp)
3:
jsr (EXEC_$MARK).l
movem.l (-0xc,%fp),%d2-%d4
unlk %fp
rts
.globl USC_$NESTED
USC_$NESTED:
link.w %fp,#0
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
clr.l %d3
clr.l %d4
move.w %d0,%d3
move.w %d1,%d4
add.l %d4,%d3
clr.l %d4
addq.l #4,%d3
move.w %d2,%d4
cmp.l %d4,%d3
bls.s 1f
subq.l #2,%sp
move.w #3,-(%sp)
bra.s 3f
1:
subq.l #2,%sp
move.w #4,-(%sp)
3:
jsr (EXEC_$MARK).l
movem.l (-0xc,%fp),%d2-%d4
unlk %fp
rts
.balignw 4,0x2048
