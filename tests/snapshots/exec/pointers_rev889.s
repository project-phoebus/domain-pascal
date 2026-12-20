.text
SETUP:
link.w %fp,#-8
move.l %d3,-(%sp)
move.l %d2,-(%sp)
moveq #3,%d0
moveq #1,%d1
lea (0xc,%a5),%a0
.balignw 4,0x2048
2:
move.l #0,(-0xc,%a0)
move.l #0,(-8,%a0)
move.w %d1,%d2
ext.l %d2
add.l %d2,%d2
move.l %d2,%d3
lsl.l #2,%d3
add.l %d3,%d2
move.l %d2,(-4,%a0)
addq.w #1,%d1
lea (0xc,%a0),%a0
dbf %d0,2b
lea (0xc,%a5),%a0
move.l %a0,(4,%a5)
lea (0x18,%a5),%a0
move.l %a0,(0x10,%a5)
lea (0x24,%a5),%a0
move.l %a0,(0x1c,%a5)
move.l (-0x10,%fp),%d2
move.l (-0xc,%fp),%d3
unlk %fp
rts
ROOT_OF:
movea.l (4,%sp),%a0
bra.s 2f
.balignw 4,0x2048
1:
movea.l (%a0),%a0
2:
tst.l (%a0)
bne.s 1b
movea.l %a0,%a1
movea.l %a1,%a0
rts
JOIN:
link.w %fp,#-4
pea (%a3)
pea (%a2)
move.l %d2,-(%sp)
move.l (0x10,%fp),%d2
movea.l (0xc,%fp),%a3
movea.l (8,%fp),%a2
cmpa.l %a3,%a2
beq.s 2f
pea (%a2)
bsr.s ROOT_OF
addq.w #4,%sp
movea.l %a0,%a2
pea (%a3)
bsr.s ROOT_OF
addq.w #4,%sp
movea.l %a0,%a1
cmpa.l %a1,%a2
beq.s 2f
move.l %a1,(%a2)
move.l (8,%a2),%d0
add.l %d0,(8,%a1)
movea.l %d2,%a0
move.l (8,%a1),(%a0)
2:
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
unlk %fp
rts
.globl PR_$UNION
PR_$UNION:
link.w %fp,#-8
movem.l %d2-%d5/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d3
move.w (8,%fp),%d2
bsr.w SETUP
moveq #2,%d0
move.l %d0,(8,%a5)
moveq #0xa,%d1
move.l %d1,(0x14,%a5)
moveq #0xe,%d4
move.l %d4,(0x20,%a5)
moveq #-1,%d5
move.l %d5,(-4,%fp)
pea (-4,%fp)
move.w %d3,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
move.w %d2,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
bsr.w JOIN
lea (0xc,%sp),%sp
move.l (-4,%fp),%d4
move.w %d2,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
bsr.w ROOT_OF
addq.w #4,%sp
movea.l %a0,%a1
move.w %d3,%d0
movea.l %a1,%a2
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
bsr.w ROOT_OF
addq.w #4,%sp
movea.l %a0,%a1
cmpa.l %a2,%a1
beq.s 1f
moveq #-2,%d4
1:
move.l %d4,%d0
movem.l (-0x20,%fp),%d2-%d5/%a2/%a5
unlk %fp
rts
.globl PR_$TWICE
PR_$TWICE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
add.w %d0,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PR_$THRICE
PR_$THRICE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
add.w %d1,%d1
add.w %d1,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
APPLY:
link.w %fp,#-8
pea (%a2)
movea.l (8,%fp),%a2
cmpa.w #0,%a2
bne.s 1f
moveq #-1,%d0
bra.s 2f
1:
subq.l #2,%sp
move.w (0xc,%fp),-(%sp)
jsr (%a2)
2:
movea.l (-0xc,%fp),%a2
unlk %fp
rts
.globl PR_$THRU
PR_$THRU:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
bne.s 1f
move.l #PR_$TWICE,(-4,%fp)
bra.s 2f
1:
move.l #PR_$THRICE,(-4,%fp)
2:
subq.l #2,%sp
move.w (0xa,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
bsr.s APPLY
movea.l (-0xc,%fp),%a5
unlk %fp
rts
BOTH_NIL:
movea.l (4,%sp),%a0
tst.l (%a0)
seq %d0
movea.l (8,%sp),%a0
tst.l (%a0)
seq %d1
and.b %d1,%d0
rts
.globl PR_$BITS
PR_$BITS:
link.w %fp,#-4
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d3
move.w (8,%fp),%d2
bsr.w SETUP
move.w %d3,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
move.w %d2,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
add.l %d1,%d1
add.l %d1,%d0
pea (-0xc,%a5,%d0.l)
bsr.s BOTH_NIL
move.l (-0x10,%fp),%d2
move.l (-0xc,%fp),%d3
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PR_$WALK
PR_$WALK:
link.w %fp,#-0xc
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w SETUP
clr.w %d0
move.w %d2,%d1
ext.l %d1
lsl.l #2,%d1
move.l %d1,%d2
add.l %d2,%d2
add.l %d2,%d1
lea (-0xc,%a5,%d1.l),%a0
bra.s 2f
.balignw 4,0x2048
1:
movea.l (4,%a0),%a1
move.l #0,(4,%a0)
addq.w #1,%d0
movea.l %a1,%a0
2:
cmpa.w #0,%a0
bne.s 1b
move.l (-0x14,%fp),%d2
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTERS_REV889","aw",@nobits
.balign 4
.Ldata:
.space 48
