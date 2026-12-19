.text
.globl TAKE
TAKE:
link.w %fp,#-4
move.w (8,%fp),%d0
movea.l #INFO,%a0
move.w %d0,(%a0)
move.w #3,(2,%a0)
clr.l (4,%a0)
unlk %fp
rts
.globl PLAIN
PLAIN:
link.w %fp,#0
move.w (8,%fp),%d0
move.w %d0,(INFO).l
move.w #3,(INFO+2).l
unlk %fp
rts
.globl CHAN
CHAN:
link.w %fp,#0
move.w (8,%fp),%d0
move.w %d0,(CHANS).l
move.w #3,(CHANS+2).l
unlk %fp
rts
.balignw 4,0x2048
