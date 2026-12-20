.text
.globl CWR_$LOCAL
CWR_$LOCAL:
link.w %fp,#-0x30
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l #-1,(-0x10,%fp)
move.l #-1,(-0xc,%fp)
move.l #-1,(-8,%fp)
move.l #-1,(-4,%fp)
lea (-0x10,%fp),%a0
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)
move.l #-0x80000000,(-0x20,%fp)
move.l #1,(-0x1c,%fp)
clr.l (-0x18,%fp)
move.l #8,(-0x14,%fp)
move.l (-0x20,%fp),%d0
not.l %d0
move.l %d0,(-0x20,%fp)
move.l (-0x1c,%fp),%d0
not.l %d0
move.l %d0,(-0x1c,%fp)
move.l (-0x18,%fp),%d0
not.l %d0
move.l %d0,(-0x18,%fp)
move.l (-0x14,%fp),%d0
not.l %d0
move.l %d0,(-0x14,%fp)
clr.l %d2
moveq #0x7f,%d0
clr.w %d1
.balignw 4,0x2048
2:
moveq #0x7f,%d3
sub.w %d1,%d3
bcs.s 4f
lsr.w #3,%d3
lea (-0x10,%fp),%a0
tst.w %d1
btst %d1,(0,%a0,%d3.w)
bls.s 4f
addi.l #0x3e8,%d2
4:
moveq #0x7f,%d3
sub.w %d1,%d3
bcs.s 5f
lsr.w #3,%d3
lea (-0x20,%fp),%a0
tst.w %d1
btst %d1,(0,%a0,%d3.w)
bls.s 5f
addq.l #1,%d2
5:
addq.w #1,%d1
dbf %d0,2b
move.l %d2,%d0
subi.l #0xf,%d0
move.l (-0x3c,%fp),%d2
move.l (-0x38,%fp),%d3
movea.l (-0x34,%fp),%a5
unlk %fp
rts
CLEAR:
movea.l (4,%sp),%a0
lea (4,%a0),%a1
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)
addq.l #1,(%a0)
addq.l #1,(0x10,%a0)
rts
.globl CWR_$POINTER
CWR_$POINTER:
link.w %fp,#-0x10
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l #0x2bb,(%a5)
moveq #6,%d0
move.l %d0,(0x10,%a5)
move.l #-1,(4,%a5)
move.l #-1,(8,%a5)
move.l #-1,(0xc,%a5)
pea (%a5)
bsr.s CLEAR
addq.w #4,%sp
move.l (%a5),%d2
moveq #0x5f,%d0
add.l (0x10,%a5),%d2
clr.w %d1
.balignw 4,0x2048
2:
moveq #0x5f,%d3
sub.w %d1,%d3
bcs.s 4f
lsr.w #3,%d3
lea (4,%a5),%a0
tst.w %d1
btst %d1,(0,%a0,%d3.w)
bls.s 4f
addq.l #1,%d2
4:
addq.w #1,%d1
dbf %d0,2b
move.l %d2,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
movea.l (-0x14,%fp),%a5
unlk %fp
rts
COUNT:
link.w %fp,#-0x14
move.l %d4,-(%sp)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
move.l (8,%fp),%d3
clr.l %d0
moveq #0x1f,%d1
clr.w %d2
.balignw 4,0x2048
2:
moveq #0x1f,%d4
cmp.w %d2,%d4
bcs.s 4f
btst %d2,%d3
bls.s 4f
addq.l #1,%d0
4:
addq.w #1,%d2
dbf %d1,2b
move.l (-0x20,%fp),%d2
move.l (-0x1c,%fp),%d3
move.l (-0x18,%fp),%d4
unlk %fp
rts
.globl CWR_$COMPLEMENT
CWR_$COMPLEMENT:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l #0x3fffff,%d2
move.l %d2,%d0
not.l %d0
move.l %d0,%d2
move.l %d2,-(%sp)
bsr.s COUNT
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl CWR_$PART
CWR_$PART:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l #0x7ff,%d2
move.l %d2,%d0
not.l %d0
andi.l #0x7fffffff,%d0
move.l %d0,%d2
move.l %d2,-(%sp)
bsr.w COUNT
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CLEARED_WALK_REV889","aw",@nobits
.balign 4
.Ldata:
.space 20
