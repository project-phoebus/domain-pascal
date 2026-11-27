.text
Q:
link.w %fp,#-0xc
jsr (GET_BUILD_REV).l
cmpi.l #0xa,%d0
bne.s 1f
st (%a5)
bra.s 2f
1:
clr.b (%a5)
2:
jsr (G).l
tst.w %d0
beq.s 3f
jsr (P).l
3:
jsr (P).l
unlk %fp
rts
.globl CALL_RESULT_TWO_STATEMENTS
CALL_RESULT_TWO_STATEMENTS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
bsr.s Q
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CALL_RESULT_TWO_STATEMENTS","aw",@nobits
.balign 4
.Ldata:
.space 4
