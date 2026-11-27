.text
.globl CASE_LABEL_ORDER
CASE_LABEL_ORDER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (%a5),%d0
cmpi.w #0x12c,%d0
beq.s 2f
cmpi.w #7,%d0
beq.s 2f
cmpi.w #0x64,%d0
beq.s 2f
cmpi.w #0x32,%d0
beq.s 3f
bra.s 1f
2:
move.w #1,(2,%a5)
bra.s 1f
3:
move.w #2,(2,%a5)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CASE_LABEL_ORDER","aw",@nobits
.balign 4
.Ldata:
.space 4
