.text
.globl AND_SET_BRANCHES
AND_SET_BRANCHES:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
btst #1,(1,%a5)
beq.s 1f
move.l (4,%a5),%d0
cmp.l (8,%a5),%d0
ble.s 1f
move.w #2,(0xc,%a5)
1:
btst #2,(1,%a5)
sne %d0
move.l (4,%a5),%d1
cmp.l (8,%a5),%d1
sgt %d1
and.b %d1,%d0
bmi.s 3f
tst.l (8,%a5)
bne.s 2f
3:
move.w #3,(0xc,%a5)
2:
btst #2,(1,%a5)
sne %d0
move.l (4,%a5),%d1
cmp.l (8,%a5),%d1
sgt %d1
and.b %d1,%d0
bmi.s 5f
tst.l (8,%a5)
bne.s 4f
5:
move.w #4,(0xc,%a5)
4:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_SET_BRANCHES","aw",@nobits
.balign 4
.Ldata:
.space 16
