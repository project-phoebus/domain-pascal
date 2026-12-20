.text
.globl SKIP
SKIP:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
bra.s 2f
.balignw 4,0x2048
1:
subq.w #1,(%a1)
2:
tst.w (%a1)
beq.s 4f
movea.l (%a0),%a2
cmpi.b #0x2c,(%a2)
seq %d0
movea.l (%a0),%a2
cmpi.b #0x20,(%a2)
seq %d1
or.b %d1,%d0
bpl.s 1b
4:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.NOT_OR_REV8_7_127","aw",@progbits
.balign 4
SKIP$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long SKIP
.long 0
.Ldata:
