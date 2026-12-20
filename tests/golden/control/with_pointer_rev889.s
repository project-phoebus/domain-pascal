.text
.globl MAKE_WITH
MAKE_WITH:
link.w %fp,#-0xc
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d3
movea.l (0xc,%fp),%a2
move.l (8,%fp),%d2
tst.l %d3
bne.s 1f
pea (1).w
jsr (BUG).l
addq.w #4,%sp
1:
cmpa.w #0,%a2
bne.s 2f
subq.l #2,%sp
clr.w -(%sp)
clr.l -(%sp)
jsr (MAKE_SRC_LOC).l
addq.w #8,%sp
movea.l %a0,%a2
2:
pea (0x2c).w
jsr (ALLOC_REC).l
movea.l %a0,%a1
move.l %d2,(0x20,%a0)
move.l %a2,(0x24,%a0)
move.l %d3,(0x28,%a0)
movea.l %a1,%a0
movem.l (-0x1c,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.globl MAKE_PLAIN
MAKE_PLAIN:
link.w %fp,#-8
movem.l %d2/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d2
movea.l (0xc,%fp),%a2
movea.l (8,%fp),%a3
cmpa.w #0,%a3
bne.s 1f
pea (1).w
jsr (BUG).l
addq.w #4,%sp
1:
cmpa.w #0,%a2
bne.s 2f
pea (2).w
jsr (BUG).l
addq.w #4,%sp
2:
pea (0x2c).w
jsr (ALLOC_REC).l
move.l %a3,(0x20,%a0)
move.l %a2,(0x28,%a0)
move.l %d2,(%a0)
movem.l (-0x18,%fp),%d2/%a2-%a3/%a5
unlk %fp
rts
.globl CHAIN
CHAIN:
link.w %fp,#-0x14
movem.l %d2/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),(-0x12,%fp)
move.w (-0x12,%fp),-(%sp)
move.w #1,-(%sp)
jsr (ALLOC_REC).l
addq.w #4,%sp
move.l %a0,%d2
move.w (-0x12,%fp),-(%sp)
move.w #2,-(%sp)
jsr (ALLOC_REC).l
addq.w #4,%sp
movea.l %a0,%a4
move.w (-0x12,%fp),-(%sp)
move.w #3,-(%sp)
jsr (ALLOC_REC).l
addq.w #4,%sp
movea.l %a0,%a3
move.w (-0x12,%fp),-(%sp)
move.w #4,-(%sp)
jsr (ALLOC_REC).l
addq.w #4,%sp
movea.l %a0,%a2
pea (1).w
jsr (BUG).l
addq.w #4,%sp
movea.l %d2,%a0
move.l %a4,(0x2c,%a0)
move.l %a3,(0x2c,%a4)
move.l %a2,(0x2c,%a3)
move.l %d2,(0x2c,%a2)
pea (%a2)
pea (%a3)
pea (%a4)
move.l %d2,-(%sp)
jsr (LINK_ALL).l
movem.l (-0x28,%fp),%d2/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WITH_POINTER_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
