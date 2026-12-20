.text
.globl RTN_PKT
RTN_PKT:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (0xc,%fp),%d2
movea.l (8,%fp),%a0
lea (4,%a0),%a2
bra.s 2f
.balignw 4,0x2048
1:
move.l (-4,%a2),-(%sp)
jsr (FREE).l
addq.w #4,%sp
subi.w #0x400,%d2
addq.l #4,%a2
2:
tst.w %d2
bgt.s 1b
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.globl PUT_CHARS
PUT_CHARS:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
move.w (0xc,%fp),%d2
clr.w %d3
movea.l (8,%fp),%a2
bra.s 2f
.balignw 4,0x2048
1:
move.b (%a2)+,(-4,%fp)
addq.w #1,%d3
subq.l #2,%sp
move.b (-4,%fp),-(%sp)
jsr (PUT).l
addq.w #4,%sp
2:
cmp.w %d2,%d3
blt.s 1b
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl AFTER
AFTER:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a2
move.w (0xc,%fp),%d2
clr.w %d3
.balignw 4,0x2048
1:
addq.w #1,%d3
subq.l #2,%sp
move.b (-1,%a2,%d3.w),-(%sp)
jsr (PUT).l
addq.w #4,%sp
cmp.w %d2,%d3
bne.s 1b
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl LEAVES
LEAVES:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.l (0xc,%fp),%d0
moveq #1,%d1
lea (4,%a0),%a1
.balignw 4,0x2048
1:
cmp.l (-4,%a1),%d0
bne.s 2f
move.w %d1,%d0
ext.l %d0
lsl.l #2,%d0
clr.l (-4,%a0,%d0.l)
bra.s 3f
2:
addq.w #1,%d1
addq.l #4,%a1
bra.s 1b
3:
unlk %fp
rts
.balignw 4,0x2048
