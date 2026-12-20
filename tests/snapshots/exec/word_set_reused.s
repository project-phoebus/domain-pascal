.text
.globl WSR_$W
WSR_$W:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
btst #9,%d0
beq.s 1f
moveq #1,%d0
bra.s 6f
1:
btst #3,(1,%a0)
beq.s 3f
moveq #2,%d0
bra.s 6f
3:
btst #4,(1,%a0)
beq.s 5f
moveq #3,%d0
bra.s 6f
5:
moveq #4,%d0
6:
unlk %fp
rts
.globl WSR_$L
WSR_$L:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.w %d0
move.w (2,%a0),%d1
btst #12,%d1
beq.s 3f
btst #0,%d1
beq.s 2f
addq.w #5,%d0
2:
move.l (%a0),%d1
btst #19,%d1
beq.s 3f
addq.w #8,%d0
3:
tst.l (%a0)
bpl.s 6f
move.w (2,%a0),%d1
btst #8,%d1
beq.s 6f
btst #0,%d1
beq.s 6f
addq.w #6,%d0
6:
unlk %fp
rts
.globl WSR_$C
WSR_$C:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.w %d0
move.w (%a0),%d1
btst #8,%d1
beq.s 2f
bset #2,(1,%a0)
btst #2,(1,%a0)
beq.s 2f
moveq #1,%d0
2:
btst #2,(1,%a0)
bne.s 3f
bset #1,(1,%a0)
3:
btst #1,(1,%a0)
addq.w #4,%d0
unlk %fp
rts
.balignw 4,0x2048
