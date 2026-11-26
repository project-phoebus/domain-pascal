.text
.globl PS4_$GET
PS4_$GET:
link.w %fp,#-4
movea.l (8,%fp),%a0
cmpi.l #2,(%a0)
bne.s 1f
clr.l %d0
bra.s 2f
1:
cmpi.l #0xa,(%a0)
ble.s 3f
move.l (%a0),%d0
move.l %d0,%d1
add.l %d1,%d1
bra.s 5f
3:
move.l (%a0),%d0
move.l %d0,%d1
neg.l %d0
lsl.l #3,%d1
5:
add.l %d1,%d0
4:
2:
unlk %fp
rts
.globl PS4_$PUT
PS4_$PUT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
add.l %d0,%d0
move.l %d0,%d1
movea.l (8,%fp),%a0
lsl.l #2,%d1
add.l %d1,%d0
add.l (%a0),%d0
move.l %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PS4_$SUM
PS4_$SUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_STATICS4_DATA","aw",@progbits
.balign 4
.Ldata:
.space 4
