.text
.globl CHS_$CASE
CHS_$CASE:
link.w %fp,#0
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d0
move.b (8,%fp),%d1
move.b %d1,%d2
subi.b #0x20,%d2
move.b %d2,(0x20,%a5)
moveq #0x20,%d1
add.b %d1,(-1,%a5,%d0.w)
move.l (-8,%fp),%d2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl CHS_$DIGITS
CHS_$DIGITS:
link.w %fp,#0
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xe,%fp),%d2
move.w (0xc,%fp),%d1
subq.l #2,%sp
move.l (8,%fp),%d3
move.w %d1,-(%sp)
move.l %d3,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
addi.w #0x30,%d0
move.b %d0,(0x20,%a5)
subq.l #2,%sp
move.w %d2,%d0
ext.l %d0
lsr.l #4,%d0
addi.b #0x30,%d0
move.b %d0,-(%sp)
jsr (PUT).l
move.l (-0xc,%fp),%d2
move.l (-8,%fp),%d3
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CHR_SUM_REV889","aw",@nobits
.balign 4
.Ldata:
.space 36
