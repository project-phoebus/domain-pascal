.text
.globl EOF_INPUT
EOF_INPUT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.w (2,%a5)
clr.w (4,%a5)
bra.w 2f
.balignw 4,0x2048
1:
subq.l #2,%sp
pea (.Lc0,%pc)
move.l (-4,%a5),-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
bra.s 5f
.balignw 4,0x2048
4:
subq.l #2,%sp
pea (%a5)
move.l (-8,%a5),-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$READ).l
lea (0xc,%sp),%sp
subq.l #2,%sp
pea (%a5)
move.l (-4,%a5),-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
addq.w #1,(4,%a5)
5:
move.l (-8,%a5),-(%sp)
jsr (PAS_$EOLN).l
addq.w #4,%sp
tst.b %d0
bpl.s 4b
move.l (-8,%a5),-(%sp)
jsr (PAS_$EOLN).l
addq.w #4,%sp
tst.b %d0
bpl.s 7f
subq.l #2,%sp
pea (.Lc1,%pc)
move.l (-4,%a5),-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l (-4,%a5),-(%sp)
jsr (PAS_$WRITELN).l
addq.w #4,%sp
7:
move.l (-8,%a5),-(%sp)
jsr (PAS_$READLN).l
addq.w #4,%sp
addq.w #1,(2,%a5)
2:
move.l (-8,%a5),-(%sp)
jsr (PAS_$EOF).l
addq.w #4,%sp
tst.b %d0
bpl.w 1b
move.l (-8,%a5),-(%sp)
jsr (PAS_$EOF).l
addq.w #4,%sp
tst.b %d0
bpl.s 8f
move.w #1,-(%sp)
pea (2,%a5)
move.l (-4,%a5),-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
pea (.Lc2,%pc)
move.l (-4,%a5),-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #1,-(%sp)
pea (4,%a5)
move.l (-4,%a5),-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l (-4,%a5),-(%sp)
jsr (PAS_$WRITELN).l
8:
movea.l (-4,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x5b00
.Lc2:
.short 0x2000
.Lc1:
.short 0x5d00
.balignw 4,0x2048
.section ".moddata.EOF_INPUT","aw",@progbits
.balign 4
.long PAS_$INPUT
.long PAS_$OUTPUT
.Ldata:
.space 8
