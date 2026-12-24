.text
.globl BEFORE
BEFORE:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
moveq #0x64,%d0
movea.l (%a2),%a0
add.l (8,%a0),%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl DURING
DURING:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
movea.l (%a2),%a0
move.l (8,%a0),%d0
addi.l #0xc8,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl AFTER
AFTER:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
movea.l (%a2),%a0
move.l (8,%a0),%d0
addi.l #0x12c,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl WALK
WALK:
link.w %fp,#-0x14
movem.l %d2/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0x14,%fp),%d0
movea.l (0x10,%fp),%a2
movea.l (0xc,%fp),%a1
movea.l (8,%fp),%a0
move.l (%a1),(-0x10,%fp)
move.l (%a0),%d2
move.l (%a2),(-0xc,%fp)
movea.l %d0,%a3
move.l (%a3),(-8,%fp)
tst.l (-0x10,%fp)
beq.s 1f
move.l %d2,(-0x14,%fp)
pea (-0x14,%fp)
movea.l (-0x10,%fp),%a0
jsr (%a0)
addq.w #4,%sp
1:
tst.l (-0xc,%fp)
beq.s 2f
move.l %d2,(-0x14,%fp)
pea (-0x14,%fp)
movea.l (-0xc,%fp),%a0
jsr (%a0)
addq.w #4,%sp
2:
movea.l %d2,%a0
movea.l (4,%a0),%a3
bra.s 4f
.balignw 4,0x2048
3:
tst.b (0xc,%a3)
bpl.s 6f
move.l %a3,(-4,%fp)
pea (-8,%fp)
pea (-0xc,%fp)
pea (-0x10,%fp)
pea (-4,%fp)
bsr.s WALK
lea (0x10,%sp),%sp
bra.s 8f
6:
tst.l (-0xc,%fp)
beq.s 8f
move.l %a3,(-4,%fp)
pea (-4,%fp)
movea.l (-0xc,%fp),%a0
jsr (%a0)
addq.w #4,%sp
8:
movea.l (%a3),%a3
4:
cmpa.w #0,%a3
bne.s 3b
tst.l (-8,%fp)
beq.s 9f
move.l %d2,(-0x14,%fp)
pea (-0x14,%fp)
movea.l (-8,%fp),%a0
jsr (%a0)
9:
movem.l (-0x24,%fp),%d2/%a2-%a3/%a5
unlk %fp
rts
.globl HELD_BY_ADDRESS
HELD_BY_ADDRESS:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
moveq #3,%d0
moveq #1,%d1
lea (0xe,%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,%d2
ext.l %d2
move.l %d2,(-6,%a0)
move.l #0,(-0xe,%a0)
move.l #0,(-0xa,%a0)
cmpi.w #3,%d1
sne %d2
move.b %d2,(-2,%a0)
addq.w #1,%d1
lea (0xe,%a0),%a0
dbf %d0,2b
lea (0xe,%a5),%a0
move.l %a0,(4,%a5)
lea (0x1c,%a5),%a0
move.l %a0,(0xe,%a5)
lea (0x2a,%a5),%a0
move.l %a0,(0x12,%a5)
pea (.Lc0,%pc)
pea (.Lc1,%pc)
pea (.Lc2,%pc)
movea.l %a5,%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
bsr.w WALK
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.long AFTER
.Lc2:
.long BEFORE
.Lc1:
.long DURING
.balignw 4,0x2048
.section ".bss.moddata.HELD_BY_ADDRESS_REV889","aw",@nobits
.balign 4
.Ldata:
.space 56
