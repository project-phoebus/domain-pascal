.text
.globl LSC_$COUNT
LSC_$COUNT:
link.w %fp,#-8
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xc,%fp),%d3
move.w (0xa,%fp),%d0
move.w (8,%fp),%d1
clr.l (4,%a5)
clr.l (8,%a5)
clr.l (0xc,%a5)
clr.l (0x10,%a5)
clr.l (0x14,%a5)
clr.l (0x18,%a5)
clr.l (0x1c,%a5)
clr.l (0x20,%a5)
move.w #0xff,%d2
sub.w %d1,%d2
bcs.s 1f
lsr.w #3,%d2
lea (4,%a5),%a0
bset %d1,(0,%a0,%d2.w)
1:
move.w #0xff,%d2
sub.w %d0,%d2
bcs.s 2f
lsr.w #3,%d2
lea (4,%a5),%a0
bset %d0,(0,%a0,%d2.w)
2:
move.w #0xff,%d2
sub.w %d3,%d2
bcs.s 3f
lsr.w #3,%d2
lea (4,%a5),%a0
bset %d3,(0,%a0,%d2.w)
3:
clr.l %d2
move.w #0xff,%d4
sub.w %d1,%d4
bcs.s 4f
lsr.w #3,%d4
lea (4,%a5),%a0
tst.w %d1
btst %d1,(0,%a0,%d4.w)
bls.s 4f
addq.l #4,%d2
4:
move.w #0xff,%d4
sub.w %d0,%d4
bcs.s 5f
lsr.w #3,%d4
lea (4,%a5),%a0
tst.w %d0
btst %d0,(0,%a0,%d4.w)
bls.s 5f
addq.l #2,%d2
5:
move.w #0xff,%d0
sub.w %d3,%d0
bcs.s 6f
lsr.w #3,%d0
lea (4,%a5),%a0
tst.w %d3
btst %d3,(0,%a0,%d0.w)
bls.s 6f
addq.l #1,%d2
6:
move.w %d1,%d0
move.w #0xff,%d1
addq.w #1,%d0
sub.w %d0,%d1
bcs.s 7f
lsr.w #3,%d1
lea (4,%a5),%a0
tst.w %d0
btst %d0,(0,%a0,%d1.w)
bls.s 7f
addi.l #0x64,%d2
7:
move.l %d2,%d0
movem.l (-0x18,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl LSC_$AROUND
LSC_$AROUND:
link.w %fp,#-0x10
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d3
move.l #0x12345678,(%a5)
move.l #0x12345678,(0x24,%a5)
move.l #0x4000000,(4,%a5)
clr.l (8,%a5)
clr.l (0xc,%a5)
clr.l (0x10,%a5)
clr.l (0x14,%a5)
clr.l (0x18,%a5)
clr.l (0x1c,%a5)
move.l #8,(0x20,%a5)
move.w #0xff,%d0
sub.w %d3,%d0
bcs.s 1f
lsr.w #3,%d0
lea (4,%a5),%a0
bset %d3,(0,%a0,%d0.w)
1:
move.w #0xff,%d0
sub.w %d3,%d0
bcs.s 2f
lsr.w #3,%d0
lea (4,%a5),%a0
bclr %d3,(0,%a0,%d0.w)
2:
clr.l %d0
move.w #0xff,%d1
clr.w %d2
.balignw 4,0x2048
4:
move.w #0xff,%d4
sub.w %d2,%d4
bcs.s 6f
lsr.w #3,%d4
lea (4,%a5),%a0
tst.w %d2
btst %d2,(0,%a0,%d4.w)
bls.s 6f
move.w %d2,%d4
ext.l %d4
add.l %d4,%d0
6:
addq.w #1,%d2
dbf %d1,4b
cmpi.l #0xfd,%d0
bne.s 14f
move.l (%a5),%d0
cmp.l (0x24,%a5),%d0
beq.s 9f
moveq #-1,%d0
bra.s 14f
9:
lea (4,%a5),%a0
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
move.w #0xff,%d0
sub.w %d3,%d0
bcs.s 11f
lsr.w #3,%d0
lea (4,%a5),%a0
bset %d3,(0,%a0,%d0.w)
11:
lea (4,%a5),%a0
moveq #7,%d0
.balignw 4,0x2048
13:
tst.l (%a0)+
dbne %d0,13b
bne.s 12f
move.l (%a5),%d0
bra.s 14f
12:
moveq #-2,%d0
14:
movem.l (-0x20,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LARGE_SET_CHECKED","aw",@nobits
.balign 4
.Ldata:
.space 40
