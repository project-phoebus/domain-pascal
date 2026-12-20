.text
.globl TWICE
TWICE:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
cmpi.w #0x8e,(2,%a2)
bne.s 4f
movea.l (8,%a2),%a0
cmpi.w #0x8f,(2,%a0)
bne.s 4f
movea.l (0xc,%a2),%a1
cmpi.w #0x90,(2,%a1)
bne.s 4f
movea.l (0xc,%a0),%a0
cmpi.w #0x6e,(2,%a0)
bne.s 4f
pea (%a2)
jsr (OUT).l
4:
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl STORED
STORED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (8,%a0),%a1
cmpi.w #0x8f,(2,%a1)
bne.s 2f
movea.l (0xc,%a0),%a1
cmpi.w #0x90,(2,%a1)
bne.s 2f
clr.l (8,%a1)
movea.l (8,%a0),%a1
move.w #1,(2,%a1)
2:
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl NIBBLE
NIBBLE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w #0xf0,%d0
and.b (%a0),%d0
lsr.w #4,%d0
cmpi.w #3,%d0
bne.s 1f
move.w #0xa,(%a5)
bra.s 3f
1:
cmpi.w #5,%d0
bne.s 3f
move.w #2,(%a5)
3:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FIELD_LOADED_AGAIN","aw",@nobits
.balign 4
.Ldata:
.space 4
