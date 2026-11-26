.text
.globl PCO_$X_VALUE
PCO_$X_VALUE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (0xa,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PCO_DATA","aw",@progbits
.balign 4
.Ldata:
.globl PCO_$A
PCO_$A:
.byte 0x00,0x01
.globl PCO_$B
PCO_$B:
.byte 0x00,0x02
.globl PCO_$C
PCO_$C:
.byte 0x00,0x03
.globl PCO_$D
PCO_$D:
.byte 0x00,0x02
.globl PCO_$E
PCO_$E:
.byte 0x00,0x19
.globl PCO_$X
PCO_$X:
.byte 0x00,0x02
