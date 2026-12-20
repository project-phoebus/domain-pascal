.text
.globl EVEN_BUFFER
EVEN_BUFFER:
link.w %fp,#0
pea (1).w
pea (0xb,%fp)
clr.l -(%sp)
jsr (EMIT_BYTES).l
unlk %fp
rts
.balignw 4,0x2048
