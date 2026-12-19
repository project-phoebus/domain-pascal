.text
FLRN_$FIND:
link.w %fp,#-0x10
move.l %d2,-(%sp)
move.l (8,%fp),%d0
move.w (0x10,%fp),%d1
move.w %d1,%d2
subq.w #1,%d2
bmi.s 1f
move.w %d2,%d1
clr.w %d2
movea.l (0xc,%fp),%a0
lea (%a0),%a1
.balignw 4,0x2048
2:
movea.l %a1,%a0
cmp.l (%a0),%d0
blt.s 4f
cmp.l (4,%a0),%d0
bgt.s 4f
move.w %d2,%d0
bra.s 5f
4:
addq.w #1,%d2
lea (0xc,%a1),%a1
dbf %d1,2b
1:
moveq #-1,%d0
5:
move.l (-0x14,%fp),%d2
unlk %fp
rts
FLRN_$FIND1:
link.w %fp,#-0x10
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d1
move.w (0x14,%fp),%d2
move.w %d2,%d3
subq.w #1,%d3
bmi.s 1f
move.w %d3,%d2
moveq #1,%d3
movea.l (0x10,%fp),%a0
lea (0xc,%a0),%a1
.balignw 4,0x2048
2:
movea.l %a1,%a0
cmp.l (-8,%a0),%d1
bgt.s 4f
cmp.l (-0xc,%a0),%d0
blt.s 4f
move.w %d3,%d0
bra.s 5f
4:
addq.w #1,%d3
lea (0xc,%a1),%a1
dbf %d2,2b
1:
clr.w %d0
5:
movem.l (-0x18,%fp),%d2-%d3
unlk %fp
rts
FLRN_$FILL:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.l (0xa,%fp),%d1
move.w %d0,%d2
subq.w #1,%d2
bmi.s 1f
movea.l #EXT_$TAB,%a0
move.w %d2,%d0
addq.l #4,%a0
.balignw 4,0x2048
2:
move.l %d1,(-4,%a0)
addq.l #4,%a0
dbf %d0,2b
1:
move.l (-0xc,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
