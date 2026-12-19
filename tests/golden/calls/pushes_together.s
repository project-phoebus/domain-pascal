.text
.globl BY_VALUE
BY_VALUE:
link.w %fp,#0
clr.l -(%sp)
move.l #0x10000,-(%sp)
move.w (AS_ID).l,%d0
movea.l #QUIT_EC,%a0
lsl.w #2,%d0
move.w %d0,%d1
add.w %d1,%d1
add.w %d1,%d0
pea (0,%a0,%d0.w)
jsr (P).l
unlk %fp
rts
.globl BY_ADDRESS
BY_ADDRESS:
link.w %fp,#-8
pea (-6,%fp)
pea (-4,%fp)
pea (-2,%fp)
movea.l (8,%fp),%a0
clr.w %d0
move.b (1,%a0),%d0
move.w %d0,(-8,%fp)
pea (-8,%fp)
jsr (Q).l
unlk %fp
rts
.balignw 4,0x2048
