.text
WALK:
link.w %fp,#-8
pea (%a2)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
movea.l (0xe,%fp),%a0
movea.l (0xa,%fp),%a2
move.w (8,%fp),%d0
cmpi.w #3,%d0
bne.s 1f
move.w (%a0),%d0
bra.s 8f
1:
move.w (%a2),%d0
8:
subq.w #1,%d0
bmi.s 6f
move.w %d0,%d2
moveq #2,%d3
.balignw 4,0x2048
7:
subq.l #2,%sp
move.w (0,%a2,%d3.l),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
addq.l #2,%d3
dbf %d2,7b
6:
move.l (-0x14,%fp),%d2
move.l (-0x10,%fp),%d3
movea.l (-0xc,%fp),%a2
unlk %fp
rts
.globl EQ_$F
EQ_$F:
link.w %fp,#-0x34
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xc,%fp),%d0
move.w (0xa,%fp),%d1
moveq #8,%d2
moveq #1,%d3
lea (2,%fp),%a0
.balignw 4,0x2048
2:
moveq #0xa,%d4
add.w %d3,%d4
move.w %d4,(-0x18,%a0)
addq.w #1,%d3
addq.l #2,%a0
dbf %d2,2b
move.w %d0,(-0x18,%fp)
move.w %d1,(-0x30,%fp)
subq.l #2,%sp
pea (-0x30,%fp)
pea (-0x18,%fp)
move.w (8,%fp),-(%sp)
bsr.w WALK
lea (0xa,%sp),%sp
move.w #0x63,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x44,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.EQUAL_LOOPS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
