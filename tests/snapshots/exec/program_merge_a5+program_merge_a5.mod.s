.text
.globl PMA_$TAKE
PMA_$TAKE:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
move.w (%a0),%d0
movea.l (0x10,%fp),%a0
muls.w #0x3e8,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
movea.l (0x14,%fp),%a0
add.l %d1,%d0
moveq #0x64,%d1
muls.w (%a0),%d1
movea.l (0x18,%fp),%a0
add.l %d1,%d0
move.w (%a0),%d1
ext.l %d1
add.l %d1,%d0
subq.l #4,%d0
addi.l #0x4d2,%d0
subi.l #0xd2,%d0
subi.l #0x12c,%d0
move.l %d0,(%a5)
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.globl PMA_$SUM
PMA_$SUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_MERGE_A5_DATA","aw",@progbits
.balign 4
.Ldata:
.space 4
