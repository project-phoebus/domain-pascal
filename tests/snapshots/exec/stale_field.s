.text
.globl NEXT
NEXT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (2,%a0),%d0
ext.l %d0
divs.w #4,%d0
swap %d0
lsl.w #4,%d0
lea (0,%a5,%d0.w),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SETUP
SETUP:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
moveq #5,%d0
moveq #1,%d1
lea (0x10,%a5),%a0
.balignw 4,0x2048
2:
clr.w (-0x10,%a0)
move.w %d1,(-0xe,%a0)
lea (%a5),%a1
move.l %a1,(-0xc,%a0)
addq.w #1,%d1
lea (0x10,%a0),%a0
dbf %d0,2b
lea (0x20,%a5),%a0
move.l %a0,(8,%a5)
lea (0x30,%a5),%a0
move.l %a0,(0xc,%a5)
lea (0x10,%a5),%a0
move.l %a0,(4,%a5)
lea (0x10,%a5),%a0
move.l %a0,(0x14,%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl CHECK
CHECK:
link.w %fp,#-0x18
movem.l %d2-%d3/%a2-%a4,-(%sp)
movea.l (8,%fp),%a2
move.l (0xc,%fp),%d2
clr.w %d3
pea (%a2)
bsr.w NEXT
addq.w #4,%sp
movea.l %a0,%a3
pea (%a3)
bsr.w NEXT
addq.w #4,%sp
movea.l %a0,%a4
pea (%a4)
bsr.w NEXT
addq.w #4,%sp
move.l %a0,(-0x10,%fp)
pea (%a0)
bsr.w NEXT
addq.w #4,%sp
move.l %a0,(-0x14,%fp)
bra.s 2f
.balignw 4,0x2048
1:
pea (%a4)
bsr.w NEXT
addq.w #4,%sp
movea.l %a0,%a3
move.l (-0x10,%fp),-(%sp)
bsr.w NEXT
addq.w #4,%sp
movea.l %a0,%a4
move.l (-0x14,%fp),-(%sp)
bsr.w NEXT
addq.w #4,%sp
move.l %a0,(-0x10,%fp)
pea (%a3)
bsr.w NEXT
addq.w #4,%sp
move.l %a0,(-0x14,%fp)
movea.l (-0x10,%fp),%a0
move.w (%a4),%d0
add.w (%a0),%d0
movea.l (-0x14,%fp),%a0
add.w (%a0),%d0
movea.l %d2,%a0
add.w (%a2),%d0
add.w (%a0),%d0
move.w %d0,(%a3)
movea.l (-0x10,%fp),%a0
add.w (%a0),%d0
movea.l (-0x14,%fp),%a0
add.w (%a0),%d0
movea.l %d2,%a0
add.w (%a2),%d0
add.w (%a0),%d0
move.w %d0,(%a4)
add.w (%a3),%d0
movea.l (-0x14,%fp),%a0
add.w (%a0),%d0
movea.l %d2,%a0
add.w (%a2),%d0
add.w (%a0),%d0
movea.l (-0x10,%fp),%a0
move.w %d0,(%a0)
2:
movea.l (4,%a3),%a0
cmpa.l (4,%a4),%a0
beq.s 1b
move.l (8,%a2),(-4,%fp)
movea.l (-4,%fp),%a0
move.w (2,%a0),%d0
cmpi.w #3,%d0
beq.s 5f
cmpi.w #2,%d0
bne.s 9f
5:
cmp.l (-4,%fp),%d2
bne.s 9f
cmpi.w #3,%d0
bne.s 7f
movea.l (-4,%fp),%a0
movea.l (4,%a0),%a0
cmpi.w #1,(2,%a0)
bne.s 9f
7:
move.l (0xc,%a2),(-4,%fp)
movea.l (-4,%fp),%a0
cmpi.w #4,(2,%a0)
bne.s 9f
cmpa.l %a4,%a3
beq.s 9f
movea.l (-0x10,%fp),%a0
cmpa.l (-0x14,%fp),%a0
beq.s 9f
moveq #1,%d3
9:
move.w %d3,%d0
movem.l (-0x2c,%fp),%d2-%d3/%a2-%a4
unlk %fp
rts
.globl STALE_FIELD_$RUN
STALE_FIELD_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
pea (0x20,%a5)
pea (%a5)
bsr.w CHECK
ext.l %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl WALK
WALK:
link.w %fp,#-8
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a2
clr.w %d2
tst.w (%a2)
beq.s 1f
pea (%a2)
bsr.w NEXT
addq.w #4,%sp
move.w (%a0),(%a2)
1:
movea.l (4,%a2),%a0
move.w (2,%a0),%d0
cmpi.w #2,%d0
bne.s 3f
movea.l (8,%a2),%a2
movea.l (4,%a2),%a0
move.w (2,%a0),%d0
cmpi.w #1,%d0
bne.s 3f
pea (%a2)
bsr.w NEXT
move.w (%a0),%d2
addq.w #5,%d2
add.w (%a2),%d2
3:
move.w %d2,%d0
movem.l (-0x10,%fp),%d2/%a2
unlk %fp
rts
.globl STALE_FIELD_$WALK
STALE_FIELD_$WALK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
pea (%a5)
bsr.s WALK
ext.l %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl STAT
STAT:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (4,%a0),(0x60,%a5)
movea.l (0x60,%a5),%a1
move.w (2,%a1),%d0
movea.l (8,%a0),%a1
tst.w (%a1)
bne.s 1f
move.w %d0,%d1
add.w %d1,%d1
move.w %d1,%d0
1:
move.l %a0,(0x60,%a5)
move.w (2,%a0),%d1
add.w %d1,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl STALE_FIELD_$STATIC
STALE_FIELD_$STATIC:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
pea (%a5)
bsr.s STAT
ext.l %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.STALE_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 100
