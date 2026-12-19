.text
.globl NEXT
NEXT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #1,-(%sp)
jsr (G).l
addq.l #1,%d0
move.l %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl SIGNED_LONG
SIGNED_LONG:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #1,-(%sp)
jsr (F).l
ext.l %d0
move.l %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl UNSIGNED_LONG
UNSIGNED_LONG:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #1,-(%sp)
jsr (U).l
clr.l %d1
move.w %d0,%d1
move.l %d1,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl ENTRY
ENTRY:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #1,-(%sp)
jsr (F).l
move.w %d0,%d1
lsl.w #2,%d1
clr.l (8,%a5,%d1.w)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PLUS
PLUS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #1,-(%sp)
jsr (F).l
move.w (4,%a5),%d1
add.w %d0,%d1
move.w %d1,(4,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.RESULT_IN_D0","aw",@nobits
.balign 4
.Ldata:
.space 408
