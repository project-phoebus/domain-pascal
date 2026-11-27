.text
G:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d2
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
cmp.w (%a5),%d2
seq %d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl OR_OF_CALLS
OR_OF_CALLS:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w #2,(%a5)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s G
addq.w #4,%sp
move.b %d0,(-2,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
bsr.s G
addq.w #4,%sp
or.b (-2,%fp),%d0
move.b %d0,(-2,%fp)
subq.l #2,%sp
move.w #3,-(%sp)
bsr.s G
addq.w #4,%sp
or.b (-2,%fp),%d0
bpl.s 1f
subq.l #2,%sp
move.w #0x64,-(%sp)
bra.s 5f
1:
subq.l #2,%sp
move.w #0x65,-(%sp)
5:
jsr (EXEC_$MARK).l
addq.w #4,%sp
2:
clr.w (%a5)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s G
addq.w #4,%sp
move.b %d0,(-2,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
bsr.w G
addq.w #4,%sp
or.b (-2,%fp),%d0
move.b %d0,(-2,%fp)
subq.l #2,%sp
move.w #3,-(%sp)
bsr.w G
addq.w #4,%sp
or.b (-2,%fp),%d0
bmi.s 3f
subq.l #2,%sp
move.w #0xc8,-(%sp)
bra.s 6f
3:
subq.l #2,%sp
move.w #0xc9,-(%sp)
6:
jsr (EXEC_$MARK).l
4:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.OR_OF_CALLS","aw",@nobits
.balign 4
.Ldata:
.space 4
