.text
.globl VALUE
VALUE:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
tst.b %d0
smi %d0
unlk %fp
rts
.globl VALUE6
VALUE6:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
btst #6,%d0
sne %d0
unlk %fp
rts
.globl BRANCH
BRANCH:
link.w %fp,#-4
clr.w %d0
movea.l (8,%fp),%a0
move.w (%a0),%d1
tst.b %d1
bpl.s 1f
moveq #5,%d0
1:
unlk %fp
rts
.balignw 4,0x2048
