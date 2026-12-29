.text
WIDTH:
link.w %fp,#-0xc
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a2
clr.w %d2
bra.s 2f
.balignw 4,0x2048
1:
subq.l #2,%sp
pea (-6,%fp)
pea (%a2)
move.w #0x102,-(%sp)
jsr (PAS_$READ).l
lea (0xc,%sp),%sp
addq.w #1,%d2
2:
pea (%a2)
jsr (PAS_$EOLN).l
addq.w #4,%sp
tst.b %d0
bpl.s 1b
pea (%a2)
jsr (PAS_$READLN).l
move.w %d2,%d0
movem.l (-0x14,%fp),%d2/%a2
unlk %fp
rts
.globl EOF_TEXT
EOF_TEXT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #3,-(%sp)
pea (.Lc0,%pc)
move.w #5,-(%sp)
pea (.Lc1,%pc)
pea (-1).w
pea (%a5)
move.w #6,-(%sp)
jsr (PAS_$OPEN).l
lea (0x18,%sp),%sp
pea (-1).w
pea (%a5)
jsr (PAS_$RESET).l
addq.w #8,%sp
clr.w (2,%a5)
bra.s 2f
.balignw 4,0x2048
1:
move.w #1,-(%sp)
pea (%a5)
bsr.w WIDTH
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
move.l (-4,%a5),-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l (-4,%a5),-(%sp)
jsr (PAS_$WRITELN).l
addq.w #4,%sp
addq.w #1,(2,%a5)
2:
pea (%a5)
jsr (PAS_$EOF).l
addq.w #4,%sp
tst.b %d0
bpl.s 1b
move.w #1,-(%sp)
pea (2,%a5)
move.l (-4,%a5),-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #6,-(%sp)
pea (.Lc2,%pc)
move.l (-4,%a5),-(%sp)
move.w #3,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l (-4,%a5),-(%sp)
jsr (PAS_$WRITELN).l
addq.w #4,%sp
pea (%a5)
jsr (PAS_$CLOSE).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.Lc1:
.short 0x6e61,0x6d65,0x7300
.Lc2:
.short 0x206c,0x696e,0x6573
.balignw 4,0x2048
.Lc0:
.short 0x4f4c,0x4400
.balignw 4,0x2048
.section ".moddata.EOF_TEXT","aw",@progbits
.balign 4
.long PAS_$OUTPUT
.Ldata:
.space 4
