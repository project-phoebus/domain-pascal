.text
.globl START
START:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
move.w (2,%a2),%d0
ori.w #0xbf,%d0
move.w %d0,(-2,%fp)
move.w %d0,-(%sp)
move.w (%a2),-(%sp)
jsr (SET_HW_MASK).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
