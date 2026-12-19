.text
.globl WIDENED
WIDENED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
move.w %d0,%d1
ext.l %d1
add.l %d1,(%a0)
clr.l %d0
move.w (0xa,%a0),%d0
add.l %d0,(4,%a0)
move.w (8,%a0),%d0
ext.l %d0
add.l %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl BYTES
BYTES:
link.w %fp,#0
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
add.b %d0,(0xc,%a0)
unlk %fp
rts
.globl ELEMENT
ELEMENT:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l %d0
move.w (0xa,%fp),%d0
move.w (8,%fp),%d1
move.w %d1,%d2
lsl.w #2,%d2
add.l %d0,(0,%a5,%d2.w)
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ADDMEM","aw",@nobits
.balign 4
.Ldata:
.space 40
