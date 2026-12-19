.text
.globl PROGRAM_STATICS4
PROGRAM_STATICS4:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #2,%d2
moveq #1,%d0
move.l %d0,(%a5)
.balignw 4,0x2048
2:
pea (%a5)
jsr (PS4_$GET).l
addq.w #4,%sp
move.l %d0,%d3
moveq #0xa,%d0
add.l (%a5),%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (PS4_$GET).l
addq.w #4,%sp
move.l %d0,%d1
tst.l %d3
beq.s 4f
subq.l #2,%sp
move.w #0x3e8,-(%sp)
move.l %d3,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d1,-(%sp)
move.l %d0,-(%sp)
jsr (M$DIS$LLL).l
addq.w #8,%sp
addq.l #5,%d0
subq.l #2,%sp
move.w #0xa,-(%sp)
move.l %d0,-(%sp)
jsr (M$DIS$LLW).l
addq.w #8,%sp
move.l %d0,(0xc,%a5)
pea (0xc,%a5)
jsr (PS4_$PUT).l
addq.w #4,%sp
move.l %d3,(4,%a5)
pea (4,%a5)
jsr (PS4_$PUT).l
addq.w #4,%sp
4:
addq.l #1,(%a5)
dbf %d2,2b
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PROGRAM_STATICS4","aw",@nobits
.balign 4
.Ldata:
.space 16
