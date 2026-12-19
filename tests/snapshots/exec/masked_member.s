.text
BIT:
link.w %fp,#-4
move.l %d2,-(%sp)
move.b (8,%fp),%d0
move.l (%a5),%d1
add.l %d1,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
move.l %d1,(%a5)
tst.b %d0
bpl.s 1f
addq.l #1,(%a5)
1:
move.l (-8,%fp),%d2
unlk %fp
rts
DONE:
link.w %fp,#-4
pea (%a5)
jsr (EXEC_$LOG_L).l
clr.l (%a5)
unlk %fp
rts
.globl WORDS
WORDS:
link.w %fp,#-0x24
movem.l %d2-%d3/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (%a0),(-0x20,%fp)
movea.l (0xc,%fp),%a1
move.l (%a1),(-0x1c,%fp)
movea.l (0x10,%fp),%a2
move.l (%a2),(-0x18,%fp)
movea.l (0x14,%fp),%a3
move.l (%a3),(-0x14,%fp)
move.l #-0x7ffffdfe,(-8,%fp)
moveq #3,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
subq.w #1,%d0
cmpi.w #4,%d0
bcc.s 4f
add.w %d0,%d0
move.w (9f,%pc,%d0.w),%d0
jmp (9f,%pc,%d0.w)
9:
.short 5f-9b
.short 6f-9b
.short 7f-9b
.short 8f-9b
5:
move.l (-0x20,%fp),(-0xc,%fp)
bra.s 4f
6:
move.l (-0x1c,%fp),(-0xc,%fp)
bra.s 4f
7:
move.l (-0x18,%fp),(-0xc,%fp)
bra.s 4f
8:
move.l (-0x14,%fp),(-0xc,%fp)
4:
move.l (-0xc,%fp),%d0
andi.l #0xffff,%d0
move.w %d0,(-0x10,%fp)
moveq #0x1f,%d0
subq.l #2,%sp
and.w (-0x10,%fp),%d0
move.l (-8,%fp),%d1
btst %d0,%d1
sne %d1
move.b %d1,-(%sp)
bsr.w BIT
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
bsr.w DONE
moveq #3,%d2
moveq #1,%d3
.balignw 4,0x2048
11:
move.w %d3,%d0
subq.w #1,%d0
cmpi.w #4,%d0
bcc.s 13f
add.w %d0,%d0
move.w (18f,%pc,%d0.w),%d0
jmp (18f,%pc,%d0.w)
18:
.short 14f-18b
.short 15f-18b
.short 16f-18b
.short 17f-18b
14:
move.l (-0x20,%fp),(-0xc,%fp)
bra.s 13f
15:
move.l (-0x1c,%fp),(-0xc,%fp)
bra.s 13f
16:
move.l (-0x18,%fp),(-0xc,%fp)
bra.s 13f
17:
move.l (-0x14,%fp),(-0xc,%fp)
13:
moveq #0x1f,%d0
moveq #0x1f,%d1
and.w (-0xa,%fp),%d0
cmp.w %d0,%d1
bcs.s 19f
move.l (-8,%fp),%d1
btst %d0,%d1
bls.s 19f
subq.l #2,%sp
st -(%sp)
bra.s 22f
19:
subq.l #2,%sp
clr.w -(%sp)
22:
bsr.w BIT
addq.w #4,%sp
21:
addq.w #1,%d3
dbf %d2,11b
bsr.w DONE
movem.l (-0x38,%fp),%d2-%d3/%a2-%a3/%a5
unlk %fp
rts
.globl MM_$RUN
MM_$RUN:
link.w %fp,#-0x18
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
pea (.Lc0,%pc)
pea (.Lc1,%pc)
pea (.Lc2,%pc)
pea (.Lc3,%pc)
bsr.w WORDS
lea (0x10,%sp),%sp
move.l #-0x7ffffdfe,(-8,%fp)
moveq #4,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
lsl.w #3,%d0
subq.w #7,%d0
subi.w #0x40,%d0
move.w %d0,(-0xe,%fp)
cmpi.w #2,%d3
bne.s 4f
move.w #0x10,(-0xe,%fp)
4:
moveq #0x1f,%d0
and.w (-0xe,%fp),%d0
move.l (-8,%fp),%d1
btst %d0,%d1
beq.s 5f
subq.l #2,%sp
st -(%sp)
bra.s 12f
5:
subq.l #2,%sp
clr.w -(%sp)
12:
bsr.w BIT
addq.w #4,%sp
6:
addq.w #1,%d3
dbf %d2,2b
bsr.w DONE
moveq #3,%d2
moveq #1,%d3
.balignw 4,0x2048
8:
move.b #0xd,(-0x12,%fp)
move.w %d3,%d0
lsl.w #4,%d0
add.w %d3,%d0
addq.w #3,%d0
move.b %d0,(-0x11,%fp)
moveq #0xf,%d0
and.b (-0x11,%fp),%d0
move.w #0x2060,%d1
btst %d0,%d1
beq.s 10f
subq.l #2,%sp
st -(%sp)
bra.s 13f
10:
subq.l #2,%sp
clr.w -(%sp)
13:
bsr.w BIT
addq.w #4,%sp
11:
addq.w #1,%d3
dbf %d2,8b
bsr.w DONE
move.w #9,(-0xe,%fp)
subq.l #2,%sp
moveq #0x3f,%d0
moveq #0x1f,%d2
and.w (-0xe,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
move.w #0x29,(-0xe,%fp)
subq.l #2,%sp
moveq #0x3f,%d0
moveq #0x1f,%d2
and.w (-0xe,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
subq.l #2,%sp
moveq #0x3f,%d0
moveq #0x1f,%d2
and.w (-0xe,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.w BIT
addq.w #4,%sp
bsr.w DONE
moveq #0x29,%d0
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
moveq #0x1f,%d0
moveq #0x1f,%d2
and.w (-0xa,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
subq.l #2,%sp
moveq #0x3f,%d0
moveq #0x1f,%d2
and.w (-0xa,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
move.l #0x10001,(-0xc,%fp)
subq.l #2,%sp
moveq #0x3f,%d0
moveq #0x1f,%d2
and.w (-0xa,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
subq.l #2,%sp
moveq #0xf,%d0
moveq #0x1f,%d2
and.w (-0xa,%fp),%d0
move.l (-8,%fp),%d1
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
bsr.w DONE
movem.l (-0x24,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0020
.Lc3:
.short 0x000f,0x0009
.Lc2:
.short 0x0001,0x1170
.Lc1:
.short 0xffff,0xffff
.balignw 4,0x2048
.section ".moddata.MM","aw",@progbits
.balign 4
.Ldata:
.space 4
