.text
.globl ADJUST
ADJUST:
link.w %fp,#0
pea (%a5)
pea (%a2)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xc,%fp),%d2
movea.l (8,%fp),%a2
move.w (%a2),%d0
cmpi.w #4,%d0
bcc.s 1f
add.w %d0,%d0
move.w (6f,%pc,%d0.w),%d0
jmp (6f,%pc,%d0.w)
6:
.short 2f-6b
.short 3f-6b
.short 4f-6b
.short 5f-6b
2:
move.w #7,(%a2)
subq.l #2,%sp
move.w %d2,-(%sp)
move.l (6,%a2),-(%sp)
bsr.s ADJUST
addq.l #6,%sp
move.w %d2,-(%sp)
move.l (0xa,%a2),-(%sp)
bra.s 7f
3:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l (2,%a2),-(%sp)
bsr.s ADJUST
addq.l #6,%sp
move.w %d2,-(%sp)
move.l (6,%a2),-(%sp)
bsr.s ADJUST
addq.l #6,%sp
move.w %d2,-(%sp)
move.l (0xa,%a2),-(%sp)
bra.s 7f
4:
subq.l #2,%sp
move.w %d2,-(%sp)
move.l (2,%a2),-(%sp)
7:
bsr.s ADJUST
bra.s 1f
5:
move.w %d2,(%a2)
1:
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.TAIL_CALLS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
