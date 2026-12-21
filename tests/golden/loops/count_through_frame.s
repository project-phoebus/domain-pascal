.text
.globl WORDS
WORDS:
link.w %fp,#-8
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (%a5),%d0
subq.w #1,%d0
move.w %d0,(-6,%fp)
bmi.s 1f
move.w (-6,%fp),%d2
moveq #1,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (G).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
move.w (%a5),%d0
subq.w #1,%d0
move.w %d0,(-6,%fp)
bmi.s 4f
move.w (-6,%fp),%d2
.balignw 4,0x2048
5:
subq.l #2,%sp
move.w #5,-(%sp)
jsr (G).l
addq.w #4,%sp
dbf %d2,5b
4:
move.l (-0x14,%fp),%d2
move.l (-0x10,%fp),%d3
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl REGISTERS
REGISTERS:
link.w %fp,#-4
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (X).l,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (G).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movea.l (4,%a5),%a0
move.w (2,%a0),%d0
subq.w #1,%d0
bmi.s 4f
move.w %d0,%d2
moveq #1,%d3
.balignw 4,0x2048
5:
subq.l #2,%sp
move.w %d3,-(%sp)
jsr (G).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,5b
4:
move.l (-0x10,%fp),%d2
move.l (-0xc,%fp),%d3
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.COUNT_THROUGH_FRAME","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x03
.space 6
