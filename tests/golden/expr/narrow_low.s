.text
.globl NL_$ARGS
NL_$ARGS:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
subq.l #2,%sp
move.w (2,%a5),%d0
lsl.w #2,%d0
move.w %d0,-(%sp)
jsr (TAKE).l
addq.w #4,%sp
subq.l #2,%sp
move.w (2,%a5),%d0
muls.w (6,%a5),%d0
lsl.w #2,%d0
move.w %d0,-(%sp)
jsr (TAKE).l
addq.w #4,%sp
subq.l #2,%sp
move.w (2,%a5),%d0
addq.w #1,%d0
lsl.w #2,%d0
move.w %d0,-(%sp)
jsr (TAKE).l
addq.w #4,%sp
moveq #0x1f,%d0
subq.l #2,%sp
and.w (6,%a2),%d0
move.w %d0,-(%sp)
jsr (TAKE).l
addq.w #4,%sp
subq.l #2,%sp
move.l (4,%a2),%d0
andi.l #0x3ff,%d0
move.w %d0,-(%sp)
jsr (TAKE).l
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.globl NL_$STORE
NL_$STORE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (2,%a5),%d0
lsl.w #5,%d0
add.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
move.w %d0,(%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NARROW_LOW","aw",@nobits
.balign 4
.Ldata:
.space 8
