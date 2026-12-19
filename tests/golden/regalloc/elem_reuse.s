.text
.globl CHECK
CHECK:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.b (%a1)
move.w (%a0),%d0
lsl.w #5,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
lea (0,%a5,%d0.w),%a0
cmpi.l #5,(0x98,%a0)
beq.s 2f
cmpi.w #7,(0x9c,%a0)
bne.s 1f
2:
st (%a1)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl COPY
COPY:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (6,%a0),%d0
lsl.w #5,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
lea (0,%a5,%d0.w),%a1
move.l (0x98,%a1),(%a0)
move.w (0x9c,%a1),(4,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl CLEAR
CLEAR:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
moveq #7,%d0
.balignw 4,0x2048
2:
move.w %d1,%d2
lsl.w #5,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
lea (0,%a5,%d2.w),%a0
clr.l (0x98,%a0)
move.w #1,(0x9c,%a0)
move.w %d1,%d2
add.w (0x9e,%a0),%d2
move.w %d2,%d1
dbf %d0,2b
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl HELD
HELD:
link.w %fp,#-4
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),-(%sp)
jsr (LOOK).l
addq.w #4,%sp
move.w %d0,%d2
move.w %d2,%d0
lsl.w #5,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
lea (0,%a5,%d0.w),%a2
move.w #1,(0x9c,%a2)
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (LOOK).l
move.w %d0,%d1
move.w %d1,(0x9c,%a2)
movem.l (-0x10,%fp),%d2/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ELEM_REUSE","aw",@nobits
.balign 4
.Ldata:
.space 10240
