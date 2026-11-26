.text
.globl NUL_STRING_ASSIGN_$RUN
NUL_STRING_ASSIGN_$RUN:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
move.l #0x61626300,(%a0)+
move.l #0x20202020,%d0
move.l %d0,(%a0)+
pea (.Lc0,%pc)
pea (%a5)
jsr (EXEC_$LOG_MEM).l
addq.w #8,%sp
lea (-8,%fp),%a0
move.w #0x6162,(%a0)+
move.b #0,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
move.l %d0,(%a0)+
pea (.Lc0,%pc)
pea (-8,%fp)
jsr (EXEC_$LOG_MEM).l
addq.w #8,%sp
lea (.Lc1,%pc),%a0
lea (8,%a5),%a1
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
move.b (%a0)+,(%a1)+
move.l #0x20202020,%d0
move.b %d0,(%a1)+
move.w #0xfd,%d1
.balignw 4,0x2048
1:
move.l %d0,(%a1)+
dbf %d1,1b
pea (.Lc2,%pc)
pea (8,%a5)
jsr (EXEC_$LOG_MEM).l
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0008
.Lc2:
.short 0x000c
.balignw 4,0x2048
.Lc1:
.short 0x556e,0x6162,0x6c65,0x0000
.balignw 4,0x2048
.section ".bss.moddata.NUL_STRING_ASSIGN","aw",@nobits
.balign 4
.Ldata:
.space 1032
