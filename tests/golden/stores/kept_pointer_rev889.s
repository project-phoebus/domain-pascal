.text
.globl SETUP
SETUP:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (%a5),%a0
cmpi.w #0x22,(8,%a0)
bne.s 1f
cmpi.w #0xd0,(0xc,%a0)
bne.s 1f
clr.w (0xa,%a0)
1:
jsr (STEP).l
movea.l (%a5),%a0
move.w #1,(8,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.KEPT_POINTER_REV889","aw",@nobits
.balign 4
.Ldata:
.space 4
