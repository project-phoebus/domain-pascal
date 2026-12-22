.text
.globl CHECK
CHECK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
addq.w #1,(0x28,%a5)
move.l (%a0),(-4,%fp)
movea.l (-4,%fp),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl FIRST_DATA
FIRST_DATA:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
clr.l (-8,%fp)
move.l (8,%fp),-(%sp)
bsr.s CHECK
lea (4,%a0),%a1
move.l %a1,(-8,%fp)
addq.w #1,(0x28,%a5)
movea.l %a1,%a0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl PICK
PICK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.b (0xc,%fp),%d0
clr.l (-4,%fp)
move.l (%a0),(-4,%fp)
tst.b %d0
bpl.s 1f
addq.w #1,(0x28,%a5)
clr.l (-4,%fp)
1:
movea.l (-4,%fp),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl NIL_RESULT_FIRST
NIL_RESULT_FIRST:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
lea (0x14,%a5),%a0
move.l %a0,(%a5)
clr.l (0x14,%a5)
clr.w (0x28,%a5)
clr.l %d2
pea (%a5)
bsr.w FIRST_DATA
addq.w #4,%sp
lea (0x18,%a5),%a1
move.l %a1,%d0
cmpa.l %d0,%a0
bne.s 1f
addq.l #1,%d2
1:
cmpi.w #2,(0x28,%a5)
bne.s 2f
addi.l #0xa,%d2
2:
subq.l #2,%sp
clr.w -(%sp)
pea (%a5)
bsr.s PICK
addq.w #8,%sp
lea (0x14,%a5),%a1
move.l %a1,%d0
cmpa.l %d0,%a0
bne.s 3f
subq.l #2,%sp
st -(%sp)
pea (%a5)
bsr.w PICK
addq.w #8,%sp
cmpa.w #0,%a0
bne.s 3f
addi.l #0x64,%d2
3:
move.l %d2,%d0
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NIL_RESULT_FIRST","aw",@nobits
.balign 4
.Ldata:
.space 44
