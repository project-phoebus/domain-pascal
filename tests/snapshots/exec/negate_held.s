.text
SHOW:
link.w %fp,#-4
pea (8,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.globl MAG
MAG:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,%d2
sub.w %d1,%d2
bpl.s 1f
neg.w %d2
1:
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
bsr.s SHOW
move.l (-8,%fp),%d2
unlk %fp
rts
.globl MAGL
MAGL:
link.w %fp,#-4
move.l %d2,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.l %d0,%d2
sub.l %d1,%d2
bpl.s 1f
neg.l %d2
1:
move.l %d2,-(%sp)
bsr.s SHOW
move.l (-8,%fp),%d2
unlk %fp
rts
.globl BOTH
BOTH:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d2
addq.w #1,%d2
move.w %d2,%d3
neg.w %d2
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d0,%d0
add.l %d1,%d0
move.l %d0,-(%sp)
bsr.s SHOW
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl NH_$RUN
NH_$RUN:
link.w %fp,#0
move.l #0x30008,-(%sp)
bsr.w MAG
addq.w #4,%sp
move.l #0x80003,-(%sp)
bsr.w MAG
addq.w #4,%sp
move.l #0x11171,-(%sp)
pea (1).w
bsr.s MAGL
addq.w #8,%sp
pea (1).w
move.l #0x11171,-(%sp)
bsr.w MAGL
addq.w #8,%sp
subq.l #2,%sp
move.w #8,-(%sp)
bsr.s BOTH
unlk %fp
rts
.balignw 4,0x2048
