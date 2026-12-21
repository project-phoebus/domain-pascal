.text
.globl TWO
TWO:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),-(%sp)
jsr (G).l
addq.w #4,%sp
move.l %d0,(-4,%fp)
move.l (0xc,%fp),-(%sp)
jsr (G).l
addq.w #4,%sp
or.l (-4,%fp),%d0
move.l %d0,(%a5)
move.l (0xc,%fp),-(%sp)
jsr (G).l
addq.w #4,%sp
move.l %d0,(-4,%fp)
move.l (8,%fp),-(%sp)
jsr (G).l
and.l (-4,%fp),%d0
move.l %d0,(4,%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.KEPT_SET_RESULT","aw",@nobits
.balign 4
.Ldata:
.space 8
