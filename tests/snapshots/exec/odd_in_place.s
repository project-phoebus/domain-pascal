.text
.globl WORD
WORD:
link.w %fp,#0
movea.l (8,%fp),%a0
btst #0,(1,%a0)
beq.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.Lc1:
.short 0x0000,0x0000
.globl LONG
LONG:
link.w %fp,#0
movea.l (8,%fp),%a0
btst #0,(3,%a0)
bne.s 1f
pea (.Lc1,%pc)
bra.s 3f
1:
pea (.Lc0,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
INNER:
link.w %fp,#-4
movea.l (%fp),%a0
move.w (-2,%a0),%d0
lsr.b #1,%d0
bcc.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),(-2,%fp)
bsr.s INNER
addq.w #1,(-2,%fp)
bsr.s INNER
unlk %fp
rts
.globl BY_SMALL
BY_SMALL:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.l %d0
move.w (%a0),%d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl BY_COLOR
BY_COLOR:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl BY_FLAGS
BY_FLAGS:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
btst #0,(1,%a2)
beq.s 1f
pea (.Lc0,%pc)
bra.s 5f
1:
pea (.Lc1,%pc)
5:
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
2:
move.w (%a2),%d0
btst #8,%d0
beq.s 3f
pea (.Lc0,%pc)
bra.s 6f
3:
pea (.Lc1,%pc)
6:
jsr (EXEC_$LOG_L).l
4:
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl OP_$RUN
OP_$RUN:
link.w %fp,#0
pea (.Lc2,%pc)
bsr.w WORD
addq.w #4,%sp
pea (.Lc3,%pc)
bsr.w WORD
addq.w #4,%sp
pea (.Lc4,%pc)
bsr.w LONG
addq.w #4,%sp
pea (.Lc5,%pc)
bsr.w LONG
addq.w #4,%sp
pea (.Lc6,%pc)
bsr.w OUTER
addq.w #4,%sp
pea (.Lc7,%pc)
bsr.w BY_SMALL
addq.w #4,%sp
pea (.Lc7,%pc)
bsr.w BY_COLOR
addq.w #4,%sp
pea (.Lc7,%pc)
bsr.w BY_FLAGS
unlk %fp
rts
.Lc2:
.short 0x0101
.Lc7:
.short 0x0001
.Lc6:
.short 0x0005
.Lc3:
.short 0x0100
.balignw 4,0x2048
.Lc4:
.short 0x0101,0x0001
.Lc5:
.short 0x0101,0x0100
.balignw 4,0x2048
