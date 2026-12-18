.text
.globl MB_$TEST
MB_$TEST:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d3
move.w (0xa,%fp),%d2
move.w (0xc,%fp),%d1
move.w (0xe,%fp),%d0
move.b %d3,(%a5)
move.b %d2,(1,%a5)
clr.b %d2
bset %d1,%d2
move.b %d2,(2,%a5)
clr.b %d1
bset %d0,%d1
move.b %d1,(3,%a5)
clr.w %d0
clr.w %d1
move.b (1,%a5),%d1
andi.w #0x30,%d1
beq.s 1f
addq.w #1,%d0
1:
clr.w %d1
move.b %d3,%d1
andi.w #0x1f,%d1
beq.s 2f
addq.w #2,%d0
2:
clr.w %d1
move.b %d2,%d1
andi.w #0x60,%d1
beq.s 3f
addq.w #4,%d0
3:
clr.w %d1
move.b (3,%a5),%d1
andi.w #0xf,%d1
beq.s 4f
addq.w #8,%d0
4:
move.w #0xe0,%d1
and.b %d3,%d1
cmpi.w #0xe0,%d1
bne.s 5f
addi.w #0x10,%d0
5:
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.MASKED_BYTES","aw",@nobits
.balign 4
.Ldata:
.space 4
