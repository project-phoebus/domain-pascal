.text
.globl ANY
ANY:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
movea.l (0xc,%fp),%a1
move.w (4,%a0),%d0
move.l %d0,%d1
subi.l #0x8c,%d1
cmpi.l #0xd,%d1
bls.s 2f
move.l %d0,%d1
subi.l #0x9a,%d1
cmpi.l #0xd,%d1
bls.s 2f
move.l %d0,%d1
subi.l #0x1b4,%d1
cmpi.l #5,%d1
bhi.s 1f
2:
move.w #1,(%a1)
bra.s 3f
1:
clr.w (%a1)
3:
unlk %fp
rts
.globl NONE
NONE:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
movea.l (0xc,%fp),%a1
move.w (4,%a0),%d0
subi.l #0x8c,%d0
cmpi.l #0xd,%d0
bls.s 1f
clr.l %d0
move.w (4,%a0),%d0
subi.l #0x9a,%d0
cmpi.l #0xd,%d0
bls.s 1f
move.w (4,%a0),(%a1)
bra.s 2f
1:
clr.w (%a1)
2:
unlk %fp
rts
.globl IRC_$OR
IRC_$OR:
link.w %fp,#-0xc
move.w (8,%fp),%d0
clr.l (-8,%fp)
move.w %d0,(-4,%fp)
pea (-0xa,%fp)
pea (-8,%fp)
bsr.w ANY
addq.w #8,%sp
subq.l #2,%sp
move.w (-0xa,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl IRC_$AND
IRC_$AND:
link.w %fp,#-0xc
move.w (8,%fp),%d0
clr.l (-8,%fp)
move.w %d0,(-4,%fp)
pea (-0xa,%fp)
pea (-8,%fp)
bsr.w NONE
addq.w #8,%sp
subq.l #2,%sp
move.w (-0xa,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.balignw 4,0x2048
