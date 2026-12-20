.text
ONE_BY:
link.w %fp,#-8
moveq #1,%d0
cmp.l (8,%fp),%d0
bcc.s 1f
clr.l %d0
1:
divu.w (0xa,%fp),%d0
unlk %fp
rts
T:
link.w %fp,#-4
move.l %d2,-(%sp)
move.l (8,%fp),%d0
move.l #0x400,%d1
cmp.l %d0,%d1
bcc.s 1f
clr.l %d1
1:
divu.w %d0,%d1
clr.l %d2
move.w %d1,%d2
move.l %d2,(%a5)
pea (%a5)
jsr (EXEC_$LOG_L).l
move.l (-8,%fp),%d2
unlk %fp
rts
.globl WDL_$T
WDL_$T:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
pea (1).w
bsr.s ONE_BY
addq.w #4,%sp
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (2).w
bsr.s ONE_BY
addq.w #4,%sp
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #0x11170,-(%sp)
bsr.w ONE_BY
addq.w #4,%sp
ext.l %d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (1).w
bsr.w T
addq.w #4,%sp
pea (3).w
bsr.w T
addq.w #4,%sp
pea (0x400).w
bsr.w T
addq.w #4,%sp
pea (0x401).w
bsr.w T
addq.w #4,%sp
move.l #0x11170,-(%sp)
bsr.w T
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WDL","aw",@nobits
.balign 4
.Ldata:
.space 4
