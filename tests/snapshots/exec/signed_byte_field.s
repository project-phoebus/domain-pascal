.text
PASS:
move.w (4,%sp),%d0
rts
FILL:
ori.b #7,(%a5)
ori.b #0xf0,(1,%a5)
ori.b #0xe0,(2,%a5)
ori.b #7,(2,%a5)
rts
.globl SBF_$TOP
SBF_$TOP:
link.w %fp,#-4
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.s FILL
clr.l %d0
move.b %d2,%d1
lsl.b #3,%d1
or.b %d1,%d0
andi.b #7,(%a5)
or.b %d0,(%a5)
subq.l #2,%sp
move.b (%a5),%d0
asr.b #3,%d0
ext.w %d0
move.w %d0,-(%sp)
bsr.s PASS
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SBF_$LOW
SBF_$LOW:
link.w %fp,#-4
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.s FILL
clr.l %d0
move.b %d2,%d1
andi.b #0xf,%d1
or.b %d1,%d0
andi.b #0xf0,(1,%a5)
or.b %d0,(1,%a5)
move.b (1,%a5),%d0
lsl.b #4,%d0
asr.b #4,%d0
ext.w %d0
ext.l %d0
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SBF_$MID
SBF_$MID:
link.w %fp,#-4
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
clr.l %d0
move.b %d2,%d1
lsl.b #3,%d1
andi.b #0x18,%d1
or.b %d1,%d0
andi.b #0xe7,(2,%a5)
or.b %d0,(2,%a5)
move.b (2,%a5),%d0
lsl.b #3,%d0
asr.b #6,%d0
ext.w %d0
ext.l %d0
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SBF_$LESS
SBF_$LESS:
link.w %fp,#-4
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
bsr.w FILL
clr.l %d0
move.b %d2,%d1
lsl.b #3,%d1
or.b %d1,%d0
andi.b #7,(%a5)
or.b %d0,(%a5)
move.b (%a5),%d0
asr.b #3,%d0
ext.w %d0
bpl.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.l %d0
2:
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SIGNED_BYTE_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 4
