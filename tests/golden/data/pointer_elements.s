.text
.globl PE_$DEREF
PE_$DEREF:
link.w %fp,#0
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,%d2
movea.l #PE_$PORTS,%a0
lsl.w #2,%d2
lea (0,%a0,%d2.w),%a1
movea.l (%a1),%a0
move.w #1,(4,%a0)
move.w %d1,%d0
movea.l #PE_$SOCKS,%a0
lsl.w #2,%d0
lea (0,%a0,%d0.w),%a0
movea.l (-4,%a0),%a0
move.w #2,(4,%a0)
move.l (-4,%fp),%d2
unlk %fp
rts
.globl PE_$WALK
PE_$WALK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
move.w %d0,%d1
lsl.w #2,%d1
lea (0,%a5,%d1.w),%a1
movea.l (0x20,%a1),%a1
bra.s 2f
.balignw 4,0x2048
1:
move.w (4,%a1),%d0
add.w %d0,(%a0)
movea.l (%a1),%a1
2:
cmpa.w #0,%a1
bne.s 1b
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PE_$WALK0
PE_$WALK0:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
move.w %d0,%d1
lsl.w #2,%d1
movea.l (0,%a5,%d1.w),%a1
bra.s 2f
.balignw 4,0x2048
1:
move.w (4,%a1),%d0
add.w %d0,(%a0)
movea.l (%a1),%a1
2:
cmpa.w #0,%a1
bne.s 1b
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PE_$WHOLE
PE_$WHOLE:
link.w %fp,#0
move.w (8,%fp),%d0
movea.l #PE_$PORTS,%a0
move.w %d0,%d1
lsl.w #2,%d1
lea (0,%a0,%d1.w),%a1
move.l (%a1),-(%sp)
jsr (PE_$USE).l
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTER_ELEMENTS","aw",@nobits
.balign 4
.Ldata:
.space 64
