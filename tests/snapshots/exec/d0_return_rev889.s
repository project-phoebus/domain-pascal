.text
.globl FILL
FILL:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d1
move.l (0xc,%fp),%d0
movea.l (8,%fp),%a0
move.l %d0,(%a0)
clr.l (4,%a0)
add.l %d1,(%a0)
move.l %a0,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl PICK
PICK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
beq.s 1f
movea.l %a5,%a0
bra.s 2f
1:
lea (8,%a5),%a0
2:
move.l %a0,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl AGAIN
AGAIN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
pea (0x64).w
move.l (8,%fp),-(%sp)
pea (8,%a5)
bsr.s FILL
movea.l %d0,%a0
move.l %a0,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl NONE
NONE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l #0,%a0
move.l %a0,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl D0R_$ENTRY
D0R_$ENTRY:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
pea (0x64).w
move.l (8,%fp),-(%sp)
pea (%a5)
bsr.w FILL
movea.l %d0,%a0
move.l (%a0),%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl D0R_$EITHER
D0R_$EITHER:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
moveq #0xb,%d0
move.l %d0,(%a5)
moveq #0x16,%d1
move.l %d1,(8,%a5)
move.l (8,%fp),-(%sp)
bsr.w PICK
movea.l %d0,%a0
move.l (%a0),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl D0R_$WRAPPER
D0R_$WRAPPER:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),-(%sp)
bsr.w AGAIN
addq.w #4,%sp
movea.l %d0,%a0
lea (8,%a5),%a1
cmpa.l %a1,%a0
bne.s 1f
move.l (8,%a5),%d0
bra.s 2f
1:
moveq #-1,%d0
2:
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl D0R_$NONE
D0R_$NONE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w NONE
tst.l %d0
bne.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.l %d0
2:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.D0_RETURN_REV889","aw",@nobits
.balign 4
.Ldata:
.space 16
