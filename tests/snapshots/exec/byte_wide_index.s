.text
.globl PUT
PUT:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.w %d0
move.b (1,%a0),%d0
movea.l (0xc,%fp),%a0
mulu.w #0x520,%d0
lea (0,%a0,%d0.l),%a1
movea.l (0x10,%fp),%a0
move.w (%a0),(-0x520,%a1)
unlk %fp
rts
.globl GET
GET:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.w %d0
move.b (1,%a0),%d0
movea.l (0xc,%fp),%a0
mulu.w #0x520,%d0
lea (0,%a0,%d0.l),%a1
move.w (-0x520,%a1),%d0
unlk %fp
rts
.globl BY_CHAR
BY_CHAR:
link.w %fp,#-4
movea.l (8,%fp),%a0
clr.w %d0
move.b (%a0),%d0
movea.l (0xc,%fp),%a0
mulu.w #0x520,%d0
lea (0,%a0,%d0.l),%a1
move.w (0x51e,%a1),%d0
unlk %fp
rts
.globl BWI_$RUN
BWI_$RUN:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w #0xc7,%d0
movea.l #BWI_ITEMS,%a0
moveq #1,%d1
lea (0x520,%a0),%a0
.balignw 4,0x2048
2:
move.w %d1,(-0x520,%a0)
move.w %d1,(-2,%a0)
addq.w #1,%d1
lea (0x520,%a0),%a0
dbf %d0,2b
st (-2,%fp)
move.b #0xc8,(-1,%fp)
move.l #BWI_ITEMS,-(%sp)
pea (-2,%fp)
bsr.w GET
addq.w #8,%sp
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.b #3,(-1,%fp)
move.l #BWI_ITEMS,-(%sp)
pea (-2,%fp)
bsr.w GET
addq.w #8,%sp
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l #BWI_ITEMS,-(%sp)
pea (.Lc0,%pc)
bsr.w BY_CHAR
addq.w #8,%sp
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
movea.l #BWI_ITEMS,%a0
move.w %d2,%d0
mulu.w #0x520,%d0
move.w (-2,%a0,%d0.l),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.b #0xc8,(-1,%fp)
pea (.Lc2,%pc)
move.l #BWI_ITEMS,-(%sp)
pea (-2,%fp)
bsr.w PUT
lea (0xc,%sp),%sp
move.w (BWI_ITEMS+0x3fbe0).l,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.Lc0:
.short 0x4000
.Lc2:
.short 0x0007
.Lc1:
.short 0x00c8
.balignw 4,0x2048
.comm BWI_ITEMS,262400,4
