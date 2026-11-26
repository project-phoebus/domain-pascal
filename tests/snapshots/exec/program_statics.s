.text
.globl PROGRAM_STATICS
PROGRAM_STATICS:
link.w %fp,#0
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.b %d2
clr.w %d3
clr.w (%a5)
bra.s 2f
.balignw 4,0x2048
1:
move.w #1,(%a5)
pea (8,%a5)
pea (4,%a5)
pea (%a5)
jsr (PS_$SEEN).l
lea (0xc,%sp),%sp
cmpi.w #2,%d4
ble.s 4f
moveq #2,%d0
bra.s 5f
4:
moveq #1,%d0
5:
cmp.w %d0,%d3
bge.s 6f
move.w %d0,%d3
6:
tst.b %d2
bpl.s 7f
moveq #9,%d3
7:
2:
pea (4,%a5)
pea (%a5)
jsr (PS_$NEXT).l
addq.w #8,%sp
move.w (4,%a5),%d4
tst.b %d0
bmi.s 1b
move.w %d3,(2,%a5)
pea (2,%a5)
jsr (PS_$SEV).l
movem.l (-0x10,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PROGRAM_STATICS","aw",@nobits
.balign 4
.Ldata:
.space 12
