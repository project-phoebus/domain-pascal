.text
.globl PS2_$ADD
PS2_$ADD:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
add.l (%a5),%d0
move.l %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PS2_$WIDE
PS2_$WIDE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (4,%a5),%d0
add.l (%a0),%d0
move.l %d0,(4,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PS2_$NEXT
PS2_$NEXT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
addq.w #1,(8,%a5)
move.w (8,%a5),%d0
movea.l (8,%fp),%a0
lsl.w #2,%d0
move.w %d0,(%a0)
cmpi.w #3,(8,%a5)
sle %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS2_$SUM
PS2_$SUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS2_$WIDE_TOTAL
PS2_$WIDE_TOTAL:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (4,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_STATICS2_DATA","aw",@progbits
.balign 4
.Ldata:
.space 12
