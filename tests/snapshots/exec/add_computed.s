.text
.globl AC_$LONG
AC_$LONG:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
moveq #0x64,%d2
move.w (0xa,%fp),%d1
move.l %d2,(%a5)
move.w %d1,(6,%a5)
move.w %d0,(4,%a5)
move.w %d0,%d1
ext.l %d1
add.l %d1,(%a5)
clr.l %d0
move.w (6,%a5),%d0
add.l %d0,(%a5)
move.w (4,%a5),%d0
ext.l %d0
sub.l %d0,(%a5)
move.l %d1,%d0
add.l %d0,%d0
add.l %d0,(%a5)
move.l (%a5),%d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.globl AC_$BYTE
AC_$BYTE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.b #0x64,(8,%a5)
move.b #0x14,(9,%a5)
add.b %d0,(8,%a5)
sub.b %d0,(9,%a5)
clr.l %d0
subq.l #2,%sp
move.b (8,%a5),%d0
move.w #0x64,-(%sp)
move.l %d0,-(%sp)
jsr (M$MIU$LLW).l
clr.l %d1
move.b (9,%a5),%d1
add.l %d1,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl AC_$ELEM
AC_$ELEM:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.l #0xa,(0xc,%a5)
move.l #0x3e8,(0x10,%a5)
moveq #5,%d2
move.l %d2,(0x14,%a5)
move.w %d1,%d2
move.w %d0,%d1
ext.l %d2
ext.l %d1
lsl.l #2,%d1
add.l %d2,(8,%a5,%d1.l)
move.w %d0,%d2
lsl.w #2,%d2
move.l (0xc,%a5,%d2.w),%d2
lsl.l #2,%d2
add.l %d2,(8,%a5,%d1.l)
move.l (0x10,%a5),%d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.globl AC_$SELF
AC_$SELF:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w #0xc,(4,%a5)
move.w (4,%a5),%d1
sub.w %d0,%d1
add.w %d1,(4,%a5)
move.w (4,%a5),%d1
move.w %d0,%d2
add.w %d1,%d1
addq.w #3,%d2
add.w %d2,%d1
move.w %d1,(4,%a5)
move.w %d1,%d0
ext.l %d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ADD_COMPUTED","aw",@nobits
.balign 4
.Ldata:
.space 28
