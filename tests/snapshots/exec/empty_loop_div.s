.text
.globl ELD_$U
ELD_$U:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
clr.w %d1
move.w %d0,%d2
lsr.w #2,%d2
subq.w #1,%d2
bmi.s 1f
move.w %d2,%d0
.balignw 4,0x2048
2:
addq.w #1,%d1
dbf %d0,2b
1:
move.w %d1,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl ELD_$S
ELD_$S:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
clr.w %d1
move.w %d0,%d2
bpl.s 2f
addq.w #3,%d2
2:
asr.w #2,%d2
subq.w #1,%d2
bmi.s 1f
move.w %d2,%d0
.balignw 4,0x2048
3:
addq.w #1,%d1
dbf %d0,3b
1:
move.w %d1,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl ELD_$L
ELD_$L:
link.w %fp,#-0xc
move.l %d2,-(%sp)
move.l (8,%fp),%d0
clr.w %d1
move.l %d0,%d2
bpl.s 2f
addq.l #3,%d2
2:
asr.l #2,%d2
subq.l #1,%d2
tst.l %d2
bmi.s 1f
.balignw 4,0x2048
3:
addq.w #1,%d1
dbf %d2,3b
clr.w %d2
subq.l #1,%d2
bcc.s 3b
1:
move.w %d1,%d0
move.l (-0x10,%fp),%d2
unlk %fp
rts
.globl ELD_$P
ELD_$P:
link.w %fp,#-8
clr.w %d0
movea.l (8,%fp),%a0
move.w (%a0),%d1
lsr.w #2,%d1
subq.w #1,%d1
bmi.s 1f
.balignw 4,0x2048
2:
addq.w #1,%d0
dbf %d1,2b
1:
unlk %fp
rts
.balignw 4,0x2048
