.text
EACH:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.w (%a5),%d0
subq.w #1,%d0
tst.w %d0
bmi.s 1f
move.w %d0,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,(-6,%fp)
pea (-6,%fp)
jsr (PUT).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl FOR_GUARD_1988
FOR_GUARD_1988:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bsr.s EACH
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_GUARD_1988","aw",@nobits
.balign 4
.Ldata:
.space 4
