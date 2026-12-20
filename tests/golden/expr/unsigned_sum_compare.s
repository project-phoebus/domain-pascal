.text
.globl NESTED
NESTED:
link.w %fp,#-8
movem.l %d2-%d4/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w (%a0),%d0
move.w (%a1),%d1
movea.l (0x10,%fp),%a2
clr.l %d3
move.w (%a2),%d2
clr.l %d4
move.w %d0,%d3
move.w %d1,%d4
add.l %d4,%d3
clr.l %d4
addq.l #4,%d3
move.w %d2,%d4
cmp.l %d4,%d3
bls.s 1f
move.w #1,(%a5)
1:
movem.l (-0x1c,%fp),%d2-%d4/%a2/%a5
unlk %fp
rts
.globl LONG
LONG:
link.w %fp,#-0xc
movem.l %d2-%d4/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
move.l (%a1),%d1
movea.l (0x10,%fp),%a2
move.l %d0,%d3
move.w (%a2),%d2
clr.l %d4
add.l %d3,%d3
move.w %d2,%d4
add.l %d4,%d3
cmp.l %d1,%d3
bls.s 1f
move.w #1,(%a5)
1:
movem.l (-0x20,%fp),%d2-%d4/%a2/%a5
unlk %fp
rts
.globl DIFF
DIFF:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
move.l (%a1),%d1
move.l %d0,%d2
sub.l %d1,%d2
cmpi.l #8,%d2
ble.s 1f
move.w #1,(%a5)
1:
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.UNSIGNED_SUM_COMPARE","aw",@nobits
.balign 4
.Ldata:
.space 4
