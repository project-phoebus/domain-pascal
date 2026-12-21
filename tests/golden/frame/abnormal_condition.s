.text
LOCALS:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2-%a4,-(%sp)
clr.l (-0xc,%fp)
pea (-8,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
sne %d2
tst.b %d2
bpl.s 1f
tst.l (-0xc,%fp)
beq.s 3f
move.l (-0xc,%fp),-(%sp)
bra.s 4f
1:
jsr (OPEN_IT).l
move.l %d0,(-0xc,%fp)
move.l %d0,-(%sp)
4:
jsr (WORK).l
3:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl ABNORMAL_CONDITION
ABNORMAL_CONDITION:
link.w %fp,#0
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
clr.w (4,%a5)
clr.l (8,%a5)
pea (%a5)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
sne %d2
tst.b %d2
bpl.s 3f
addq.w #1,(4,%a5)
cmpi.w #0x64,(4,%a5)
ble.s 2f
pea (1).w
jsr (WORK).l
addq.w #4,%sp
2:
tst.l (8,%a5)
beq.s 3f
pea (2).w
jsr (WORK).l
addq.w #4,%sp
3:
jsr (OPEN_IT).l
move.l %d0,(8,%a5)
bsr.w LOCALS
pea (3).w
jsr (WORK).l
movem.l (-0x28,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ABNORMAL_CONDITION","aw",@nobits
.balign 4
.Ldata:
.space 12
