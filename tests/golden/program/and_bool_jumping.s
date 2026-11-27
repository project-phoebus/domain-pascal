.text
.globl AND_BOOL_JUMPING
AND_BOOL_JUMPING:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
tst.b (%a5)
bmi.s 1f
tst.b (2,%a5)
bpl.s 1f
jsr (P).l
1:
move.b (%a5),%d0
and.b (2,%a5),%d0
bpl.s 2f
jsr (P).l
2:
move.b (%a5),%d0
and.b (2,%a5),%d0
and.b (4,%a5),%d0
bpl.s 3f
jsr (P).l
3:
move.b (%a5),%d0
or.b (2,%a5),%d0
bmi.s 4f
tst.b (4,%a5)
bpl.s 4f
jsr (P).l
4:
tst.b (%a5)
bpl.s 5f
move.b (2,%a5),%d0
or.b (4,%a5),%d0
or.b (6,%a5),%d0
bpl.s 5f
jsr (P).l
5:
tst.b (%a5)
bpl.s 6f
tst.b (2,%a5)
bmi.s 6f
cmpi.w #3,(8,%a5)
bne.s 6f
jsr (P).l
6:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_BOOL_JUMPING","aw",@nobits
.balign 4
.Ldata:
.space 12
