.text
.globl P
P:
link.w %fp,#0
pea (.Lc0,%pc)
jsr (F).l
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x00cc,0x0001
.balignw 4,0x2048
