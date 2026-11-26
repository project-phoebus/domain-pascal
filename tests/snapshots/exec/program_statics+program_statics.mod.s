.text
.globl PS_$NEXT
PS_$NEXT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
addq.l #1,(%a5)
move.l (4,%a5),%d0
add.l %d0,%d0
move.l %d0,%d1
movea.l (8,%fp),%a0
lsl.l #2,%d1
add.l %d1,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d0
move.l %d0,(4,%a5)
movea.l (0xc,%fp),%a1
move.w (2,%a5),(%a1)
cmpi.l #3,(%a5)
sle %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS_$SEEN
PS_$SEEN:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%a5),%d0
add.l %d0,%d0
move.l %d0,%d1
movea.l (0xc,%fp),%a0
lsl.l #2,%d1
add.l %d1,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d0
move.l %d0,(8,%a5)
movea.l (8,%fp),%a1
movea.l (0x10,%fp),%a2
move.w (%a1),(%a2)
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.globl PS_$SEV
PS_$SEV:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,(0xc,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PS_$KSUM
PS_$KSUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (4,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS_$NSUM
PS_$NSUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS_$FINAL
PS_$FINAL:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (0xc,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_STATICS_DATA","aw",@progbits
.balign 4
.Ldata:
.space 16
