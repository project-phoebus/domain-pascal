.text
.globl AND_BRANCHES
AND_BRANCHES:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.b (%a5),%d0
cmpi.b #0x30,%d0
bcs.s 1f
cmpi.b #0x39,%d0
bhi.s 1f
moveq #1,%d1
1:
cmpi.w #1,%d1
beq.s 3f
cmpi.w #2,(4,%a5)
bne.s 2f
3:
move.w #2,(2,%a5)
2:
cmpi.b #0x7a,%d0
beq.s 5f
cmpi.b #0x61,%d0
beq.s 6f
cmpi.b #0x65,%d0
bne.s 4f
6:
5:
move.w #3,(4,%a5)
4:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_BRANCHES","aw",@nobits
.balign 4
.Ldata:
.space 8
