.text
.globl LINK
LINK:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
move.w (0xe,%fp),%d1
movea.l (0x10,%fp),%a1
movea.l (0x14,%fp),%a2
tst.w %d0
ble.s 1f
move.w %d1,(%a0)
bra.s 5f
1:
move.w %d0,(%a0)
2:
5:
beq.s 3f
addq.w #1,(%a1)
3:
tst.w (%a0)
bpl.s 4f
addq.w #1,(%a2)
4:
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl KIND
KIND:
link.w %fp,#-4
move.l (8,%fp),%d0
bne.s 1f
moveq #1,%d0
bra.s 2f
1:
ble.s 3f
moveq #2,%d0
bra.s 4f
3:
moveq #3,%d0
4:
2:
unlk %fp
rts
.globl NEAR
NEAR:
link.w %fp,#0
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
movea.l (0xc,%fp),%a0
cmp.w %d1,%d0
bge.s 1f
move.w %d1,%d2
move.w %d0,%d1
ext.l %d2
ext.l %d1
sub.l %d1,%d2
bra.s 5f
1:
move.w %d0,%d2
move.w %d1,%d0
ext.l %d2
ext.l %d0
sub.l %d0,%d2
5:
cmpi.l #3,%d2
bge.s 4f
addq.w #1,(%a0)
4:
3:
move.l (-4,%fp),%d2
unlk %fp
rts
.globl COUNT
COUNT:
link.w %fp,#-8
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
clr.w %d1
tst.w %d0
bpl.s 1f
move.w %d0,%d2
neg.w %d2
bra.s 4f
1:
move.w %d0,%d2
bra.s 8f
.balignw 4,0x2048
3:
subq.w #1,%d2
addq.w #1,%d1
4:
tst.w %d2
8:
bne.s 3b
move.w %d0,%d2
ext.l %d2
move.l %d2,(2,%a0)
bra.s 7f
.balignw 4,0x2048
6:
subq.l #1,(2,%a0)
addi.w #0x64,%d1
7:
tst.l (2,%a0)
bgt.s 6b
move.w %d1,%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl JF_$RUN
JF_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d5/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.w (-6,%fp)
clr.w (-8,%fp)
clr.w (-0xa,%fp)
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
moveq #4,%d2
lea (%a5),%a2
.balignw 4,0x2048
2:
moveq #4,%d3
clr.w %d4
lea (%a5),%a3
.balignw 4,0x2048
5:
pea (-8,%fp)
pea (-6,%fp)
move.w (6,%a3),-(%sp)
move.w (6,%a2),-(%sp)
pea (%a5)
bsr.w LINK
lea (0x10,%sp),%sp
move.w (6,%a2),%d0
ext.l %d0
move.l %d0,-(%sp)
bsr.w KIND
addq.w #4,%sp
move.w %d4,%d5
move.w %d0,%d1
addq.w #1,%d5
muls.w %d5,%d1
add.w (-0xa,%fp),%d1
move.w %d1,(-0xa,%fp)
pea (-0xc,%fp)
move.w (6,%a3),-(%sp)
move.w (6,%a2),-(%sp)
bsr.w NEAR
addq.w #8,%sp
subq.l #2,%sp
move.w (6,%a2),-(%sp)
pea (%a5)
bsr.w COUNT
addq.w #8,%sp
move.w (-0xe,%fp),%d1
add.w %d0,%d1
move.w %d1,(-0xe,%fp)
move.w %d5,%d4
addq.l #2,%a3
dbf %d3,5b
addq.l #2,%a2
dbf %d2,2b
pea (-6,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-8,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xa,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x2c,%fp),%d2-%d5/%a2-%a3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.JF","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x00,0x00,0x00,0x00,0x00,0xff,0xfd,0xff,0xff,0x00,0x00,0x00,0x01,0x00,0x02
