.text
.globl PROGRAM_STATICS2
PROGRAM_STATICS2:
link.w %fp,#-4
movem.l %d2-%d6/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.b %d2
pea (6,%a5)
jsr (PS2_$NEXT).l
addq.w #4,%sp
moveq #3,%d3
move.w %d3,%d0
subq.w #1,%d0
bmi.s 1f
move.w %d0,%d4
moveq #1,%d5
.balignw 4,0x2048
2:
moveq #0x64,%d0
muls.w %d5,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (PS2_$ADD).l
addq.w #4,%sp
addq.w #1,%d5
dbf %d4,2b
1:
cmpi.w #3,%d3
bne.s 4f
st %d2
clr.w %d6
move.w %d6,%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
add.w %d3,%d0
move.w %d0,%d6
4:
tst.b %d2
bpl.s 7f
move.w %d6,%d0
move.w %d0,%d1
neg.w %d0
lsl.w #3,%d1
add.w %d1,%d0
addq.w #2,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (PS2_$ADD).l
bra.s 8f
.balignw 4,0x2048
6:
move.w %d1,%d0
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (PS2_$WIDE).l
8:
addq.w #4,%sp
7:
pea (6,%a5)
jsr (PS2_$NEXT).l
addq.w #4,%sp
move.w (6,%a5),%d1
tst.b %d0
bmi.s 6b
movem.l (-0x1c,%fp),%d2-%d6/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PROGRAM_STATICS2","aw",@nobits
.balign 4
.Ldata:
.space 12
