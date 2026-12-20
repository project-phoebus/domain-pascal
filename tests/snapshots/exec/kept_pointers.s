.text
SETUP:
moveq #1,%d0
move.l %d0,(8,%a5)
lea (0x10,%a5),%a0
move.l %a0,(0xc,%a5)
moveq #2,%d0
move.l %d0,(0x10,%a5)
lea (8,%a5),%a0
move.l %a0,(0x14,%a5)
lea (8,%a5),%a0
move.l %a0,(%a5)
moveq #5,%d0
move.l %d0,(4,%a5)
rts
MOVE_ON:
movea.l (%a5),%a0
move.l (4,%a0),(%a5)
rts
.globl KPT_$ALIAS
KPT_$ALIAS:
link.w %fp,#-0xc
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
bsr.s SETUP
movea.l %a5,%a0
movea.l (%a5),%a1
move.l (%a1),%d1
lea (0x10,%a5),%a1
move.l %a1,(%a0)
movea.l (%a5),%a0
tst.l (%a0)
beq.s 1f
move.l (%a0),%d0
add.l %d0,%d0
move.l %d0,%d2
lsl.l #2,%d2
add.l %d2,%d0
add.l %d0,%d1
1:
move.l %d1,%d0
move.l (-0x14,%fp),%d2
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl KPT_$SELF
KPT_$SELF:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
bsr.s SETUP
lea (8,%a5),%a1
movea.l (4,%a1),%a0
move.l (%a0),%d0
add.l %d0,%d0
move.l %d0,%d1
lea (8,%a5),%a0
lsl.l #2,%d1
add.l %d1,%d0
move.l %a0,(4,%a1)
tst.l %d0
ble.s 1f
add.l (%a0),%d0
1:
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl KPT_$CALLED
KPT_$CALLED:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
move.l (%a0),%d2
cmpi.l #1,%d2
bne.s 1f
bsr.w MOVE_ON
1:
movea.l (%a5),%a0
move.l (%a0),%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
add.l %d0,%d2
move.l %d2,%d0
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl KPT_$JOIN
KPT_$JOIN:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w SETUP
movea.l (%a5),%a0
move.l (%a0),%d1
tst.w %d2
beq.s 1f
lea (0x10,%a5),%a0
move.l %a0,(%a5)
1:
movea.l (%a5),%a0
move.l (%a0),%d0
add.l %d0,%d0
move.l %d0,%d2
lsl.l #2,%d2
add.l %d2,%d0
add.l %d1,%d0
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl KPT_$CHAIN
KPT_$CHAIN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.w SETUP
movea.l (%a5),%a0
cmpi.l #1,(%a0)
bne.s 1f
tst.l (4,%a0)
beq.s 1f
movea.l (4,%a0),%a0
cmpi.l #2,(%a0)
bne.s 1f
moveq #0xc,%d0
movea.l (%a5),%a0
move.l %d0,(%a0)
movea.l (%a5),%a0
moveq #0x14,%d1
movea.l (4,%a0),%a0
move.l %d1,(%a0)
1:
move.l (8,%a5),%d0
lsl.l #2,%d0
move.l %d0,%d1
lsl.l #3,%d1
add.l %d1,%d0
add.l %d1,%d1
add.l %d1,%d0
add.l (0x10,%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl KPT_$ORDER
KPT_$ORDER:
link.w %fp,#-8
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
bsr.w SETUP
move.l %d2,%d0
move.l (4,%a5),%d1
cmp.l %d1,%d0
bgt.s 1f
bne.s 2f
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
bra.s 4f
2:
moveq #0x64,%d0
bra.s 4f
1:
lsl.l #2,%d0
move.l %d0,%d1
lsl.l #3,%d1
add.l %d1,%d0
add.l %d1,%d1
add.l %d1,%d0
4:
move.l (-0x10,%fp),%d2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.KEPT_POINTERS","aw",@nobits
.balign 4
.Ldata:
.space 24
