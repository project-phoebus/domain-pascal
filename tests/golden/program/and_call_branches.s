.text
.globl AND_CALL_BRANCHES
AND_CALL_BRANCHES:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
pea (.Lc0,%pc)
jsr (G).l
addq.w #4,%sp
tst.b %d0
bpl.s 2f
pea (.Lc1,%pc)
jsr (G).l
addq.w #4,%sp
tst.b %d0
bmi.s 1f
2:
jsr (P).l
1:
pea (.Lc2,%pc)
jsr (G).l
addq.w #4,%sp
tst.b %d0
bpl.s 3f
tst.l (%a5)
ble.s 3f
jsr (P).l
3:
tst.b (4,%a5)
bpl.s 5f
jsr (H).l
cmpi.w #3,%d0
sgt %d2
tst.b %d2
bmi.s 5f
tst.b (4,%a5)
bpl.s 4f
5:
jsr (P).l
4:
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.Lc0:
.short 0x0002
.Lc2:
.short 0x0004
.Lc1:
.short 0x0003
.balignw 4,0x2048
.section ".bss.moddata.AND_CALL_BRANCHES","aw",@nobits
.balign 4
.Ldata:
.space 8
