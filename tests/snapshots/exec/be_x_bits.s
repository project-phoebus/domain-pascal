.text
.globl BX_BITS_$SETS
BX_BITS_$SETS:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w #2,(0xc,%a5)
move.w (0xc,%a5),%d1
ext.l %d1
add.l %d1,%d1
clr.w %d2
bset %d0,%d2
move.w %d2,(-2,%a5,%d1.l)
move.w (0xc,%a5),%d0
ext.l %d0
add.l %d0,%d0
move.w (-2,%a5,%d0.l),%d0
btst #15,%d0
beq.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 5f
1:
subq.l #2,%sp
clr.w -(%sp)
5:
jsr (EXEC_$MARK).l
addq.w #4,%sp
2:
move.w (0xc,%a5),%d0
ext.l %d0
add.l %d0,%d0
move.w (-2,%a5,%d0.l),%d0
tst.b %d0
bpl.s 3f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 6f
3:
subq.l #2,%sp
clr.w -(%sp)
6:
jsr (EXEC_$MARK).l
4:
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.globl BX_BITS_$LSETS
BX_BITS_$LSETS:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w #1,(0xc,%a5)
move.w (0xc,%a5),%d1
ext.l %d1
lsl.l #2,%d1
clr.l %d2
bset %d0,%d2
move.l %d2,(0,%a5,%d1.l)
move.w (0xc,%a5),%d0
ext.l %d0
lsl.l #2,%d0
move.l (0,%a5,%d0.l),%d0
btst #31,%d0
beq.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 5f
1:
subq.l #2,%sp
clr.w -(%sp)
5:
jsr (EXEC_$MARK).l
addq.w #4,%sp
2:
move.w (0xc,%a5),%d0
ext.l %d0
lsl.l #2,%d0
move.l (0,%a5,%d0.l),%d0
btst #15,%d0
beq.s 3f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 6f
3:
subq.l #2,%sp
clr.w -(%sp)
6:
jsr (EXEC_$MARK).l
4:
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BE_X_BITS","aw",@nobits
.balign 4
.Ldata:
.space 16
