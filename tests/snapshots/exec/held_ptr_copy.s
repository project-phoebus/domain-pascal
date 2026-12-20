.text
.globl PV
PV:
link.w %fp,#-4
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
movea.l %d0,%a0
move.w (%a0),(%a1)
move.w (4,%a0),%d1
add.w %d1,(2,%a0)
move.w (%a0),(4,%a0)
unlk %fp
rts
.globl MANY
MANY:
link.w %fp,#-0x14
movem.l %d2-%d7,-(%sp)
movea.l (8,%fp),%a0
move.l (%a0),%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
movea.l (0x10,%fp),%a0
move.w (%a0),%d2
movea.l (0x14,%fp),%a0
move.w (%a0),%d3
movea.l (0x18,%fp),%a0
move.w (%a0),%d4
movea.l (0x1c,%fp),%a0
move.w (%a0),%d5
movea.l (0x20,%fp),%a0
move.w (%a0),%d6
movea.l (0x24,%fp),%a0
move.l (%a0),%d7
movea.l %d0,%a0
move.w %d1,(%a0)
move.w %d2,%d1
add.w %d3,%d1
move.w %d1,(2,%a0)
move.w %d4,%d1
sub.w (%a0),%d1
move.w %d1,(4,%a0)
move.w %d5,%d1
muls.w %d6,%d1
sub.w (2,%a0),%d1
move.w %d1,(6,%a0)
ext.l %d1
move.w (4,%a0),%d2
add.l %d7,%d1
ext.l %d2
add.l %d2,%d1
move.l %d1,(8,%a0)
movem.l (-0x2c,%fp),%d2-%d7
unlk %fp
rts
.globl HELD_PTR_COPY_$RUN
HELD_PTR_COPY_$RUN:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w #7,(%a5)
move.w #0xa,(2,%a5)
move.w #5,(4,%a5)
clr.w (6,%a5)
clr.l (8,%a5)
pea (-6,%fp)
lea (%a5),%a0
move.l %a0,(-0xc,%fp)
pea (-0xc,%fp)
bsr.w PV
addq.w #8,%sp
move.w (-6,%fp),%d0
cmpi.w #7,%d0
sne %d1
cmpi.w #0xf,(2,%a5)
sne %d2
or.b %d2,%d1
cmpi.w #7,(4,%a5)
sne %d2
or.b %d2,%d1
bpl.s 1f
moveq #-1,%d0
bra.s 2f
1:
pea (.Lc0,%pc)
pea (.Lc1,%pc)
pea (.Lc2,%pc)
pea (.Lc3,%pc)
pea (.Lc4,%pc)
pea (.Lc5,%pc)
pea (.Lc6,%pc)
lea (%a5),%a0
move.l %a0,(-0xc,%fp)
pea (-0xc,%fp)
bsr.w MANY
moveq #0x64,%d0
muls.w (%a5),%d0
add.l (8,%a5),%d0
move.w (6,%a5),%d1
ext.l %d1
add.l %d1,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
add.l %d1,%d0
move.w (4,%a5),%d1
ext.l %d1
add.l %d1,%d0
subi.l #0x14a,%d0
subi.l #0x11,%d0
subi.l #0x12c,%d0
addi.l #0x196,%d0
2:
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.Lc1:
.short 0x0007
.Lc6:
.short 0x0003
.Lc5:
.short 0x0004
.Lc4:
.short 0x0005
.Lc3:
.short 0x0014
.Lc2:
.short 0x0006
.balignw 4,0x2048
.Lc0:
.short 0x0001,0xe078
.balignw 4,0x2048
.section ".bss.moddata.HELD_PTR_COPY","aw",@nobits
.balign 4
.Ldata:
.space 12
