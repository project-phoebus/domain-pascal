.text
.globl P
P:
link.w %fp,#0
pea (.Lc0,%pc)
jsr (SHOW).l
unlk %fp
rts
.Lc0:
.short 0xa987
.balignw 4,0x2048
