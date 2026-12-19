.text
LEAF:
link.w %fp,#-4
movea.l %a1,%a0
move.l (8,%fp),%d0
add.l %d0,(-4,%a0)
unlk %fp
rts
MID:
link.w %fp,#-4
movem.l %d2-%d7/%a2,-(%sp)
move.l (0xc,%fp),%d2
move.l (0x10,%fp),%d3
move.l (0x14,%fp),%d4
move.l (0x18,%fp),%d5
move.l (0x1c,%fp),%d6
move.l (0x24,%fp),%d7
movea.l (%fp),%a2
jsr (EXEC_$CLOBBER).l
move.l (8,%fp),%d0
add.l %d2,%d0
move.l %d0,-(%sp)
movea.l %a2,%a1
bsr.s LEAF
addq.w #4,%sp
jsr (EXEC_$CLOBBER).l
move.l %d3,%d0
add.l %d4,%d0
add.l %d5,%d0
move.l %d0,-(%sp)
movea.l %a2,%a1
bsr.s LEAF
addq.w #4,%sp
move.l (-4,%a2),%d0
add.l %d6,%d0
add.l (0x20,%fp),%d0
add.l %d7,%d0
add.l (8,%a2),%d0
add.l (0x24,%a2),%d0
move.l %d0,(-4,%a2)
move.l (8,%fp),%d0
add.l %d2,%d0
add.l %d3,%d0
add.l %d4,%d0
add.l %d5,%d0
add.l %d6,%d0
add.l (0x20,%fp),%d0
add.l %d7,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (8,%fp),%d0
sub.l %d7,%d0
move.l %d0,-(%sp)
movea.l %a2,%a1
bsr.w LEAF
movem.l (-0x20,%fp),%d2-%d7/%a2
unlk %fp
rts
.globl RV3_$SIB
RV3_$SIB:
link.w %fp,#-4
clr.l (-4,%fp)
move.l (0x24,%fp),-(%sp)
move.l (0x20,%fp),-(%sp)
move.l (0x1c,%fp),-(%sp)
move.l (0x18,%fp),-(%sp)
move.l (0x14,%fp),-(%sp)
move.l (0x10,%fp),-(%sp)
move.l (0xc,%fp),-(%sp)
move.l (8,%fp),-(%sp)
bsr.w MID
lea (0x20,%sp),%sp
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (8,%fp),-(%sp)
move.l (0xc,%fp),-(%sp)
move.l (0x10,%fp),-(%sp)
move.l (0x14,%fp),-(%sp)
move.l (0x18,%fp),-(%sp)
move.l (0x1c,%fp),-(%sp)
move.l (0x20,%fp),-(%sp)
move.l (0x24,%fp),-(%sp)
bsr.w MID
lea (0x20,%sp),%sp
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
unlk %fp
rts
.globl RV3_$REPEAT
RV3_$REPEAT:
link.w %fp,#-4
movem.l %d2-%d7,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
move.l (0x10,%fp),%d4
move.l (0x24,%fp),%d5
move.l (0x28,%fp),%d6
clr.l %d7
.balignw 4,0x2048
1:
jsr (EXEC_$CLOBBER).l
move.l %d7,%d0
add.l %d2,%d0
addq.l #1,%d2
add.l %d3,%d0
move.l %d0,%d7
jsr (EXEC_$CLOBBER).l
add.l %d4,%d5
sub.l (0x14,%fp),%d5
add.l (0x18,%fp),%d5
sub.l (0x1c,%fp),%d5
add.l (0x20,%fp),%d5
move.l %d7,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
cmp.l %d6,%d7
sgt %d0
cmp.l %d2,%d5
slt %d1
or.b %d1,%d0
bpl.s 1b
move.l %d2,%d0
add.l %d3,%d0
add.l %d4,%d0
add.l (0x14,%fp),%d0
add.l (0x18,%fp),%d0
add.l (0x1c,%fp),%d0
add.l (0x20,%fp),%d0
add.l %d5,%d0
add.l %d7,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x1c,%fp),%d2-%d7
unlk %fp
rts
.globl RV3_$DBF
RV3_$DBF:
link.w %fp,#-0xc
movem.l %d2-%d7,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
move.l (0x24,%fp),%d4
clr.l %d5
moveq #4,%d6
moveq #1,%d7
.balignw 4,0x2048
2:
jsr (EXEC_$CLOBBER).l
move.l %d5,%d0
add.l %d2,%d0
add.l %d3,%d0
add.l (0x10,%fp),%d0
add.l (0x14,%fp),%d0
add.l (0x18,%fp),%d0
add.l (0x1c,%fp),%d0
add.l (0x20,%fp),%d0
add.l %d4,%d0
move.l %d0,%d5
move.w %d7,%d0
ext.l %d0
add.l %d0,%d2
move.w %d7,%d0
addq.w #1,%d7
ext.l %d0
sub.l %d0,%d4
dbf %d6,2b
move.l %d5,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d4,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d2,%d0
add.l %d3,%d0
add.l (0x10,%fp),%d0
add.l (0x14,%fp),%d0
add.l (0x18,%fp),%d0
add.l (0x1c,%fp),%d0
add.l (0x20,%fp),%d0
add.l %d4,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x24,%fp),%d2-%d7
unlk %fp
rts
.globl RV3_$CASESEL
RV3_$CASESEL:
link.w %fp,#0
movem.l %d2-%d7,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
move.l (0x10,%fp),%d4
move.l (0x14,%fp),%d5
move.l (0x18,%fp),%d6
move.w (0x28,%fp),%d7
jsr (EXEC_$CLOBBER).l
add.l %d3,%d2
jsr (EXEC_$CLOBBER).l
move.w %d7,%d0
cmpi.w #5,%d0
bcc.s 7f
add.w %d0,%d0
move.w (8f,%pc,%d0.w),%d0
jmp (8f,%pc,%d0.w)
8:
.short 2f-8b
.short 3f-8b
.short 4f-8b
.short 5f-8b
.short 6f-8b
2:
move.l %d2,%d0
add.l %d4,%d0
bra.s 9f
3:
move.l %d3,%d0
add.l %d5,%d0
bra.s 9f
4:
move.l %d4,%d0
add.l %d6,%d0
bra.s 9f
5:
move.l %d5,%d0
add.l (0x1c,%fp),%d0
bra.s 9f
6:
move.l %d6,%d0
add.l (0x20,%fp),%d0
bra.s 9f
7:
move.w %d7,%d0
ext.l %d0
add.l (0x24,%fp),%d0
9:
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
1:
jsr (EXEC_$CLOBBER).l
move.l %d2,%d0
add.l %d3,%d0
add.l %d4,%d0
add.l %d5,%d0
add.l %d6,%d0
add.l (0x1c,%fp),%d0
move.w %d7,%d1
add.l (0x20,%fp),%d0
ext.l %d1
add.l (0x24,%fp),%d0
add.l %d1,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x18,%fp),%d2-%d7
unlk %fp
rts
.globl RV3_$ANDTHEN
RV3_$ANDTHEN:
link.w %fp,#-4
movem.l %d2-%d7,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
move.l (0x10,%fp),%d4
move.l (0x14,%fp),%d5
move.l (0x18,%fp),%d6
clr.w %d7
jsr (EXEC_$CLOBBER).l
bra.s 2f
.balignw 4,0x2048
1:
jsr (EXEC_$CLOBBER).l
add.l %d4,%d2
add.l %d5,%d3
cmp.l (0x1c,%fp),%d6
bgt.s 5f
cmp.l %d3,%d2
bne.s 4f
5:
addq.w #1,%d7
4:
addq.l #2,%d6
2:
cmp.l (0x24,%fp),%d2
bge.s 6f
cmp.l (0x20,%fp),%d3
blt.s 1b
6:
subq.l #2,%sp
move.w %d7,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
move.l %d2,%d0
add.l %d3,%d0
add.l %d4,%d0
add.l %d5,%d0
add.l %d6,%d0
add.l (0x1c,%fp),%d0
add.l (0x20,%fp),%d0
add.l (0x24,%fp),%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x1c,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
