.text
.globl LCE_$RUN
LCE_$RUN:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
cmpi.w #0x1f,%d0
sls %d0
move.w (%a5),%d1
move.l #0x5f84006,%d2
moveq #0x1f,%d3
cmp.w %d1,%d3
btst %d1,%d2
shi %d1
and.b %d1,%d0
move.b %d0,(2,%a5)
pea (2,%a5)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
move.w (%a5),%d0
move.l #0x5f84006,%d1
moveq #0x1f,%d2
cmp.w %d0,%d2
btst %d0,%d1
shi %d0
move.b %d0,(2,%a5)
pea (2,%a5)
jsr (EXEC_$LOG_BOOL).l
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LCE","aw",@nobits
.balign 4
.Ldata:
.space 4
