.text
.globl WCO_$TRY
WCO_$TRY:
link.w %fp,#-0x10
movem.l %d2-%d5,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
move.w %d0,%d3
move.w %d1,%d4
move.w %d2,%d5
move.w %d3,%d0
move.w %d4,%d1
ext.l %d1
divs.w #0x10,%d1
swap %d1
lsl.w %d1,%d0
smi %d1
tst.b %d1
bpl.s 1f
pea (1).w
bra.s 11f
1:
clr.l -(%sp)
11:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d3,%d0
move.w %d4,%d1
ext.l %d1
divs.w #0x10,%d1
swap %d1
lsl.w %d1,%d0
bmi.s 3f
pea (1).w
bra.s 12f
3:
clr.l -(%sp)
12:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.w %d0
move.w %d3,%d1
lsl.w #1,%d1
cmp.w %d1,%d0
ble.s 5f
pea (1).w
bra.s 13f
5:
clr.l -(%sp)
13:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d3,%d0
andi.w #-0x8000,%d0
cmp.w %d5,%d0
beq.s 7f
pea (1).w
bra.s 14f
7:
clr.l -(%sp)
14:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d3,%d0
andi.w #-0x8000,%d0
cmp.w %d0,%d5
bne.s 9f
pea (1).w
bra.s 15f
9:
clr.l -(%sp)
15:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d3,%d0
ext.l %d0
lsl.l #4,%d0
move.l %d0,(-0xc,%fp)
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x20,%fp),%d2-%d5
unlk %fp
rts
.balignw 4,0x2048
