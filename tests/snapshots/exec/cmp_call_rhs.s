.text
TWICE:
link.w %fp,#-8
move.l (8,%fp),%d0
add.l %d0,%d0
unlk %fp
rts
P:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d1
move.l (0xc,%fp),%d2
move.l (0x10,%fp),%d0
clr.w (%a5)
move.l %d0,%d3
ble.s 7f
.balignw 4,0x2048
1:
move.l %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
cmp.l %d0,%d3
bgt.s 5f
cmpi.l #3,%d3
bne.s 4f
5:
addq.w #1,(%a5)
4:
subq.l #1,%d3
tst.l %d3
bgt.s 1b
7:
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
Q:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
clr.w (%a5)
move.l %d0,%d2
ble.s 6f
.balignw 4,0x2048
1:
pea (3).w
bsr.s TWICE
addq.w #4,%sp
cmp.l %d2,%d0
slt %d3
tst.b %d3
bpl.s 4f
addq.w #1,(%a5)
4:
subq.l #1,%d2
tst.l %d2
bgt.s 1b
6:
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl CMP_CALL_RHS
CMP_CALL_RHS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
pea (8).w
pea (3).w
pea (2).w
bsr.w P
lea (0xc,%sp),%sp
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
pea (8).w
bsr.s Q
addq.w #4,%sp
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$MARK).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CMP_CALL_RHS","aw",@nobits
.balign 4
.Ldata:
.space 4
