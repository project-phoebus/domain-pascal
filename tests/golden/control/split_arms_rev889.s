.text
.globl SHOW
SHOW:
link.w %fp,#0
movem.l %d2-%d4/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0x12,%fp),%d2
move.l (0xe,%fp),%d3
move.w (0xc,%fp),%d4
movea.l (8,%fp),%a2
move.b #0x20,(%a2)
move.b #0x20,(-1,%a2,%d4.w)
pea (%a2)
jsr (START).l
addq.w #4,%sp
move.w %d4,%d0
cmpi.w #6,%d0
bcc.s 1f
add.w %d0,%d0
move.w (8f,%pc,%d0.w),%d0
jmp (8f,%pc,%d0.w)
8:
.short 2f-8b
.short 3f-8b
.short 4f-8b
.short 5f-8b
.short 6f-8b
.short 7f-8b
2:
move.l %d3,%d0
addq.l #1,%d0
move.l %d0,-(%sp)
pea (%a2)
bra.s 10f
3:
move.l %d2,%d0
addq.l #2,%d0
move.l %d0,-(%sp)
pea (%a2)
bra.s 10f
4:
clr.l -(%sp)
move.l %d3,-(%sp)
bra.s 12f
5:
clr.l -(%sp)
move.l %d2,-(%sp)
bra.s 12f
6:
clr.l -(%sp)
move.l %d3,%d0
add.l %d2,%d0
move.l %d0,-(%sp)
12:
pea (%a2)
jsr (PRTINT).l
lea (0xc,%sp),%sp
bra.s 1f
7:
move.l %d3,%d0
sub.l %d2,%d0
move.l %d0,-(%sp)
pea (%a2)
10:
jsr (PRINT_RLEN).l
addq.w #8,%sp
1:
pea (%a2)
jsr (START).l
movem.l (-0x14,%fp),%d2-%d4/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SPLIT_ARMS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
