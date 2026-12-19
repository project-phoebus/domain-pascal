.text
.globl TWO
TWO:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (%a0),%a0
cmpa.l (%a1),%a0
bne.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.Lc1:
.short 0x0000,0x0000
.globl FIELD
FIELD:
link.w %fp,#0
movea.l (8,%fp),%a0
lea (8,%a0),%a1
cmpa.l (0xc,%a0),%a1
beq.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
.globl ELEMENT
ELEMENT:
link.w %fp,#-0xc
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
clr.w %d2
moveq #3,%d1
moveq #1,%d3
lea (4,%a5),%a0
.balignw 4,0x2048
2:
lea (0x1c,%a0),%a1
move.l %a1,%d4
cmp.l %d4,%d0
bne.s 4f
move.w %d3,%d2
4:
addq.w #1,%d3
addq.l #4,%a0
dbf %d1,2b
move.w %d2,%d0
ext.l %d0
move.l %d0,(-0xc,%fp)
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x1c,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl PARAM
PARAM:
link.w %fp,#0
move.l (8,%fp),%d0
movea.l %d0,%a0
lea (%a0),%a1
cmpa.l (4,%a0),%a1
bne.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
2:
unlk %fp
rts
.globl FOLLOW
FOLLOW:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
movea.l (%a2),%a0
cmpa.l (4,%a2),%a0
beq.s 1f
lea (0x10,%a5),%a0
cmpa.l (%a2),%a0
bne.s 2f
movea.l (%a2),%a0
pea (8,%a0)
jsr (EXEC_$LOG_L).l
2:
1:
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.globl PC_$RUN
PC_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
lea (0x10,%a5),%a0
move.l %a0,(%a5)
lea (0x10,%a5),%a0
move.l %a0,(0x10,%a5)
lea (%a5),%a0
move.l %a0,(4,%a5)
clr.l (0x14,%a5)
moveq #7,%d0
move.l %d0,(0x18,%a5)
lea (8,%a5),%a0
move.l %a0,(0xc,%a5)
lea (8,%a5),%a0
move.l %a0,(0x1c,%a5)
pea (0x10,%a5)
pea (%a5)
bsr.w TWO
addq.w #8,%sp
clr.l (0x10,%a5)
pea (0x10,%a5)
pea (%a5)
bsr.w TWO
addq.w #8,%sp
pea (%a5)
bsr.w FIELD
addq.w #4,%sp
pea (0x10,%a5)
bsr.w FIELD
addq.w #4,%sp
pea (0x28,%a5)
bsr.w ELEMENT
addq.w #4,%sp
pea (%a5)
bsr.w PARAM
addq.w #4,%sp
pea (0x10,%a5)
bsr.w PARAM
addq.w #4,%sp
pea (%a5)
bsr.w FOLLOW
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTER_COMPARES","aw",@nobits
.balign 4
.Ldata:
.space 48
