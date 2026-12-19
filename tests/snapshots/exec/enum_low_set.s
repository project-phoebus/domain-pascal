.text
BIT:
link.w %fp,#-4
move.l %d2,-(%sp)
move.b (8,%fp),%d0
move.l (4,%a5),%d1
add.l %d1,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
move.l %d1,(4,%a5)
tst.b %d0
bpl.s 1f
addq.l #1,(4,%a5)
1:
move.l (-8,%fp),%d2
unlk %fp
rts
NEXT_OP:
link.w %fp,#-8
move.w (8,%fp),%d0
addq.w #1,(8,%a5)
addq.w #1,%d0
unlk %fp
rts
PROBE:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w %d0,(2,%a5)
moveq #0x1f,%d1
cmp.w %d0,%d1
bcs.s 1f
move.l #0x78000010,%d1
btst %d0,%d1
bls.s 1f
subq.l #2,%sp
st -(%sp)
bra.s 4f
1:
subq.l #2,%sp
clr.w -(%sp)
4:
bsr.s BIT
3:
unlk %fp
rts
SMALL:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w %d0,(2,%a5)
subq.l #2,%sp
moveq #0x24,%d1
moveq #0x1f,%d2
cmp.w %d0,%d2
btst %d0,%d1
sls %d0
move.b %d0,-(%sp)
bsr.w BIT
move.l (-8,%fp),%d2
unlk %fp
rts
.globl MM_$RUN
MM_$RUN:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #4,-(%sp)
bsr.s PROBE
addq.w #4,%sp
subq.l #2,%sp
move.w #0x1e,-(%sp)
bsr.s PROBE
addq.w #4,%sp
subq.l #2,%sp
move.w #0x1f,-(%sp)
bsr.s PROBE
addq.w #4,%sp
subq.l #2,%sp
move.w #0x24,-(%sp)
bsr.w PROBE
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.w PROBE
addq.w #4,%sp
subq.l #2,%sp
move.w #0x25,-(%sp)
bsr.w PROBE
addq.w #4,%sp
pea (4,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (4,%a5)
subq.l #2,%sp
move.w #3,-(%sp)
bsr.w SMALL
addq.w #4,%sp
subq.l #2,%sp
move.w #2,-(%sp)
bsr.w SMALL
addq.w #4,%sp
subq.l #2,%sp
move.w #0x22,-(%sp)
bsr.w SMALL
addq.w #4,%sp
subq.l #2,%sp
move.w #5,-(%sp)
bsr.w SMALL
addq.w #4,%sp
subq.l #2,%sp
move.w (2,%a5),%d0
moveq #0x48,%d1
moveq #0x1f,%d2
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,-(%sp)
bsr.w BIT
addq.w #4,%sp
pea (4,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #3,-(%sp)
bsr.w NEXT_OP
addq.w #4,%sp
move.w %d0,%d1
moveq #0x1f,%d0
cmp.w %d1,%d0
bcs.s 1f
move.l #0x40000010,%d0
btst %d1,%d0
bls.s 1f
pea (.Lc0,%pc)
bra.s 8f
1:
pea (.Lc1,%pc)
8:
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
3:
subq.l #2,%sp
move.w #0x23,-(%sp)
bsr.w NEXT_OP
addq.w #4,%sp
move.w %d0,%d1
moveq #0x1f,%d0
cmp.w %d1,%d0
bcs.s 4f
move.l #0x40000010,%d0
btst %d1,%d0
bls.s 4f
pea (.Lc0,%pc)
bra.s 9f
4:
pea (.Lc1,%pc)
9:
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
6:
subq.l #2,%sp
move.w #0x1d,-(%sp)
bsr.w NEXT_OP
addq.w #4,%sp
move.w %d0,%d1
moveq #0x1f,%d0
cmp.w %d1,%d0
bcs.s 7f
move.l #0x40000010,%d0
btst %d1,%d0
bls.s 7f
move.w (8,%a5),%d0
move.w %d0,(8,%a5)
7:
move.w (8,%a5),%d0
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.Lc1:
.short 0x0000,0x0000
.balignw 4,0x2048
.section ".moddata.MM","aw",@progbits
.balign 4
.Ldata:
.space 12
