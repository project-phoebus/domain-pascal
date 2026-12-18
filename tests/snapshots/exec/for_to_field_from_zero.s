.text
.globl COUNT
COUNT:
link.w %fp,#-8
movea.l (8,%fp),%a0
clr.w (-4,%fp)
clr.w (-6,%fp)
move.w (2,%a0),%d0
bmi.s 1f
move.w %d0,%d0
clr.w %d1
.balignw 4,0x2048
2:
addq.w #1,(-4,%fp)
add.w %d1,(-6,%fp)
addq.w #1,%d1
dbf %d0,2b
1:
cmpi.w #-0x8000,(2,%a0)
bne.s 4f
move.w (2,%a0),(-6,%fp)
4:
move.w #1,-(%sp)
pea (-4,%fp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
subq.l #2,%sp
pea (.Lc0,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.w #1,-(%sp)
pea (-6,%fp)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0xa60,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
unlk %fp
rts
.Lc0:
.short 0x2000
.globl FOR_TO_FIELD_FROM_ZERO_$RUN
FOR_TO_FIELD_FROM_ZERO_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w #7,(%a5)
move.w #-1,(2,%a5)
pea (%a5)
bsr.w COUNT
addq.w #4,%sp
clr.w (2,%a5)
pea (%a5)
bsr.w COUNT
addq.w #4,%sp
move.w #4,(2,%a5)
pea (%a5)
bsr.w COUNT
addq.w #4,%sp
move.w #-0x8000,(2,%a5)
pea (%a5)
bsr.w COUNT
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_TO_FIELD_FROM_ZERO","aw",@nobits
.balign 4
.Ldata:
.space 4
