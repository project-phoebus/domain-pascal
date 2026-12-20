.text
.globl EB_$FILL_ONCE
EB_$FILL_ONCE:
link.w %fp,#0
jsr (EO_$FILL).l
unlk %fp
rts
.globl EO_$GET
EO_$GET:
link.w %fp,#-4
move.w (8,%fp),%d0
movea.l #EO_$BIG,%a0
ext.l %d0
lsl.l #5,%d0
move.l %d0,%d1
lsl.l #3,%d1
add.l %d1,%d0
lea (0,%a0,%d0.l),%a1
move.l (-0x11c,%a1),%d0
unlk %fp
rts
.globl EO_$PUT
EO_$PUT:
link.w %fp,#0
move.w (8,%fp),%d0
movea.l #EO_$BIG,%a0
ext.l %d0
lsl.l #5,%d0
move.l %d0,%d1
lsl.l #3,%d1
add.l %d1,%d0
lea (0,%a0,%d0.l),%a1
move.l #0x309,(-0x11c,%a1)
unlk %fp
rts
.globl EO_$ADDR
EO_$ADDR:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
movea.l #EO_$RECS,%a0
move.w %d0,%d1
ext.l %d1
lsl.l #2,%d1
move.l %d1,%d2
add.l %d2,%d2
add.l %d2,%d1
lea (-0xc,%a0,%d1.l),%a1
move.l %a1,(%a5)
movea.l %a1,%a0
move.l (4,%a0),%d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.globl EO_$TWO
EO_$TWO:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d1
move.w (0xa,%fp),%d0
move.w %d1,%d2
movea.l #EO_$RECS,%a0
ext.l %d2
lsl.l #2,%d2
move.l %d2,%d3
add.l %d3,%d3
add.l %d3,%d2
lea (-0xc,%a0,%d2.l),%a1
move.l %a1,(%a5)
move.w %d0,%d1
movea.l #EO_$QUITS,%a0
ext.l %d1
lsl.l #2,%d1
move.l %d1,%d2
add.l %d2,%d2
add.l %d2,%d1
lea (-0xc,%a0,%d1.l),%a0
move.l %a0,(4,%a5)
movea.l %a1,%a0
movea.l (4,%a5),%a1
move.l (%a0),%d0
add.l (8,%a1),%d0
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl EO_$AFTER
EO_$AFTER:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
jsr (EO_$FILL).l
move.w %d2,%d0
movea.l #EO_$RECS,%a0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
lea (-0xc,%a0,%d0.l),%a1
move.l %a1,(%a5)
movea.l %a1,%a0
move.l (8,%a0),%d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ELEM_ONCE","aw",@nobits
.balign 4
.Ldata:
.space 8
