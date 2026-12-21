.text
.globl BY_EXIT
BY_EXIT:
link.w %fp,#-0x18
movem.l %a2-%a3,-(%sp)
movea.l (0x10,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a1),(-8,%fp)
movea.l (0xc,%fp),%a2
move.l (%a2),(-4,%fp)
clr.l (%a0)
movea.l (-8,%fp),%a1
.balignw 4,0x2048
1:
move.w (%a1),%d0
cmpi.w #4,%d0
bcc.s 7f
add.w %d0,%d0
move.w (8f,%pc,%d0.w),%d0
jmp (8f,%pc,%d0.w)
8:
.short 3f-8b
.short 4f-8b
.short 5f-8b
.short 12f-8b
3:
bra.s 9f
4:
addq.l #1,(-4,%fp)
bra.s 9f
5:
move.w (2,%a1),%d0
subq.w #1,%d0
bmi.s 9f
lea (4,%a1),%a2
.balignw 4,0x2048
10:
movea.l (4,%a2),%a3
move.l (-4,%fp),%d1
add.l %d1,(%a3)
addq.l #4,%a2
dbf %d0,10b
9:
movea.l (4,%a1),%a1
bra.s 1b
7:
clr.l (-4,%fp)
bra.s 1b
12:
move.l (-8,%fp),(%a0)
movem.l (-0x20,%fp),%a2-%a3
unlk %fp
rts
.globl BY_GOTO
BY_GOTO:
link.w %fp,#-0x18
movem.l %a2-%a3,-(%sp)
movea.l (0x10,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a1),(-8,%fp)
movea.l (0xc,%fp),%a2
move.l (%a2),(-4,%fp)
clr.l (%a0)
movea.l (-8,%fp),%a1
.balignw 4,0x2048
1:
move.w (%a1),%d0
cmpi.w #4,%d0
bcc.s 7f
add.w %d0,%d0
move.w (8f,%pc,%d0.w),%d0
jmp (8f,%pc,%d0.w)
8:
.short 3f-8b
.short 4f-8b
.short 5f-8b
.short 12f-8b
3:
bra.s 9f
4:
addq.l #1,(-4,%fp)
bra.s 9f
5:
move.w (2,%a1),%d0
subq.w #1,%d0
bmi.s 9f
lea (4,%a1),%a2
.balignw 4,0x2048
10:
movea.l (4,%a2),%a3
move.l (-4,%fp),%d1
add.l %d1,(%a3)
addq.l #4,%a2
dbf %d0,10b
9:
movea.l (4,%a1),%a1
bra.s 1b
7:
clr.l (-4,%fp)
bra.s 1b
12:
move.l (-8,%fp),(%a0)
movem.l (-0x20,%fp),%a2-%a3
unlk %fp
rts
.globl CTE_$RUN
CTE_$RUN:
link.w %fp,#-0x4c
move.l %d2,-(%sp)
moveq #0x64,%d1
move.w (8,%fp),%d0
move.l %d1,(-0x3c,%fp)
moveq #3,%d1
clr.w %d2
lea (%fp),%a0
.balignw 4,0x2048
2:
move.w %d2,(-0x30,%a0)
move.w #1,(-0x2e,%a0)
clr.l (-0x2c,%a0)
lea (-0x3c,%fp),%a1
move.l %a1,(-0x28,%a0)
addq.w #1,%d2
lea (0xc,%a0),%a0
dbf %d1,2b
moveq #2,%d1
lea (%fp),%a0
.balignw 4,0x2048
5:
lea (-0x24,%a0),%a1
move.l %a1,(-0x2c,%a0)
lea (0xc,%a0),%a0
dbf %d1,5b
clr.l (-0x44,%fp)
cmpi.w #1,%d0
bne.s 7f
pea (-0x44,%fp)
pea (.Lc0,%pc)
lea (-0x30,%fp),%a0
move.l %a0,(-0x4c,%fp)
pea (-0x4c,%fp)
bsr.w BY_EXIT
bra.s 11f
7:
pea (-0x44,%fp)
pea (.Lc0,%pc)
lea (-0x30,%fp),%a0
move.l %a0,(-0x4c,%fp)
pea (-0x4c,%fp)
bsr.w BY_GOTO
11:
lea (0xc,%sp),%sp
move.l (-0x44,%fp),%d0
move.l (-0x3c,%fp),%d1
lea (-0x30,%fp),%a0
move.l %a0,%d2
cmp.l %d2,%d0
bne.s 9f
addi.l #0x3e8,%d1
9:
move.l %d1,%d0
move.l (-0x50,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x000b
.balignw 4,0x2048
