.text
EXISTS:
link.w %fp,#-0x10
lea (%a5),%a0
move.l %a0,(-0xc,%fp)
pea (-8,%fp)
pea (.Lc0,%pc)
pea (-0xc,%fp)
jsr (MS_$PROBE).l
tst.l (-8,%fp)
sne %d0
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0100
PROCESSFILE:
link.w %fp,#-0x18
movem.l %d2-%d3,-(%sp)
pea (-0xc,%fp)
pea (.Lc0,%pc)
lea (%a5),%a0
move.l %a0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (MS_$PROBE).l
lea (0xc,%sp),%sp
pea (-8,%fp)
pea (.Lc1,%pc)
lea (%a5),%a0
move.l %a0,(-0x18,%fp)
pea (-0x18,%fp)
jsr (MS_$PROBE).l
lea (0xc,%sp),%sp
move.w (0x106,%a5),%d2
bsr.s EXISTS
move.b %d0,%d1
cmpi.b #0x75,(0x10a,%a5)
seq %d0
move.b %d1,%d3
and.b %d0,%d3
bpl.s 1f
move.l (-0xc,%fp),%d0
move.w %d2,%d1
add.l (-8,%fp),%d0
ext.l %d1
add.l %d1,%d0
move.l %d0,(0x100,%a5)
1:
movem.l (-0x20,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
.Lc1:
.short 0x0000,0x0000
.globl SIZE_CLASS
SIZE_CLASS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w #1,(0x106,%a5)
move.w #2,(0x104,%a5)
move.b #0x75,(0x10a,%a5)
clr.b (0x108,%a5)
bsr.w PROCESSFILE
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SIZE_CLASS","aw",@nobits
.balign 4
.Ldata:
.space 268
