.text
.globl LS_$RESET
LS_$RESET:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (%a5)
moveq #0x10,%d0
clr.w %d1
lea (%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,%d2
addq.w #1,%d2
move.w %d2,(0x44,%a0)
move.w %d2,%d1
lea (0x2e,%a0),%a0
dbf %d0,2b
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.globl LS_$PUSH
LS_$PUSH:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
addq.l #1,(%a5)
move.w (2,%a5),%d1
lsl.w #2,%d1
move.l %d0,(0,%a5,%d1.w)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl LS_$POP
LS_$POP:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (2,%a5),%d0
lsl.w #2,%d0
move.l (0,%a5,%d0.w),%d0
subq.l #1,(%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LS_$DEPTH
LS_$DEPTH:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LS_$TOP_ODD
LS_$TOP_ODD:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
lsr.b #1,%d0
bcc.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LS_$BELOW
LS_$BELOW:
link.w %fp,#-4
move.l (8,%fp),%d0
bpl.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
unlk %fp
rts
.globl LS_$FIELD
LS_$FIELD:
link.w %fp,#-0xc
move.l (8,%fp),%d0
move.w #0x64,(-8,%fp)
move.l %d0,(-6,%fp)
move.w #7,(-2,%fp)
move.w (-8,%fp),%d0
ext.l %d0
add.l (-6,%fp),%d0
unlk %fp
rts
.globl LS_$SIZES
LS_$SIZES:
link.w %fp,#-4
move.w #0x328,%d0
unlk %fp
rts
.globl LS_$BY_ADDR
LS_$BY_ADDR:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
moveq #0x2e,%d1
move.w (2,%a0),%d0
mulu.w %d0,%d1
move.w (0x44,%a5,%d1.w),%d0
addi.w #0x7fb,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl LS_$SUM
LS_$SUM:
link.w %fp,#-0xc
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
clr.w %d1
tst.l %d0
beq.s 1f
move.l %d0,%d2
moveq #1,%d0
subq.l #1,%d2
.balignw 4,0x2048
2:
moveq #0x2e,%d3
mulu.w %d0,%d3
addq.l #1,%d0
add.w (0x44,%a5,%d3.w),%d1
dbf %d2,2b
clr.w %d2
subq.l #1,%d2
bcc.s 2b
1:
move.w %d1,%d0
movem.l (-0x18,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl LS_$MEMBER
LS_$MEMBER:
link.w %fp,#-4
move.l (8,%fp),%d0
move.l #0xaa,%d1
btst %d0,%d1
beq.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LONG_SUBRANGE","aw",@nobits
.balign 4
.Ldata:
.space 852
