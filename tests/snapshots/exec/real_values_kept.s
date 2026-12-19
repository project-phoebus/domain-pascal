.text
BOTH:
link.w %fp,#-0x10
movem.l %d2-%d5/%a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
pea (-0xc,%fp)
move.l (%a3),-(%sp)
move.l (%a2),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0x0000,0xff3e
move.l (-0xc,%fp),(-8,%fp)
pea (-0xc,%fp)
move.l (%a3),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x3f80,0x0000,0xff3e
move.l (-0xc,%fp),(%a3)
pea (-0x10,%fp)
move.l (%a3),-(%sp)
pea (-0xc,%fp)
move.l (-8,%fp),-(%sp)
pea (-0xc,%fp)
move.l (%a2),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0xffd0,0xff6a,0x002c,0x42c8,0x0000,0x0004,0x0000,0xff3e
movea.l (0x10,%fp),%a0
move.l (-0x10,%fp),(%a0)
movem.l (-0x28,%fp),%d2-%d5/%a2-%a3
unlk %fp
rts
BUMP:
link.w %fp,#-8
movem.l %d2-%d5,-(%sp)
pea (-8,%fp)
move.l (%a5),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x3f80,0x0000,0xff3e
move.l (-8,%fp),(%a5)
movem.l (-0x18,%fp),%d2-%d5
unlk %fp
rts
.globl RVK_$STRAIGHT
RVK_$STRAIGHT:
link.w %fp,#-0x24
movem.l %d2-%d5,-(%sp)
move.l #0x40000000,(-4,%fp)
move.l #0x40400000,(-8,%fp)
move.w #1,(-0x16,%fp)
pea (-0x24,%fp)
pea (-0x1c,%fp)
pea (-0x20,%fp)
move.l (-8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
pea (-0x1c,%fp)
move.w (-0x16,%fp),-(%sp)
jsr (FPP_$).l
.short 0x0054,0xffd0,0xff6a,0x0024,0xffd0,0x0028,0xff3e
move.l (-0x24,%fp),(-0xc,%fp)
pea (-0x24,%fp)
pea (-0x20,%fp)
pea (-0x1c,%fp)
jsr (FPP_$ESLA).l
.short 0x0004,0xff3e
move.l (-0x24,%fp),(-0x10,%fp)
move.l #0x40800000,(-4,%fp)
pea (-0x24,%fp)
move.l (-0x10,%fp),-(%sp)
move.l (-0xc,%fp),-(%sp)
pea (-0x24,%fp)
move.l (-8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xffd0,0xff6a,0x002c,0x42c8,0x0000,0x0000,0x0004,0x0068
movem.l (-0x34,%fp),%d2-%d5
unlk %fp
rts
.globl RVK_$ALIAS
RVK_$ALIAS:
link.w %fp,#-0xc
movem.l %d2-%d5,-(%sp)
move.l #0x40000000,(-4,%fp)
pea (-8,%fp)
pea (-4,%fp)
move.l (%sp),-(%sp)
bsr.w BOTH
lea (0xc,%sp),%sp
move.l (-8,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x41c8,0x0000,0x0068
movem.l (-0x1c,%fp),%d2-%d5
unlk %fp
rts
.globl RVK_$CALLED
RVK_$CALLED:
link.w %fp,#-0x14
movem.l %d2-%d5/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l #0x40000000,(%a5)
pea (-0x10,%fp)
move.l (%a5),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4040,0x0000,0x0008,0x3f00,0x0000,0xff3e
move.l (-0x10,%fp),(-4,%fp)
bsr.w BUMP
pea (-0x10,%fp)
move.l (%a5),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4040,0x0000,0x0008,0x3f00,0x0000,0xff3e
move.l (-0x10,%fp),(-8,%fp)
bsr.w BUMP
pea (-0x10,%fp)
pea (-0x14,%fp)
move.l (-4,%fp),-(%sp)
pea (-0x14,%fp)
move.l (-8,%fp),-(%sp)
pea (-0x10,%fp)
move.l (%a5),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4040,0x0000,0xffd0,0xff6a,0x002c,0x4000,0x0000,0xffd0,0xff6a,0x002c,0x42c8,0x0000,0x0004,0x0004,0x0008,0x40a0,0x0000,0x0068
movem.l (-0x28,%fp),%d2-%d5/%a5
unlk %fp
rts
UP:
link.w %fp,#-8
movem.l %d2-%d5/%a2,-(%sp)
movea.l (%fp),%a2
pea (-8,%fp)
move.l (-4,%a2),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x4040,0x0000,0xff3e
move.l (-8,%fp),(-4,%a2)
movem.l (-0x1c,%fp),%d2-%d5/%a2
unlk %fp
rts
.globl RVK_$NESTED
RVK_$NESTED:
link.w %fp,#-0x18
movem.l %d2-%d5,-(%sp)
move.l #0x3f800000,(-4,%fp)
pea (-0x18,%fp)
pea (-0x14,%fp)
move.l (-4,%fp),-(%sp)
pea (-0x14,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x3f80,0x0000,0xffd0,0xff6a,0x002c,0x40a0,0x0000,0x0004,0xff3e
move.l (-0x18,%fp),(-8,%fp)
bsr.s UP
pea (-0x18,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x40a0,0x0000,0xff3e
move.l (-0x18,%fp),(-0xc,%fp)
move.l (-0xc,%fp),-(%sp)
move.l (-8,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x42c8,0x0000,0x0000,0x0068
movem.l (-0x28,%fp),%d2-%d5
unlk %fp
rts
.globl RVK_$LOOP
RVK_$LOOP:
link.w %fp,#-0x18
movem.l %d2-%d6,-(%sp)
move.l #0x3f800000,(-4,%fp)
clr.l (-0xc,%fp)
pea (-0x18,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0x0008,0x3f80,0x0000,0xff3e
move.l (-0x18,%fp),(-8,%fp)
moveq #9,%d6
.balignw 4,0x2048
2:
pea (-0x18,%fp)
move.l (-0xc,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0x0000,0xff3e
move.l (-0x18,%fp),(-0xc,%fp)
pea (-0x18,%fp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0008,0x3f80,0x0000,0xff3e
move.l (-0x18,%fp),(-4,%fp)
dbf %d6,2b
move.l (-0xc,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0068
movem.l (-0x2c,%fp),%d2-%d6
unlk %fp
rts
.globl RVK_$ARMS
RVK_$ARMS:
link.w %fp,#-0x20
movem.l %d2-%d6,-(%sp)
move.w (8,%fp),%d6
move.l #0x40400000,(-4,%fp)
move.l #0x40800000,(-8,%fp)
pea (-0x1c,%fp)
pea (-0x18,%fp)
move.l (-8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xffd0,0xff3e
move.l (-0x1c,%fp),(-0xc,%fp)
cmpi.w #1,%d6
bne.s 1f
move.l #0x40900000,(-4,%fp)
bra.s 2f
1:
cmpi.w #2,%d6
bne.s 3f
pea (-0x1c,%fp)
pea (-0x18,%fp)
jsr (FPP_$ESLA).l
.short 0x0008,0x4000,0x0000,0xff3e
move.l (-0x1c,%fp),(-0x10,%fp)
move.l (-0x10,%fp),-(%sp)
move.l (-0xc,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x42c8,0x0000,0x0000,0x0068
bra.s 4f
3:
2:
pea (-0x20,%fp)
pea (-0x1c,%fp)
move.l (-8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0024,0xffd0,0xff3e
move.l (-0x20,%fp),(-0x10,%fp)
cmpi.w #1,%d6
bne.s 5f
move.l (-0x1c,%fp),(-0xc,%fp)
5:
move.l (-0x10,%fp),-(%sp)
move.l (-0xc,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x42c8,0x0000,0x0000,0x0068
4:
movem.l (-0x34,%fp),%d2-%d6
unlk %fp
rts
.globl RVK_$ELEMENT
RVK_$ELEMENT:
link.w %fp,#-0x20
movem.l %d2-%d6,-(%sp)
move.w (8,%fp),%d6
moveq #3,%d0
move.w #1,(-0x1a,%fp)
.balignw 4,0x2048
2:
move.w (-0x1a,%fp),%d1
ext.l %d1
lsl.l #2,%d1
move.l #0x41100000,(-0x14,%fp,%d1.l)
addq.w #1,(-0x1a,%fp)
dbf %d0,2b
move.w %d6,(-0x1a,%fp)
pea (-0x20,%fp)
move.l (-0xc,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0xff3e
move.l (-0x20,%fp),(-0x14,%fp)
move.w %d6,%d0
ext.l %d0
lsl.l #2,%d0
move.l #0x41700000,(-0x14,%fp,%d0.l)
pea (-0x20,%fp)
move.l (-0x14,%fp),-(%sp)
pea (-0x20,%fp)
move.l (-0xc,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x002c,0x4000,0x0000,0xffd0,0xff6a,0x002c,0x42c8,0x0000,0x0004,0x0068
movem.l (-0x34,%fp),%d2-%d6
unlk %fp
rts
.globl RVK_$WHOLE
RVK_$WHOLE:
link.w %fp,#-0x18
movem.l %d2-%d6,-(%sp)
move.w (8,%fp),%d6
pea (-0x18,%fp)
pea (-0x14,%fp)
move.w %d6,-(%sp)
jsr (FPP_$).l
.short 0x0054,0xffd0,0xff3e
move.l (-0x18,%fp),(-4,%fp)
move.l (-0x14,%fp),(-8,%fp)
addq.w #7,%d6
pea (-0x18,%fp)
move.w %d6,-(%sp)
jsr (FPP_$).l
.short 0x0054,0xff3e
move.l (-0x18,%fp),(-0xc,%fp)
move.l (-0xc,%fp),-(%sp)
move.l (-8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0000,0x002c,0x4248,0x0000,0x0000,0x0068
movem.l (-0x2c,%fp),%d2-%d6
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.REAL_VALUES_KEPT","aw",@nobits
.balign 4
.Ldata:
.space 4
