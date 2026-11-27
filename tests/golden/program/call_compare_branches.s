.text
.globl CALL_COMPARE_BRANCHES
CALL_COMPARE_BRANCHES:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
bra.s 2f
.balignw 4,0x2048
1:
jsr (P).l
2:
jsr (F).l
cmpi.w #1,%d0
seq %d2
tst.b %d2
bmi.s 1b
jsr (F).l
tst.w %d0
sne %d2
tst.b %d2
bpl.s 4f
jsr (P).l
4:
jsr (G).l
tst.l %d0
sne %d2
tst.b %d2
bpl.s 5f
jsr (P).l
5:
.balignw 4,0x2048
6:
jsr (P).l
jsr (G).l
cmpi.l #5,%d0
sge %d2
tst.b %d2
bpl.s 6b
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CALL_COMPARE_BRANCHES","aw",@nobits
.balign 4
.Ldata:
.space 4
