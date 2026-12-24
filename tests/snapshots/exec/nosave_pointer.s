.text
.globl WALK
WALK:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l (8,%fp),%d0
movea.l %d0,%a0
bra.s 3f
.balignw 4,0x2048
1:
movea.l (-8,%fp),%a0
movea.l (4,%a0),%a0
jsr (%a0)
movea.l (-8,%fp),%a0
move.w (8,%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-8,%fp),%a0
movea.l (4,%a0),%a0
jsr (%a0)
move.l (0xc,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-8,%fp),%a0
move.w (8,%a0),%d0
movea.l (0x10,%fp),%a0
ext.l %d0
add.l %d0,(%a0)
movea.l (-8,%fp),%a0
movea.l (%a0),%a0
3:
move.l %a0,(-8,%fp)
tst.l (-8,%fp)
bne.s 1b
move.l (0xc,%fp),%d0
movea.l (0x10,%fp),%a0
add.l %d0,(%a0)
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl NOSAVE_POINTER
NOSAVE_POINTER:
link.w %fp,#-0xc
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
move.w %d2,%d0
subq.w #1,%d0
bmi.s 1f
moveq #1,%d1
lea (0xa,%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,(-2,%a0)
move.l #EXEC_$NOSAVE,(-6,%a0)
cmpi.w #1,%d1
bne.s 4f
clr.l (-0xa,%a0)
bra.s 5f
4:
lea (-0x14,%a0),%a1
move.l %a1,(-0xa,%a0)
5:
addq.w #1,%d1
lea (0xa,%a0),%a0
dbf %d0,2b
1:
clr.l (-8,%fp)
pea (-8,%fp)
pea (7).w
move.w %d2,%d0
ext.l %d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
pea (-0xa,%a5,%d0.l)
bsr.w WALK
lea (0xc,%sp),%sp
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x14,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NOSAVE_POINTER","aw",@nobits
.balign 4
.Ldata:
.space 32
