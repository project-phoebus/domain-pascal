.text
CHECK:
link.w %fp,#-4
move.l (%a5),%d0
tst.l %d0
beq.s 2f
cmpi.l #0x10,%d0
ble.s 1f
2:
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 4f
1:
subq.l #2,%sp
move.w #2,-(%sp)
4:
jsr (EXEC_$MARK).l
3:
unlk %fp
rts
.globl REDUNDANT_ZERO_TEST
REDUNDANT_ZERO_TEST:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
bsr.s CHECK
moveq #5,%d0
move.l %d0,(%a5)
bsr.s CHECK
moveq #0x11,%d0
move.l %d0,(%a5)
bsr.s CHECK
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.REDUNDANT_ZERO_TEST","aw",@nobits
.balign 4
.Ldata:
.space 4
