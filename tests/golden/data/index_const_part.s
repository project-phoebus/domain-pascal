.text
.globl SHIFT_DOWN
SHIFT_DOWN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
ext.l %d0
lsl.w #2,%d1
lsl.l #2,%d0
move.l (0,%a5,%d1.w),(-4,%a5,%d0.l)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl BY_280
BY_280:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
mulu.w #0x118,%d1
lea (0,%a5,%d1.w),%a0
move.w (0x1522,%a0),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl MASKED
MASKED:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
moveq #0x3f,%d0
moveq #0x54,%d1
and.l (8,%fp),%d0
muls.w %d0,%d1
move.w (0x20,%a5,%d1.l),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl BY_7680
BY_7680:
link.w %fp,#-4
move.w (8,%fp),%d0
muls.w #0x1e00,%d0
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.INDEX_CONST_PART","aw",@nobits
.balign 4
.Ldata:
.space 9888
