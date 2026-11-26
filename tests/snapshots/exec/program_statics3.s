.text
.globl PROGRAM_STATICS3
PROGRAM_STATICS3:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
jsr (PS3_$GETP).l
movea.l %a0,%a2
pea (%a2)
jsr (PS3_$USE).l
addq.w #4,%sp
pea (4,%a2)
jsr (PS3_$USE).l
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PROGRAM_STATICS3","aw",@nobits
.balign 4
.Ldata:
.space 4
