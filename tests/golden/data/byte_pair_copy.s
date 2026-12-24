.text
.globl ECC_COPY
ECC_COPY:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (0x28,%a0),(-2,%fp)
pea (-2,%fp)
jsr (USE).l
unlk %fp
rts
.balignw 4,0x2048
