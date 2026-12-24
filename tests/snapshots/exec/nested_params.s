.text
.globl WALK
WALK:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (0xc,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
movea.l (8,%fp),%a0
jsr (%a0)
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl WALK_ON
WALK_ON:
link.w %fp,#-4
movea.l (0xc,%fp),%a0
move.w (%a0),(-2,%fp)
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
movea.l (8,%fp),%a1
move.l (%a1),-(%sp)
bsr.s WALK
unlk %fp
rts
.globl WALK_PTR
WALK_PTR:
link.w %fp,#0
move.l %d2,-(%sp)
move.w (0xc,%fp),%d2
ble.s 4f
.balignw 4,0x2048
1:
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
movea.l (8,%fp),%a0
jsr (%a0)
addq.w #4,%sp
subq.w #1,%d2
tst.w %d2
bgt.s 1b
4:
move.l (-4,%fp),%d2
unlk %fp
rts
.globl PICK
PICK:
link.w %fp,#-4
movea.l (8,%fp),%a0
jsr (%a0)
move.l (%a0),%d0
unlk %fp
rts
B:
link.w %fp,#-0x1c
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l %a1,%a2
move.w #0x41f9,(-0x1a,%fp)
lea (%a5),%a0
move.l %a0,(-0x18,%fp)
move.w #0x43f9,(-0x14,%fp)
lea (%a2),%a0
move.l %a0,(-0x12,%fp)
move.w #0x4ef9,(-0xe,%fp)
move.l #B,(-0xc,%fp)
jsr (CACHE_$CLEAR).l
subq.l #1,(8,%a2)
move.l (0x18,%a2),-(%sp)
move.l (0x14,%a2),-(%sp)
move.l (0x10,%a2),-(%sp)
move.l (0xc,%a2),-(%sp)
pea (-0x1a,%fp)
move.l (8,%a2),-(%sp)
bsr.s A
move.l %d0,(-4,%a2)
movem.l (-0x24,%fp),%a2/%a5
unlk %fp
rts
.globl A
A:
link.w %fp,#-0xc
tst.l (8,%fp)
bgt.s 1f
movea.l (0x18,%fp),%a0
jsr (%a0)
move.l %d0,(-0xc,%fp)
movea.l (0x1c,%fp),%a0
jsr (%a0)
add.l (-0xc,%fp),%d0
move.l %d0,(-4,%fp)
bra.s 2f
1:
movea.l %fp,%a1
bsr.w B
2:
move.l (-4,%fp),%d0
unlk %fp
rts
.globl ONE
ONE:
link.w %fp,#-4
moveq #1,%d0
unlk %fp
rts
.globl MINUS_ONE
MINUS_ONE:
link.w %fp,#-4
moveq #-1,%d0
unlk %fp
rts
.globl ZERO
ZERO:
link.w %fp,#-4
clr.l %d0
unlk %fp
rts
ADD:
link.w %fp,#-4
movea.l %a1,%a0
move.l (8,%fp),%d0
add.l %d0,(-4,%a0)
unlk %fp
rts
DEEPEST:
link.w %fp,#-0x30
movem.l %a2-%a3,-(%sp)
movea.l (%fp),%a2
movea.l (-4,%a2),%a3
move.l (-4,%a3),%d0
move.w #0x41f9,(-0x1e,%fp)
lea (%a5),%a0
move.l %a0,(-0x1c,%fp)
move.w #0x43f9,(-0x18,%fp)
move.l %d0,(-0x16,%fp)
move.w #0x4ef9,(-0x12,%fp)
move.l #ADD,(-0x10,%fp)
jsr (CACHE_$CLEAR).l
move.w #0x41f9,(-0x30,%fp)
lea (%a5),%a0
move.l %a0,(-0x2e,%fp)
move.w #0x43f9,(-0x2a,%fp)
move.l %a3,(-0x28,%fp)
move.w #0x4ef9,(-0x24,%fp)
move.l #INNER,(-0x22,%fp)
jsr (CACHE_$CLEAR).l
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x1e,%fp)
bsr.w WALK
addq.w #8,%sp
cmpi.l #1,(8,%a2)
ble.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x30,%fp)
bsr.w WALK
1:
movem.l (-0x38,%fp),%a2-%a3
unlk %fp
rts
INNER:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
movea.l %a1,%a0
move.l %a1,(-4,%fp)
addq.l #1,(-8,%a0)
bsr.w DEEPEST
movea.l (-0xc,%fp),%a5
unlk %fp
rts
MUL:
link.w %fp,#-0x1c
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
movea.l %a1,%a2
move.l %a1,(-4,%fp)
move.w #0x41f9,(-0x1a,%fp)
lea (%a5),%a0
move.l %a0,(-0x18,%fp)
move.w #0x43f9,(-0x14,%fp)
move.l %fp,(-0x12,%fp)
move.w #0x4ef9,(-0xe,%fp)
move.l #INNER,(-0xc,%fp)
jsr (CACHE_$CLEAR).l
move.l (-8,%a2),%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
add.l %d2,%d0
move.l %d0,(-8,%a2)
clr.l (-8,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
pea (-0x1a,%fp)
bsr.w WALK
move.l (-8,%fp),%d0
add.l %d0,(-8,%a2)
movem.l (-0x28,%fp),%d2/%a2/%a5
unlk %fp
rts
KEEP:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
add.l %d0,(%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
BY_SIBLING:
link.w %fp,#-0x2c
pea (%a2)
movea.l (%fp),%a2
move.w #0x41f9,(-0x1a,%fp)
lea (%a5),%a0
move.l %a0,(-0x18,%fp)
move.w #0x43f9,(-0x14,%fp)
lea (%a2),%a0
move.l %a0,(-0x12,%fp)
move.w #0x4ef9,(-0xe,%fp)
move.l #ADD,(-0xc,%fp)
jsr (CACHE_$CLEAR).l
move.w #0x41f9,(-0x2c,%fp)
lea (%a5),%a0
move.l %a0,(-0x2a,%fp)
move.w #0x43f9,(-0x26,%fp)
lea (%a2),%a0
move.l %a0,(-0x24,%fp)
move.w #0x4ef9,(-0x20,%fp)
move.l #KEEP,(-0x1e,%fp)
jsr (CACHE_$CLEAR).l
pea (.Lc0,%pc)
lea (-0x1a,%fp),%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
bsr.w WALK_ON
addq.w #8,%sp
subq.l #2,%sp
move.w #2,-(%sp)
pea (-0x2c,%fp)
bsr.w WALK_PTR
movea.l (-0x30,%fp),%a2
unlk %fp
rts
.Lc0:
.short 0x0003
WHERE:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
movea.l %a1,%a0
lea (4,%a5),%a1
addq.l #1,(-0xc,%a0)
movea.l %a1,%a0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl NESTED_PARAMS_$RUN
NESTED_PARAMS_$RUN:
link.w %fp,#-0x5c
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d2
move.w #0x41f9,(-0x26,%fp)
lea (%a5),%a0
move.l %a0,(-0x24,%fp)
move.w #0x43f9,(-0x20,%fp)
move.l %fp,(-0x1e,%fp)
move.w #0x4ef9,(-0x1a,%fp)
move.l #ADD,(-0x18,%fp)
jsr (CACHE_$CLEAR).l
move.w #0x41f9,(-0x38,%fp)
lea (%a5),%a0
move.l %a0,(-0x36,%fp)
move.w #0x43f9,(-0x32,%fp)
move.l %fp,(-0x30,%fp)
move.w #0x4ef9,(-0x2c,%fp)
move.l #MUL,(-0x2a,%fp)
jsr (CACHE_$CLEAR).l
move.w #0x41f9,(-0x4a,%fp)
lea (%a5),%a0
move.l %a0,(-0x48,%fp)
move.w #0x43f9,(-0x44,%fp)
move.l %fp,(-0x42,%fp)
move.w #0x4ef9,(-0x3e,%fp)
move.l #KEEP,(-0x3c,%fp)
jsr (CACHE_$CLEAR).l
move.w #0x41f9,(-0x5c,%fp)
lea (%a5),%a0
move.l %a0,(-0x5a,%fp)
move.w #0x43f9,(-0x56,%fp)
move.l %fp,(-0x54,%fp)
move.w #0x4ef9,(-0x50,%fp)
move.l #WHERE,(-0x4e,%fp)
jsr (CACHE_$CLEAR).l
clr.l (-4,%fp)
subq.l #2,%sp
move.w %d2,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
moveq #0x64,%d0
move.l %d0,(-4,%fp)
moveq #1,%d3
moveq #1,%d0
move.l %d0,(-0xc,%fp)
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d2,%d0
subq.w #1,%d0
move.w %d0,-(%sp)
pea (-0x26,%fp)
bsr.w WALK_PTR
addq.w #8,%sp
addq.l #1,(-0xc,%fp)
dbf %d3,2b
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
moveq #1,%d0
move.l %d0,(-8,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x38,%fp)
bsr.w WALK
addq.w #8,%sp
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
moveq #4,%d0
move.l %d0,(-4,%fp)
bsr.w BY_SIBLING
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-4,%fp)
subq.l #2,%sp
clr.w -(%sp)
pea (-0x38,%fp)
bsr.w WALK
addq.w #8,%sp
pea (.Lc1,%pc)
lea (-0x26,%fp),%a0
move.l %a0,(-0x14,%fp)
pea (-0x14,%fp)
bsr.w WALK_ON
addq.w #8,%sp
pea (.Lc1,%pc)
lea (-0x26,%fp),%a0
move.l %a0,(-0x14,%fp)
pea (-0x14,%fp)
bsr.w WALK_ON
addq.w #8,%sp
subq.l #2,%sp
move.w #5,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
subq.l #2,%sp
move.w #2,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x26,%fp)
bsr.w WALK
addq.w #8,%sp
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.w %d2,%d0
ext.l %d0
addq.l #1,%d0
move.l %d0,(-0x14,%fp)
pea (-0x14,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #ZERO,-(%sp)
move.l #ONE,-(%sp)
move.l #MINUS_ONE,-(%sp)
move.l #MINUS_ONE,-(%sp)
move.l #ONE,-(%sp)
pea (0xa).w
bsr.w A
lea (0x18,%sp),%sp
move.l %d0,(-0x14,%fp)
pea (-0x14,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #2,-(%sp)
pea (-0x4a,%fp)
bsr.w WALK
addq.w #8,%sp
subq.l #2,%sp
move.w #1,-(%sp)
pea (-0x4a,%fp)
bsr.w WALK
addq.w #8,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
clr.l (-0xc,%fp)
pea (-0x5c,%fp)
bsr.w PICK
addq.w #4,%sp
move.l %d0,(-0x14,%fp)
pea (-0x14,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0xc,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x68,%fp),%d2-%d3/%a5
unlk %fp
rts
.Lc1:
.short 0x0004
.balignw 4,0x2048
.section ".moddata.NESTED_PARAMS","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x00,0x03,0xe8,0x00,0x00,0x00,0x4d
