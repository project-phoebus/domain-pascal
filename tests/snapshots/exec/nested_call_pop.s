.text
.globl H
H:
link.w %fp,#-8
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
move.w (%a2),%d0
ext.l %d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.w (%a3),%d1
ext.l %d1
add.l %d1,%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
move.w (%a2),%d0
cmp.w (%a3),%d0
sgt %d0
movem.l (-0x10,%fp),%a2-%a3
unlk %fp
rts
.globl H3
H3:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
add.l %d0,%d0
move.l %d0,%d1
movea.l (0xc,%fp),%a0
lsl.l #2,%d1
add.l %d1,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d0
add.l %d0,%d0
move.l %d0,%d1
movea.l (0x10,%fp),%a0
lsl.l #2,%d1
add.l %d1,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d0
unlk %fp
rts
.globl G
G:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
ext.l %d0
add.l %d0,%d0
lea (-2,%a5,%d0.l),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl K
K:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l %d0,%d1
add.l %d1,%d1
lea (-2,%a5,%d1.l),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl FIRST
FIRST:
link.w %fp,#-4
move.l (0xa,%fp),-(%sp)
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.s G
addq.w #4,%sp
pea (%a0)
bsr.w H
unlk %fp
rts
.globl LAST
LAST:
link.w %fp,#-4
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.s G
addq.w #4,%sp
pea (%a0)
move.l (0xa,%fp),-(%sp)
bsr.w H
unlk %fp
rts
.globl LONG
LONG:
link.w %fp,#-4
move.l (0xc,%fp),-(%sp)
move.l (8,%fp),-(%sp)
bsr.s K
addq.w #4,%sp
pea (%a0)
bsr.w H
unlk %fp
rts
.globl BOTH
BOTH:
link.w %fp,#-4
move.l (0xc,%fp),-(%sp)
move.w (0xa,%fp),%d0
ext.l %d0
move.l %d0,-(%sp)
bsr.w K
addq.w #4,%sp
pea (%a0)
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.w G
addq.w #4,%sp
pea (%a0)
bsr.w H3
lea (0xc,%sp),%sp
unlk %fp
rts
.globl BRANCH
BRANCH:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d2
beq.s 1f
move.l (0xa,%fp),-(%sp)
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w G
addq.w #4,%sp
pea (%a0)
bsr.w H
bra.s 2f
1:
clr.b %d0
2:
move.l (-8,%fp),%d2
unlk %fp
rts
.globl STORED
STORED:
link.w %fp,#0
move.l (0xe,%fp),-(%sp)
subq.l #2,%sp
move.w (0xc,%fp),-(%sp)
bsr.w G
addq.w #4,%sp
pea (%a0)
bsr.w H
movea.l (8,%fp),%a0
move.b %d0,(%a0)
unlk %fp
rts
.globl RUN
RUN:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
moveq #2,%d0
moveq #1,%d1
lea (2,%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,(-2,%a0)
addq.w #1,%d1
addq.l #2,%a0
dbf %d0,2b
subq.l #2,%sp
pea (%a5)
move.w #2,-(%sp)
bsr.w FIRST
addq.w #8,%sp
move.b %d0,(-4,%fp)
subq.l #2,%sp
pea (%a5)
move.w #2,-(%sp)
bsr.w LAST
addq.w #8,%sp
move.b %d0,(-4,%fp)
pea (2,%a5)
pea (3).w
bsr.w LONG
addq.w #8,%sp
move.b %d0,(-4,%fp)
pea (%a5)
move.l #0x30002,-(%sp)
bsr.w BOTH
addq.w #8,%sp
move.l %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
pea (%a5)
move.w #2,-(%sp)
bsr.w BRANCH
addq.w #8,%sp
move.b %d0,(-4,%fp)
subq.l #2,%sp
pea (%a5)
clr.w -(%sp)
bsr.w BRANCH
addq.w #8,%sp
move.b %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
subq.l #2,%sp
pea (%a5)
move.w #2,-(%sp)
pea (-4,%fp)
bsr.w STORED
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NESTED_CALL_POP","aw",@nobits
.balign 4
.Ldata:
.space 8
