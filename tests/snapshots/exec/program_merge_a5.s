.text
.globl PROGRAM_MERGE_A5
PROGRAM_MERGE_A5:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l #1,(%a5)
move.w #2,(4,%a5)
move.w #3,(6,%a5)
move.w #4,(8,%a5)
pea (8,%a5)
pea (6,%a5)
move.w (4,%a5),%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
add.w (2,%a5),%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
pea (%a5)
pea (%a5)
jsr (PMA_$TAKE).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PROGRAM_MERGE_A5","aw",@nobits
.balign 4
.Ldata:
.space 12
