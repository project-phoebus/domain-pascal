.text
.globl F
F:
link.w %fp,#-4
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a2
cmpi.w #3,(2,%a2)
bne.s 1f
move.w (%a0),%d0
bra.s 8f
1:
move.w (%a2),%d0
8:
subq.w #1,%d0
bmi.s 6f
move.w %d0,%d2
moveq #4,%d3
.balignw 4,0x2048
7:
move.l (0,%a2,%d3.l),-(%sp)
jsr (OUT).l
addq.w #4,%sp
addq.l #4,%d3
dbf %d2,7b
6:
movem.l (-0x14,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.globl G
G:
link.w %fp,#-4
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
move.w (2,%a2),%d0
beq.s 2f
cmpi.w #1,%d0
beq.s 3f
cmpi.w #2,%d0
beq.s 4f
bra.s 5f
2:
pea (1).w
jsr (NAM).l
addq.w #4,%sp
tst.w (%a2)
beq.s 1f
move.w (%a2),%d0
subq.w #1,%d0
moveq #4,%d3
move.w %d0,%d2
.balignw 4,0x2048
7:
move.l (0,%a2,%d3.l),%d0
addq.l #1,%d0
move.l %d0,-(%sp)
jsr (OUT).l
addq.w #4,%sp
addq.l #4,%d3
dbf %d2,7b
bra.s 1f
3:
pea (2).w
bra.s 14f
4:
pea (3).w
14:
jsr (NAM).l
addq.w #4,%sp
tst.w (%a2)
beq.s 1f
move.w (%a2),%d0
subq.w #1,%d0
moveq #4,%d3
move.w %d0,%d2
.balignw 4,0x2048
13:
move.l (0,%a2,%d3.l),-(%sp)
jsr (OUT).l
addq.w #4,%sp
addq.l #4,%d3
dbf %d2,13b
bra.s 1f
5:
pea (4).w
jsr (NAM).l
1:
movem.l (-0x14,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.EQUAL_LOOPS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
