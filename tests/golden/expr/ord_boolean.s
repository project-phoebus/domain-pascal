.text
.globl AS_LONG
AS_LONG:
link.w %fp,#-4
move.b (8,%fp),%d0
clr.l %d1
lsr.b #7,%d0
move.b %d0,%d1
add.l (0xa,%fp),%d1
move.l %d1,%d0
unlk %fp
rts
.globl AS_WORD
AS_WORD:
link.w %fp,#-4
cmpi.w #3,(0xa,%fp)
sgt %d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
add.w (8,%fp),%d1
move.w %d1,%d0
unlk %fp
rts
.balignw 4,0x2048
