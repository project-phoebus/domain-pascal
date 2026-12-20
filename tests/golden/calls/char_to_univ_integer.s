.text
.globl Q
Q:
link.w %fp,#0
pea (.Lc0,%pc)
pea (.Lc1,%pc)
jsr (P).l
unlk %fp
rts
.Lc1:
.short 0x2900
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.balignw 4,0x2048
