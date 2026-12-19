.text
.globl EO_$FILL
EO_$FILL:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #1,%d0
bra.s 2f
.balignw 4,0x2048
1:
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
move.l %d1,%d2
lsl.l #2,%d2
add.l %d2,%d1
move.w %d0,%d2
addq.l #1,%d1
lsl.w #2,%d2
move.w %d2,%d3
add.w %d3,%d3
add.w %d3,%d2
move.l %d1,(-0xc,%a5,%d2.w)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
move.l %d1,%d3
lsl.l #2,%d3
add.l %d3,%d1
addq.l #2,%d1
move.l %d1,(-8,%a5,%d2.w)
move.w %d0,%d1
ext.l %d1
add.l %d1,%d1
move.l %d1,%d3
lsl.l #2,%d3
add.l %d3,%d1
addq.l #3,%d1
move.l %d1,(-4,%a5,%d2.w)
moveq #0x64,%d1
muls.w %d0,%d1
addq.l #1,%d1
move.l %d1,(0x3c,%a5,%d2.w)
moveq #0x64,%d1
muls.w %d0,%d1
addq.l #2,%d1
move.l %d1,(0x40,%a5,%d2.w)
moveq #0x64,%d1
muls.w %d0,%d1
addq.l #3,%d1
move.l %d1,(0x44,%a5,%d2.w)
addq.w #1,%d0
2:
cmpi.w #6,%d0
ble.s 1b
moveq #1,%d0
bra.s 5f
.balignw 4,0x2048
4:
move.w %d0,%d1
lsl.w #5,%d1
move.w %d1,%d2
lsl.w #3,%d2
add.w %d2,%d1
lea (0,%a5,%d1.w),%a0
move.w %d0,%d1
muls.w #0x3e8,%d1
move.l %d1,(-0x90,%a0)
move.w %d0,%d1
ext.l %d1
neg.l %d1
move.l %d1,(-0x8c,%a0)
move.w %d0,%d1
ext.l %d1
move.l %d1,(0x8c,%a0)
addq.w #1,%d0
5:
cmpi.w #4,%d0
ble.s 4b
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ELEM_ONCE_DATA","aw",@nobits
.balign 4
.Ldata:
.globl EO_$RECS
EO_$RECS:
.space 72
.globl EO_$QUITS
EO_$QUITS:
.space 72
.globl EO_$BIG
EO_$BIG:
.space 1152
