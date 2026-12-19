.text
.globl F
F:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w #3,-(%sp)
jsr (CHK).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
cmpi.l #0x8001d,%d0
beq.s 1f
move.l %d0,(4,%a5)
1:
clr.l %d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl G
G:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d2
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (CHK).l
addq.w #4,%sp
tst.l %d0
bne.s 2f
1:
subq.l #2,%sp
move.w #4,-(%sp)
jsr (H).l
addq.w #4,%sp
subq.l #2,%sp
move.w %d2,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
jsr (CHK).l
addq.w #4,%sp
tst.l %d0
bne.s 2f
3:
subq.l #2,%sp
move.w #5,-(%sp)
jsr (H).l
clr.l %d0
2:
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl W
W:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),-(%sp)
jsr (RD).l
addq.w #4,%sp
tst.w %d0
beq.s 1f
add.w %d0,(%a5)
move.w %d0,%d1
ext.l %d1
sub.l %d1,(4,%a5)
1:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LOCAL_IN_D0","aw",@nobits
.balign 4
.Ldata:
.space 8
