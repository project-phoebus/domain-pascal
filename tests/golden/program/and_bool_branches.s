.text
.globl AND_BOOL_BRANCHES
AND_BOOL_BRANCHES:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
btst #1,(1,%a5)
beq.s 1f
tst.b (2,%a5)
bpl.s 1f
move.w #1,(0xa,%a5)
1:
move.b (4,%a5),%d0
not.b %d0
and.b (6,%a5),%d0
or.b (8,%a5),%d0
bpl.s 2f
move.w #2,(0xa,%a5)
2:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_BOOL_BRANCHES","aw",@nobits
.balign 4
.Ldata:
.space 12
