.text
.globl RCV
RCV:
link.w %fp,#0
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d2
cmpi.w #0xd,%d2
bne.s 1f
move.w (0x16,%a0),%d0
btst #9,%d0
bne.s 6f
btst #3,%d0
beq.s 6f
btst #4,%d0
bne.s 6f
subq.l #2,%sp
move.w #0xa,-(%sp)
bra.s 7f
1:
btst #0,(0x17,%a0)
beq.s 6f
subq.l #2,%sp
move.w %d2,-(%sp)
7:
jsr (PUT).l
6:
move.l (-4,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
