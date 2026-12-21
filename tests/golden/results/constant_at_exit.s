.text
.globl LAST
LAST:
link.w %fp,#-4
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
clr.l (%a0)
tst.w %d0
bmi.s 1f
moveq #1,%d0
move.l %d0,(%a0)
1:
clr.l %d0
unlk %fp
rts
.globl FIRST
FIRST:
link.w %fp,#-4
move.l %d2,-(%sp)
subq.l #2,%sp
move.w (8,%fp),%d2
move.w #1,-(%sp)
jsr (G).l
addq.w #4,%sp
tst.w %d2
bmi.s 1f
subq.l #2,%sp
move.w #2,-(%sp)
jsr (G).l
1:
clr.b %d0
move.l (-8,%fp),%d2
unlk %fp
rts
.globl COMPUTED
COMPUTED:
link.w %fp,#-4
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
clr.l (%a0)
tst.w %d0
bmi.s 1f
move.l (%a0),%d0
addq.l #1,%d0
1:
unlk %fp
rts
.balignw 4,0x2048
