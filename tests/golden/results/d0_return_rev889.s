.text
.globl ENTRY
ENTRY:
link.w %fp,#-8
pea (%a5)
pea (%a2)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d2
movea.l (8,%fp),%a2
pea (8).w
jsr (ALLOC).l
move.l %d2,(%a0)
move.l %a2,(4,%a0)
move.l %a0,%d0
move.l (-0x14,%fp),%d2
movea.l (-0x10,%fp),%a2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl MOVED
MOVED:
link.w %fp,#-0xc
pea (%a5)
pea (%a2)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (0xc,%fp),%d2
movea.l (8,%fp),%a2
pea (8).w
jsr (ALLOC).l
movea.l %a0,%a1
move.l %a2,(%a0)
move.l %d2,(4,%a0)
movea.l %a1,%a0
move.l (-0x18,%fp),%d2
move.l %a0,%d0
movea.l (-0x14,%fp),%a2
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl CALLER
CALLER:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
move.l %d2,-(%sp)
clr.l -(%sp)
bsr.w ENTRY
movea.l %d0,%a0
move.l %d2,(%a0)
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.D0_RETURN_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
