.text
WORDS:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
clr.l %d0
move.w (%a0),%d1
subq.w #1,%d1
bmi.s 1f
moveq #4,%d2
.balignw 4,0x2048
2:
movea.l (0,%a0,%d2.l),%a1
move.w (%a1),%d3
addq.l #4,%d2
ext.l %d3
add.l %d3,%d0
dbf %d1,2b
1:
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
UNSIGNED:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xc,%fp),%d2
movea.l (8,%fp),%a0
clr.l %d0
cmp.w (2,%a0),%d2
bhi.s 1f
move.w (2,%a0),%d1
clr.l %d3
sub.w %d2,%d1
move.w %d2,%d3
lsl.l #2,%d3
.balignw 4,0x2048
2:
movea.l (0,%a0,%d3.l),%a1
move.w (%a1),%d2
addq.l #4,%d3
ext.l %d2
add.l %d2,%d0
dbf %d1,2b
1:
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
FARSUM:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xe,%fp),%d2
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
clr.l %d1
cmp.w %d2,%d0
bhi.s 1f
move.w %d2,%d3
sub.w %d0,%d3
move.w %d3,%d2
clr.l %d3
move.w %d0,%d3
lsl.l #2,%d3
.balignw 4,0x2048
2:
add.l (0,%a0,%d3.l),%d1
addq.l #4,%d3
dbf %d2,2b
1:
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
LONGS:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.l (0x10,%fp),%d2
move.l (0xc,%fp),%d0
movea.l (8,%fp),%a1
clr.l %d1
move.l %d0,%d3
move.l %d2,%d0
sub.l %d3,%d0
blt.s 1f
move.l %d3,%d2
lsl.l #2,%d2
move.l %d2,%d3
add.l %d3,%d3
add.l %d3,%d2
.balignw 4,0x2048
2:
move.l %d1,%d3
add.l %d3,%d3
move.l %d3,%d1
lsl.l #2,%d1
add.l %d1,%d3
move.w (0xa,%a1,%d2.l),%d1
ext.l %d1
add.l %d1,%d3
add.l (0xc,%a1,%d2.l),%d3
addi.l #0xc,%d2
move.l %d3,%d1
dbf %d0,2b
clr.w %d0
subq.l #1,%d0
bcc.s 2b
1:
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
WITHS:
link.w %fp,#-0x18
pea (%a2)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.l (0x10,%fp),%d2
move.l (0xc,%fp),%d0
movea.l (8,%fp),%a1
clr.l %d1
move.l %d0,%d3
move.l %d2,%d0
sub.l %d3,%d0
blt.s 1f
move.l %d3,%d2
lsl.l #2,%d2
move.l %d2,%d3
add.l %d3,%d3
add.l %d3,%d2
.balignw 4,0x2048
2:
lea (0,%a1,%d2.l),%a2
move.l %d1,%d3
add.l %d3,%d3
move.l %d3,%d1
lsl.l #2,%d1
add.l %d1,%d3
move.w (0xa,%a2),%d1
ext.l %d1
add.l %d1,%d3
addi.l #0xc,%d2
add.l (0xc,%a2),%d3
move.l %d3,%d1
dbf %d0,2b
clr.w %d0
subq.l #1,%d0
bcc.s 2b
1:
move.l %d1,%d0
move.l (-0x24,%fp),%d2
move.l (-0x20,%fp),%d3
movea.l (-0x1c,%fp),%a2
unlk %fp
rts
UP:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
movea.l (8,%fp),%a1
clr.l %d1
moveq #3,%d0
moveq #0xc,%d2
.balignw 4,0x2048
2:
move.l %d1,%d3
add.l %d3,%d3
move.l %d3,%d1
lsl.l #2,%d1
add.l %d1,%d3
move.w (8,%a1,%d2.l),%d1
ext.l %d1
addi.l #0xc,%d2
add.l %d1,%d3
move.l %d3,%d1
dbf %d0,2b
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
DOWN:
link.w %fp,#-0x14
move.l %d4,-(%sp)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a1
clr.l %d1
move.w %d0,%d2
move.w %d2,%d0
subq.w #1,%d0
bmi.s 1f
.balignw 4,0x2048
2:
move.l %d1,%d3
add.l %d3,%d3
move.l %d3,%d1
lsl.l #2,%d1
add.l %d1,%d3
move.w %d2,%d1
ext.l %d1
lsl.l #2,%d1
move.l %d1,%d4
add.l %d4,%d4
add.l %d4,%d1
move.w (8,%a1,%d1.l),%d1
ext.l %d1
subq.w #1,%d2
add.l %d1,%d3
move.l %d3,%d1
dbf %d0,2b
1:
move.l %d1,%d0
move.l (-0x20,%fp),%d2
move.l (-0x1c,%fp),%d3
move.l (-0x18,%fp),%d4
unlk %fp
rts
BELOW:
link.w %fp,#-0x14
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a1
clr.l %d1
moveq #1,%d2
sub.w %d0,%d2
bmi.s 1f
move.w %d2,%d3
move.w %d0,%d2
ext.l %d2
lsl.l #2,%d2
.balignw 4,0x2048
2:
move.l %d1,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
add.l (0x4c,%a1,%d2.l),%d0
addq.l #4,%d2
move.l %d0,%d1
dbf %d3,2b
1:
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
unlk %fp
rts
AFTER:
link.w %fp,#-0xc
move.l %d4,-(%sp)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.w (0xc,%fp),%d1
movea.l (8,%fp),%a1
clr.l %d0
move.w (%a1),%d2
subq.w #1,%d2
bmi.s 1f
moveq #1,%d3
moveq #4,%d4
.balignw 4,0x2048
2:
movea.l (0,%a1,%d4.l),%a0
cmp.w (2,%a0),%d1
bne.s 4f
movea.l (0,%a1,%d4.l),%a0
move.w %d3,%d0
muls.w (2,%a0),%d0
bra.s 1f
4:
addq.w #1,%d3
addq.l #4,%d4
dbf %d2,2b
1:
move.l (-0x18,%fp),%d2
move.l (-0x14,%fp),%d3
move.l (-0x10,%fp),%d4
unlk %fp
rts
CHAIN:
move.w (4,%sp),%d0
cmpi.w #0x7f,%d0
beq.s 2f
cmpi.w #0x82,%d0
beq.s 2f
cmpi.w #0xea,%d0
beq.s 2f
cmpi.w #0x83,%d0
bne.s 1f
2:
moveq #1,%d0
bra.s 6f
1:
cmpi.w #0x29,%d0
beq.s 5f
cmpi.w #0x28,%d0
bne.s 4f
5:
moveq #2,%d0
bra.s 6f
4:
clr.w %d0
6:
rts
MEMBER:
move.w (4,%sp),%d0
cmpi.w #0x4b,%d0
beq.s 3f
cmpi.w #0xa1,%d0
beq.s 3f
cmpi.w #0x90,%d0
bne.s 1f
3:
st %d0
bra.s 2f
1:
clr.b %d0
2:
rts
.globl LOOPS_$RUN
LOOPS_$RUN:
link.w %fp,#-0xc
movem.l %d2-%d3/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.w #4,(%a5)
move.w #3,(2,%a5)
moveq #3,%d0
moveq #1,%d1
lea (4,%a5),%a0
lea (4,%a5),%a1
lea (0xc,%a5),%a2
lea (4,%a5),%a3
.balignw 4,0x2048
2:
lea (0x54,%a0),%a4
move.l %a4,(0,%a1)
move.w %d1,%d2
add.w %d2,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
move.w %d2,(0x54,%a0)
move.w %d1,%d2
addq.w #1,%d2
move.w %d2,(0x56,%a0)
move.w %d1,(8,%a2)
move.w %d1,(0xa,%a2)
moveq #1,%d3
move.l %d3,(0xc,%a2)
move.w %d1,%d3
ext.l %d3
move.l %d3,%d1
add.l %d1,%d1
add.l %d1,%d3
addq.l #4,%d3
move.l %d3,(0x64,%a3)
move.w %d2,%d1
addq.l #4,%a3
lea (0xc,%a2),%a2
addq.l #4,%a1
addq.l #4,%a0
dbf %d0,2b
moveq #4,%d0
moveq #-2,%d1
lea (-8,%a5),%a0
.balignw 4,0x2048
5:
move.w %d1,%d2
ext.l %d2
addq.l #4,%d2
move.l %d2,(0x4c,%a0)
addq.w #1,%d1
addq.l #4,%a0
dbf %d0,5b
pea (%a5)
bsr.w WORDS
addq.w #4,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #2,-(%sp)
pea (%a5)
bsr.w UNSIGNED
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
lea (0x68,%a5),%a0
move.l %a0,%d2
subi.l #0x27100,%d2
move.l %d2,(-8,%fp)
move.l #-0x63bf63bd,-(%sp)
move.l %d2,-(%sp)
bsr.w FARSUM
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (4).w
pea (1).w
pea (%a5)
bsr.w LONGS
lea (0xc,%sp),%sp
addi.l #0x10a,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (4).w
pea (1).w
pea (%a5)
bsr.w WITHS
lea (0xc,%sp),%sp
addi.l #0x10a,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (%a5)
bsr.w UP
addq.w #4,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #4,-(%sp)
pea (%a5)
bsr.w DOWN
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #-2,-(%sp)
pea (%a5)
bsr.w BELOW
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #5,-(%sp)
pea (%a5)
bsr.w AFTER
addq.w #8,%sp
tst.l %d0
bpl.s 7f
addq.l #1,%d0
7:
asr.l #1,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (%a5)
bsr.w WORDS
addq.w #4,%sp
subi.l #0x49,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #9,-(%sp)
pea (%a5)
bsr.w AFTER
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #0x83,-(%sp)
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d2
subq.l #2,%sp
ext.l %d2
move.w #0x7f,-(%sp)
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
subq.l #2,%sp
ext.l %d1
move.w #0x82,-(%sp)
add.l %d1,%d2
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
subq.l #2,%sp
ext.l %d1
move.w #0xea,-(%sp)
add.l %d1,%d2
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
subq.l #2,%sp
ext.l %d1
move.w #0x28,-(%sp)
add.l %d1,%d2
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
subq.l #2,%sp
ext.l %d1
move.w #0x2a,-(%sp)
add.l %d1,%d2
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
subq.l #2,%sp
ext.l %d1
move.w #0x80,-(%sp)
add.l %d1,%d2
bsr.w CHAIN
addq.w #4,%sp
move.l %d0,%d1
ext.l %d1
add.l %d1,%d2
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
move.w #0x90,-(%sp)
bsr.w MEMBER
addq.w #4,%sp
move.l %d0,%d1
clr.l %d2
lsr.b #7,%d1
subq.l #2,%sp
move.b %d1,%d2
move.w #0x91,-(%sp)
bsr.w MEMBER
addq.w #4,%sp
move.l %d0,%d1
clr.l %d0
lsr.b #7,%d1
move.b %d1,%d0
add.l %d0,%d2
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #2,%sp
clr.w -(%sp)
bsr.w MEMBER
addq.w #4,%sp
clr.l %d1
lsr.b #7,%d0
move.b %d0,%d1
move.l %d1,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x24,%fp),%d2-%d3/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LOOPS_REV889","aw",@nobits
.balign 4
.Ldata:
.space 120
