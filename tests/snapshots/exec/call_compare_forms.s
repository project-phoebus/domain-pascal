.text
.globl WORD_OF
WORD_OF:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (%a5),%d0
add.w (8,%fp),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LONG_OF
LONG_OF:
link.w %fp,#-4
move.w (8,%fp),%d0
ext.l %d0
addi.l #0x186a0,%d0
unlk %fp
rts
.globl PTR_OF
PTR_OF:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
bne.s 1f
suba.l %a0,%a0
bra.s 2f
1:
lea (%a5),%a0
2:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl WORD_CASES
WORD_CASES:
link.w %fp,#-4
movem.l %d2-%d4/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
move.w (0xc,%fp),%d2
subq.l #2,%sp
clr.w -(%sp)
bsr.s WORD_OF
addq.w #4,%sp
cmp.w (2,%a5),%d0
seq %d3
tst.b %d3
bpl.s 1f
addq.l #1,(%a2)
1:
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s WORD_OF
addq.w #4,%sp
cmp.w %d2,%d0
sle %d3
tst.b %d3
bpl.s 2f
addq.l #5,(%a2)
bra.s 3f
2:
moveq #0xa,%d0
add.l %d0,(%a2)
3:
clr.w %d3
bra.s 5f
.balignw 4,0x2048
4:
addq.w #1,%d3
5:
subq.l #2,%sp
move.w %d3,-(%sp)
bsr.w WORD_OF
addq.w #4,%sp
ext.l %d0
move.w %d2,%d1
ext.l %d1
addq.l #3,%d1
cmp.l %d1,%d0
blt.s 4b
cmpi.w #3,%d3
bne.s 7f
moveq #0x64,%d0
add.l %d0,(%a2)
7:
subq.l #2,%sp
clr.w -(%sp)
bsr.w WORD_OF
addq.w #4,%sp
cmp.w %d2,%d0
slt %d4
tst.b %d4
bpl.s 8f
addi.l #0x1388,(%a2)
bra.s 9f
8:
addi.l #0x3e8,(%a2)
9:
move.w %d3,%d0
movem.l (-0x18,%fp),%d2-%d4/%a2/%a5
unlk %fp
rts
.globl CCF_$RUN
CCF_$RUN:
link.w %fp,#-0xc
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (-4,%fp)
subq.l #2,%sp
move.w #7,-(%sp)
pea (-4,%fp)
bsr.w WORD_CASES
addq.w #8,%sp
move.w %d0,%d2
subq.l #2,%sp
move.w #-1,-(%sp)
bsr.w LONG_OF
addq.w #4,%sp
cmp.l (4,%a5),%d0
sge %d3
tst.b %d3
bpl.s 1f
move.l (-4,%fp),%d3
addi.l #0xc350,%d3
bra.s 2f
1:
move.l (-4,%fp),%d3
addi.l #0x2710,%d3
2:
subq.l #2,%sp
clr.w -(%sp)
bsr.w PTR_OF
addq.w #4,%sp
cmpa.w #0,%a0
seq %d4
tst.b %d4
bpl.s 3f
addi.l #0x186a0,%d3
3:
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w PTR_OF
addq.w #4,%sp
cmpa.w #0,%a0
sne %d4
tst.b %d4
bpl.s 4f
addi.l #0xf4240,%d3
4:
cmpi.w #3,%d2
bne.s 5f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w PTR_OF
addq.w #4,%sp
cmpa.w #0,%a0
seq %d2
tst.b %d2
bpl.s 5f
addq.l #7,%d3
5:
move.l %d3,%d0
movem.l (-0x1c,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.CALL_COMPARE_FORMS","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x07,0x00,0x07,0x00,0x01,0x86,0xa0
