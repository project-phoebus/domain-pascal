.text
.globl P
P:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.b (%a5),%d0
cmpi.b #0x30,%d0
bcs.s 1f
cmpi.b #0x39,%d0
bhi.s 1f
move.w #1,(2,%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PF","aw",@nobits
.balign 4
.Ldata:
.space 4
