.text
.globl OP
OP:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d1
movea.l (0xa,%fp),%a0
movea.l (0xe,%fp),%a1
clr.w %d0
move.w %d1,%d2
subq.w #1,%d2
cmpi.w #9,%d2
bcc.w 1f
add.w %d2,%d2
move.w (11f,%pc,%d2.w),%d2
jmp (11f,%pc,%d2.w)
11:
.short 2f-11b
.short 3f-11b
.short 4f-11b
.short 5f-11b
.short 6f-11b
.short 7f-11b
.short 8f-11b
.short 9f-11b
.short 10f-11b
2:
clr.w %d0
move.b (1,%a0),%d0
bra.s 18f
3:
clr.w %d0
move.b (1,%a0),%d0
andi.w #3,%d0
18:
or.w %d0,(%a1)
bra.s 16f
4:
moveq #3,%d0
and.b (1,%a1),%d0
or.b %d0,(1,%a0)
bra.s 19f
5:
moveq #-4,%d0
and.b %d0,(1,%a0)
19:
clr.w %d0
move.b (1,%a0),%d0
move.w %d0,(%a1)
bra.s 16f
6:
moveq #-0x10,%d0
and.w %d0,(%a1)
16:
move.w (%a1),%d0
bra.s 1f
7:
clr.w %d1
move.b (1,%a0),%d1
cmp.w (%a1),%d1
bra.s 20f
8:
move.w (%a1),%d1
clr.w %d2
not.w %d1
move.b (1,%a0),%d2
and.w %d2,%d1
20:
bne.s 1f
bra.s 17f
9:
clr.w %d1
move.b (1,%a0),%d1
andi.w #0xc,%d1
beq.s 1f
17:
moveq #1,%d0
bra.s 1f
10:
move.b (1,%a1),%d0
and.b (1,%a0),%d0
move.b %d0,(1,%a0)
clr.w %d0
move.b (1,%a0),%d0
move.w %d0,(%a1)
1:
cmpi.b #0x55,(%a0)
beq.s 15f
moveq #-1,%d0
15:
move.l (-8,%fp),%d2
unlk %fp
rts
.globl SBW_$RUN
SBW_$RUN:
link.w %fp,#-0xc
movem.l %d2-%d5,-(%sp)
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d0
move.b #0x55,(-2,%fp)
clr.b (-1,%fp)
moveq #7,%d2
clr.w %d3
.balignw 4,0x2048
2:
move.w %d1,%d4
moveq #1,%d5
ext.l %d4
lsl.l %d3,%d5
and.l %d5,%d4
beq.s 4f
clr.b %d4
bset %d3,%d4
or.b %d4,(-1,%fp)
4:
addq.w #1,%d3
dbf %d2,2b
move.w %d0,(-4,%fp)
subq.l #2,%sp
pea (-4,%fp)
pea (-2,%fp)
move.w (8,%fp),-(%sp)
bsr.w OP
movem.l (-0x1c,%fp),%d2-%d5
unlk %fp
rts
.balignw 4,0x2048
