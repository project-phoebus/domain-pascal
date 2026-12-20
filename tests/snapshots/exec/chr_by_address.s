.text
FIRST:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOG_C).l
unlk %fp
rts
FIELD:
link.w %fp,#-4
movea.l (8,%fp),%a0
pea (7,%a0)
bsr.s FIRST
unlk %fp
rts
.globl CBA_$T
CBA_$T:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d2
pea (9,%fp)
bsr.s FIRST
addq.w #4,%sp
move.w %d2,%d0
addq.w #1,%d0
move.w %d0,(-2,%fp)
moveq #0x40,%d0
add.w %d0,(-2,%fp)
pea (-1,%fp)
bsr.s FIRST
addq.w #4,%sp
move.l #0x142,(4,%a5)
pea (%a5)
bsr.s FIELD
addq.w #4,%sp
moveq #0x40,%d0
sub.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CHR_BY_ADDRESS","aw",@nobits
.balign 4
.Ldata:
.space 8
