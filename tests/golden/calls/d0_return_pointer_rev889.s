.text
.globl HANG
HANG:
link.w %fp,#0
pea (%a5)
pea (%a3)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a3
pea (8).w
movea.l (0xc,%fp),%a0
jsr (%a0)
move.l %d0,(%a3)
moveq #1,%d0
move.l %d0,(4,%a3)
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.D0_RETURN_POINTER","aw",@nobits
.balign 4
.space 4
.Ldata:
