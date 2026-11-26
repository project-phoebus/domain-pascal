.text
.globl PS3_$GETP
PS3_$GETP:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PS3_$USE
PS3_$USE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (8,%a5),%d0
add.l (%a0),%d0
move.l %d0,(8,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl PS3_$SUM
PS3_$SUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_STATICS3_DATA","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x00,0x04,0xb0,0x00,0x00,0x00,0x22
.space 4
