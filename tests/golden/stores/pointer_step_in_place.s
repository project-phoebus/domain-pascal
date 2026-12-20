.text
.globl STEP
STEP:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
addq.l #1,(%a0)
subq.w #1,(%a1)
unlk %fp
rts
.balignw 4,0x2048
