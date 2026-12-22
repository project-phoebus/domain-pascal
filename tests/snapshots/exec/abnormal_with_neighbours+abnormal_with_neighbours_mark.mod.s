.text
.globl AWN_$MARK
AWN_$MARK:
link.w %fp,#-4
clr.l %d0
unlk %fp
rts
.balignw 4,0x2048
