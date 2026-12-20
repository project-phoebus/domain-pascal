.text
.globl SIZE_OF
SIZE_OF:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (2,%a0),%d0
cmpi.w #0x5c,%d0
beq.w 8f
cmpi.w #0x4d,%d0
beq.s 3f
cmpi.w #0x57,%d0
beq.s 3f
cmpi.w #0x56,%d0
beq.s 3f
cmpi.w #0xc8,%d0
beq.s 3f
cmpi.w #0x4e,%d0
beq.s 4f
cmpi.w #0x53,%d0
beq.s 4f
cmpi.w #0x50,%d0
beq.s 4f
cmpi.w #0x54,%d0
beq.s 4f
cmpi.w #0x51,%d0
beq.s 4f
cmpi.w #0x89,%d0
beq.s 5f
cmpi.w #0xc3,%d0
beq.s 5f
cmpi.w #0xa3,%d0
beq.s 5f
cmpi.w #0x58,%d0
beq.s 5f
cmpi.w #0x4f,%d0
beq.s 5f
cmpi.w #0x55,%d0
beq.s 5f
cmpi.w #0x52,%d0
beq.s 5f
cmpi.w #0x5a,%d0
beq.s 6f
cmpi.w #0x59,%d0
beq.s 6f
cmpi.w #0xc6,%d0
beq.s 7f
cmpi.w #0x9c,%d0
beq.s 8f
cmpi.w #0xb0,%d0
beq.s 9f
bra.s 10f
3:
moveq #1,%d0
bra.s 1f
4:
moveq #2,%d0
bra.s 1f
5:
moveq #4,%d0
bra.s 1f
6:
moveq #8,%d0
bra.s 1f
7:
moveq #0x10,%d0
bra.s 1f
8:
clr.l %d0
move.w (0xc,%a0),%d0
bra.s 1f
9:
move.l (8,%a0),%d0
bra.s 1f
10:
clr.l %d0
1:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.MERGED_ARM_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
