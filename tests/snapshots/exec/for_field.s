.text
.globl FOR_FIELD
FOR_FIELD:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.w (2,%a5)
moveq #9,%d0
move.w #1,(%a5)
.balignw 4,0x2048
2:
move.w (2,%a5),%d1
add.w (%a5),%d1
move.w %d1,(2,%a5)
addq.w #1,(%a5)
dbf %d0,2b
subq.l #2,%sp
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
clr.w (2,%a5)
moveq #5,%d0
move.w #9,(4,%a5)
.balignw 4,0x2048
5:
addq.w #1,(2,%a5)
subq.w #1,(4,%a5)
dbf %d0,5b
subq.l #2,%sp
move.w (2,%a5),-(%sp)
jsr (EXEC_$MARK).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.FOR_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 8
