.text
.globl SET_B
SET_B:
link.w %fp,#0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),(4,%a1)
unlk %fp
rts
.globl FAR_STATICS_$RUN
FAR_STATICS_$RUN:
link.w %fp,#-4
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
move.b #0x61,(.Ldata+0x9c3f).l
move.w #7,(.Ldata+0x9c40).l
moveq #0x2c,%d0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c18,%a0
move.l #0xf4240,(%a0)
moveq #0x2c,%d0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c44,%a0
move.l #0x30d40,(%a0)
pea (.Lc0,%pc)
moveq #0x2c,%d0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c18,%a0
pea (%a0)
bsr.s SET_B
addq.w #8,%sp
moveq #0x2c,%d0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c43,%a0
move.b (.Ldata+0x9c3f).l,(%a0)
moveq #0x2c,%d0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c43,%a0
cmpi.b #0x61,(%a0)
bne.s 1f
move.w (.Ldata+0x9c40).l,%d1
moveq #0x2c,%d0
muls.w #0,%d1
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a0
moveq #0x2c,%d0
adda.l #0x9c18,%a0
mulu.w (%a2),%d0
lea (0,%a5,%d0.w),%a1
move.l (%a0),%d0
adda.l #0x9c44,%a1
moveq #0x2c,%d2
add.l (%a1),%d0
mulu.w (%a2),%d2
lea (0,%a5,%d2.w),%a0
adda.l #0x9c1c,%a0
add.l (%a0),%d0
addi.l #0x11d7,%d0
sub.l %d1,%d0
bra.s 2f
1:
moveq #-1,%d0
2:
movem.l (-0x10,%fp),%d2/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x7530
.globl FAR_STATICS_$COPY
FAR_STATICS_$COPY:
link.w %fp,#-0x34
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
moveq #0x2c,%d0
mulu.w (%a0),%d0
lea (0,%a5,%d0.w),%a1
adda.l #0x9c18,%a1
move.l #0x1e8480,(%a1)
moveq #0x2c,%d0
mulu.w (%a0),%d0
lea (0,%a5,%d0.w),%a1
moveq #0x1e,%d0
adda.l #0x9c1c,%a1
move.l %d0,(%a1)
moveq #0x2c,%d0
mulu.w (%a0),%d0
lea (0,%a5,%d0.w),%a0
adda.l #0x9c18,%a0
lea (-0x30,%fp),%a1
moveq #0xa,%d0
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
dbf %d0,1b
move.l (-0x30,%fp),%d0
add.l (-0x2c,%fp),%d0
movea.l (-0x38,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FAR_STATICS","aw",@nobits
.balign 4
.Ldata:
.space 44404
