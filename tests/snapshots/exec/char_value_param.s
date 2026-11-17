.text
.globl TRIMMED_LENGTH
TRIMMED_LENGTH:
link.w %fp,#-0xc
movea.l (8,%fp),%a0
lea (-8,%fp),%a1
moveq #7,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
moveq #8,%d0
bra.s 3f
.balignw 4,0x2048
2:
move.b #0x78,(-9,%fp,%d0.w)
subq.w #1,%d0
3:
tst.w %d0
ble.s 5f
cmpi.b #0x20,(-9,%fp,%d0.w)
beq.s 2b
5:
unlk %fp
rts
.globl CVP_$RUN
CVP_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
move.l #0x61626364,(%a0)+
move.b #0x65,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
move.w %d0,(%a0)+
pea (%a5)
bsr.s TRIMMED_LENGTH
addq.w #4,%sp
move.w %d0,(-2,%fp)
subq.l #2,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (.Lc0,%pc)
pea (%a5)
jsr (EXEC_$LOG_MEM).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0008
.balignw 4,0x2048
.section ".bss.moddata.CVP","aw",@nobits
.balign 4
.Ldata:
.space 8
