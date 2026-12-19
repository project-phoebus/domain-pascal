.text
.globl EQ
EQ:
link.w %fp,#-4
movem.l %a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
clr.w (%a0)
moveq #7,%d0
movea.l #UID_NIL,%a1
lea (8,%a5),%a2
.balignw 4,0x2048
2:
lea (-8,%a2),%a3
lea (%a1),%a4
moveq #1,%d1
cmpm.l (%a4)+,(%a3)+
bne.s 4f
cmpm.l (%a4)+,(%a3)+
bne.s 4f
addq.w #1,(%a0)
4:
addq.l #8,%a2
dbf %d0,2b
movem.l (-0x14,%fp),%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LOOP_BASE","aw",@nobits
.balign 4
.Ldata:
.space 64
