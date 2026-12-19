.text
.globl SUM
SUM:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a0
move.l (0xc,%fp),%d0
movea.l %a0,%a1
adda.l #0x11174,%a1
move.w #3,(%a1)
move.l %d0,(%a0)
movea.l %a0,%a1
adda.l #0x11174,%a1
move.w (%a1),%d0
movea.l %a0,%a1
addq.w #1,%d0
adda.l #0x11176,%a1
move.w %d0,(%a1)
movea.l %a0,%a1
adda.l #0x11178,%a1
move.l (%a0),(%a1)
movea.l %a0,%a1
adda.l #0x11176,%a1
move.w (%a1),%d0
movea.l %a0,%a1
adda.l #0x11174,%a1
add.w %d0,(%a1)
movea.l %a0,%a1
movea.l %a0,%a2
adda.l #0x11178,%a1
adda.l #0x11174,%a2
move.w (%a2),%d0
ext.l %d0
add.l (%a1),%d0
movea.l %a0,%a1
adda.l #0x11176,%a1
move.w (%a1),%d1
ext.l %d1
add.l %d1,%d0
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl RUN
RUN:
link.w %fp,#-0xc
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
lea (%a5),%a2
move.l (0xc,%fp),-(%sp)
pea (%a2)
bsr.w SUM
addq.w #8,%sp
add.l %d2,%d0
movea.l %a2,%a0
move.l %d0,%d1
adda.l #0x11174,%a0
cmpi.w #7,(%a0)
beq.s 1f
clr.l %d1
1:
movea.l %a2,%a0
adda.l #0x11176,%a0
cmpi.w #4,(%a0)
bne.s 2f
addq.l #2,%d1
2:
move.l %d1,%d0
movem.l (-0x18,%fp),%d2/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FAR_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 70012
