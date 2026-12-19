.text
.globl GET_COUNT
GET_COUNT:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
move.w (AS_ID).l,%d0
movea.l (0x10,%fp),%a1
lsl.w #2,%d0
move.l (0,%a5,%d0.w),(%a0)
movea.l (8,%fp),%a2
move.w (%a2),%d0
ext.l %d0
move.l %d0,(%a1)
move.l (%a0),(%a1)
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FIRST_ABSOLUTE","aw",@nobits
.balign 4
.Ldata:
.space 232
