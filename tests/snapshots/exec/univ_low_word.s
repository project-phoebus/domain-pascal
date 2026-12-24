.text
.globl SHOW
SHOW:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
unlk %fp
rts
.globl UNIV_LOW_WORD
UNIV_LOW_WORD:
link.w %fp,#0
pea (.Lc0,%pc)
bsr.s SHOW
addq.w #4,%sp
pea (.Lc1,%pc)
bsr.s SHOW
unlk %fp
rts
.Lc0:
.short 0xa987
.Lc1:
.short 0x86a0
.balignw 4,0x2048
