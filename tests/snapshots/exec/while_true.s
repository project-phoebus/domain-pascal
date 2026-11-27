.text
.globl WHILE_TRUE
WHILE_TRUE:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.w %d2
.balignw 4,0x2048
1:
addq.w #1,%d2
cmpi.w #5,%d2
ble.s 1b
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WHILE_TRUE","aw",@nobits
.balign 4
.Ldata:
.space 4
