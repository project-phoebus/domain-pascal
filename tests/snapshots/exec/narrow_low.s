.text
SAME:
link.w %fp,#-8
move.w (8,%fp),%d0
unlk %fp
rts
.globl NL_$RUN
NL_$RUN:
link.w %fp,#-0xc
movem.l %d2-%d5/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.l (0xa,%fp),%d2
move.l (0xe,%fp),%d1
move.l %d2,(%a5)
move.l %d1,(4,%a5)
moveq #5,%d3
move.l %d2,%d4
sub.l %d1,%d4
move.w %d0,%d1
subq.w #1,%d1
cmpi.w #0xc,%d1
bcc.w 1f
add.w %d1,%d1
move.w (14f,%pc,%d1.w),%d1
jmp (14f,%pc,%d1.w)
14:
.short 2f-14b
.short 3f-14b
.short 4f-14b
.short 5f-14b
.short 6f-14b
.short 7f-14b
.short 8f-14b
.short 9f-14b
.short 10f-14b
.short 11f-14b
.short 12f-14b
.short 13f-14b
2:
move.w (2,%a5),%d5
lsl.w #2,%d5
bra.w 1f
3:
subq.l #2,%sp
move.w (2,%a5),%d0
muls.w (6,%a5),%d0
lsl.w #2,%d0
bra.s 17f
4:
subq.l #2,%sp
move.w %d4,%d0
addq.w #1,%d0
lsl.w #2,%d0
move.w %d0,%d1
add.w %d1,%d1
add.w %d1,%d0
17:
move.w %d0,-(%sp)
bra.s 15f
5:
move.w (2,%a5),%d5
lsl.w #5,%d5
bra.s 16f
6:
move.w (2,%a5),%d5
moveq #0x1f,%d0
neg.w %d5
and.w (6,%a5),%d0
16:
add.w %d0,%d5
bra.s 1f
7:
move.w (2,%a5),%d5
or.w (6,%a5),%d5
not.w %d5
bra.s 1f
8:
move.w %d4,%d5
lsl.w %d3,%d5
sub.w (2,%a5),%d5
bra.s 1f
9:
move.l (%a5),%d5
move.w %d3,%d0
lsl.l #8,%d5
ext.l %d0
lsl.l #8,%d5
add.l %d0,%d5
bra.s 1f
10:
move.l (%a5),%d5
lsr.l #3,%d5
lsl.l #2,%d5
bra.s 1f
11:
move.l (%a5),%d5
divs.w #7,%d5
add.w (6,%a5),%d5
bra.s 1f
12:
move.l (4,%a5),%d0
move.l (%a5),%d1
move.l #0x1ffff,%d5
eor.l %d1,%d0
and.l %d1,%d5
move.l %d5,%d1
add.l %d1,%d1
add.l %d1,%d5
sub.l %d0,%d5
bra.s 1f
13:
subq.l #2,%sp
move.w (2,%a5),%d0
move.w %d4,%d1
muls.w %d3,%d0
sub.w %d0,%d1
move.w %d1,-(%sp)
15:
bsr.w SAME
move.w %d0,%d5
1:
move.w %d5,%d0
movem.l (-0x20,%fp),%d2-%d5/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NARROW_LOW","aw",@nobits
.balign 4
.Ldata:
.space 8
