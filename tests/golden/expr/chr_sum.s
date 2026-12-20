.text
.globl CHS_$CASE
CHS_$CASE:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.b (8,%fp),%d0
move.w (0xa,%fp),%d1
move.b %d0,%d2
subi.b #0x20,%d2
move.b %d2,(0x20,%a5)
moveq #0x20,%d0
add.b %d0,(-1,%a5,%d1.w)
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.globl CHS_$DIGITS
CHS_$DIGITS:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d1
move.w (0xc,%fp),%d2
subq.l #2,%sp
move.w (0xe,%fp),%d3
move.w %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
addi.b #0x30,%d0
move.b %d0,(0x20,%a5)
subq.l #2,%sp
move.w %d3,%d0
ext.l %d0
lsr.l #4,%d0
addi.b #0x30,%d0
move.b %d0,-(%sp)
jsr (PUT).l
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CHR_SUM","aw",@nobits
.balign 4
.Ldata:
.space 36
