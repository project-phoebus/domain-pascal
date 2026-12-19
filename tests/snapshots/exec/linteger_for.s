.text
.globl BOUND
BOUND:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
movea.l (8,%fp),%a0
tst.l (%a0)
beq.s 1f
move.l (%a0),%d0
subq.l #1,%d0
.balignw 4,0x2048
2:
addq.l #1,(%a5)
dbf %d0,2b
clr.w %d0
subq.l #1,%d0
bcc.s 2b
1:
pea (%a5)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl WORDS
WORDS:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
movea.l (8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
beq.s 1f
move.l %d0,%d1
moveq #1,%d0
subq.l #1,%d1
.balignw 4,0x2048
2:
add.l %d0,(%a5)
addq.l #1,%d0
dbf %d1,2b
clr.w %d1
subq.l #1,%d1
bcc.s 2b
1:
pea (%a5)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
movea.l (8,%fp),%a0
move.l (%a0),%d0
addq.l #1,%d0
beq.s 1f
move.l %d0,%d1
subq.l #1,%d1
.balignw 4,0x2048
2:
addq.l #1,(%a5)
dbf %d1,2b
clr.w %d1
subq.l #1,%d1
bcc.s 2b
1:
pea (%a5)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl PRODUCT
PRODUCT:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w (%a0),%d0
muls.w (%a1),%d0
beq.s 1f
move.l %d0,%d1
subq.l #1,%d1
.balignw 4,0x2048
2:
addq.l #1,(%a5)
dbf %d1,2b
clr.w %d1
subq.l #1,%d1
bcc.s 2b
1:
pea (%a5)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl LF_$RUN
LF_$RUN:
link.w %fp,#0
pea (.Lc0,%pc)
bsr.w BOUND
addq.w #4,%sp
pea (.Lc1,%pc)
bsr.w BOUND
addq.w #4,%sp
pea (.Lc2,%pc)
bsr.w BOUND
addq.w #4,%sp
pea (.Lc3,%pc)
bsr.w BOUND
addq.w #4,%sp
pea (.Lc4,%pc)
bsr.w WORDS
addq.w #4,%sp
pea (.Lc5,%pc)
bsr.w WORDS
addq.w #4,%sp
pea (.Lc2,%pc)
bsr.w SUM
addq.w #4,%sp
pea (.Lc5,%pc)
pea (.Lc6,%pc)
bsr.w PRODUCT
addq.w #8,%sp
pea (.Lc7,%pc)
pea (.Lc4,%pc)
bsr.w PRODUCT
addq.w #8,%sp
pea (.Lc8,%pc)
pea (.Lc9,%pc)
bsr.w PRODUCT
addq.w #8,%sp
pea (.Lc10,%pc)
pea (.Lc11,%pc)
bsr.w PRODUCT
unlk %fp
rts
.Lc4:
.short 0x0000
.Lc11:
.short 0x03e8
.Lc10:
.short 0x012c
.Lc9:
.short 0xfffc
.Lc8:
.short 0xfffb
.Lc7:
.short 0x0009
.Lc6:
.short 0x0002
.Lc5:
.short 0x0003
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000
.Lc3:
.short 0x0001,0x1170
.Lc2:
.short 0x0000,0x0003
.Lc1:
.short 0x0000,0x0001
.balignw 4,0x2048
.section ".bss.moddata.LINTEGER_FOR","aw",@nobits
.balign 4
.Ldata:
.space 4
