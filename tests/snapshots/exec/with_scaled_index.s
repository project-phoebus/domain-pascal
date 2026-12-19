.text
.globl WSI_$INIT
WSI_$INIT:
link.w %fp,#-4
movem.l %d2-%d6/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w #5,(%a5)
move.w #4,(2,%a5)
move.w #3,(4,%a5)
moveq #4,%d0
moveq #1,%d1
lea (0x30,%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,(-0x2a,%a0)
move.b #1,(-0x28,%a0)
addq.w #1,%d1
lea (0x30,%a0),%a0
dbf %d0,2b
moveq #3,%d0
moveq #1,%d1
move.l #0x94,%d2
.balignw 4,0x2048
5:
lea (0,%a5,%d2.l),%a0
move.w #1,(0xf2,%a0)
moveq #2,%d3
moveq #1,%d4
lea (0x62,%a5,%d2.l),%a0
moveq #0x30,%d5
.balignw 4,0x2048
8:
moveq #0x64,%d6
muls.w %d1,%d6
add.w %d4,%d6
addq.w #1,%d6
move.w %d6,(-0x30,%a0,%d5.l)
move.b #1,(-0x2e,%a0,%d5.l)
addq.w #1,%d4
addi.l #0x30,%d5
dbf %d3,8b
addq.w #1,%d1
addi.l #0x94,%d2
dbf %d0,5b
move.w #0xcd,(0x1ea,%a5)
movem.l (-0x1c,%fp),%d2-%d6/%a5
unlk %fp
rts
.globl FIND
FIND:
link.w %fp,#-0x14
movem.l %d2-%d5/%a2-%a3,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
movea.l (0xe,%fp),%a1
tst.w (%a0)
beq.s 1f
move.w (%a0),%d1
subq.w #1,%d1
lea (0x30,%a0),%a2
move.w %d1,%d1
.balignw 4,0x2048
2:
movea.l %a2,%a3
clr.w %d2
move.b (-0x28,%a3),%d2
cmpi.w #1,%d2
bne.s 4f
cmp.w (-0x2a,%a3),%d0
bne.s 4f
clr.w %d0
move.b (-0x27,%a3),%d0
move.w %d0,(%a1)
move.w (-0x2a,%a3),%d0
bra.s 14f
4:
lea (0x30,%a2),%a2
dbf %d1,2b
1:
tst.w (2,%a0)
beq.s 6f
move.w (2,%a0),%d1
subq.w #1,%d1
move.l #0x94,%d2
move.w %d1,%d1
.balignw 4,0x2048
7:
lea (0,%a0,%d2.l),%a2
cmpi.w #1,(0xf2,%a2)
bne.s 9f
tst.w (4,%a0)
beq.s 10f
move.w (4,%a0),%d3
subq.w #1,%d3
lea (0x62,%a0,%d2.l),%a2
move.w %d3,%d3
moveq #0x30,%d4
.balignw 4,0x2048
11:
lea (0,%a2,%d4.l),%a3
clr.w %d5
move.b (-0x2e,%a3),%d5
cmpi.w #1,%d5
bne.s 13f
cmp.w (-0x30,%a3),%d0
bne.s 13f
clr.w %d0
move.b (-0x2d,%a3),%d0
move.w %d0,(%a1)
move.w (-0x30,%a3),%d0
14:
ext.l %d0
bra.s 5f
13:
addi.l #0x30,%d4
dbf %d3,11b
10:
9:
addi.l #0x94,%d2
dbf %d1,7b
6:
moveq #-1,%d0
5:
movem.l (-0x2c,%fp),%d2-%d5/%a2-%a3
unlk %fp
rts
.globl WSI_$FIND
WSI_$FIND:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
pea (-2,%fp)
move.w (8,%fp),-(%sp)
pea (%a5)
bsr.w FIND
lea (0xc,%sp),%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WITH_SCALED_INDEX","aw",@nobits
.balign 4
.Ldata:
.space 59448
