.text
.globl MAKE
MAKE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l %d0,(%a5)
move.l #0,(4,%a5)
movea.l %a5,%a0
move.l %a0,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl THROUGH
THROUGH:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.l (0xc,%fp),-(%sp)
movea.l (8,%fp),%a0
jsr (%a0)
movea.l %d0,%a0
moveq #0x64,%d0
add.l %d0,(%a0)
move.l (%a0),%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl PLAIN
PLAIN:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.l (0xc,%fp),-(%sp)
movea.l (8,%fp),%a0
jsr (%a0)
move.l (%a0),%d0
addi.l #0xc8,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl D0P_$RUN
D0P_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),-(%sp)
move.l #MAKE,-(%sp)
bsr.s THROUGH
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl D0P_$PLAIN
D0P_$PLAIN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),-(%sp)
move.l #MAKE,-(%sp)
bsr.s PLAIN
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.D0_RETURN_POINTER","aw",@nobits
.balign 4
.Ldata:
.space 8
