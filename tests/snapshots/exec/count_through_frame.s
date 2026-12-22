.text
.globl CTF_$RUN
CTF_$RUN:
link.w %fp,#-0x1c
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
move.w %d0,%d1
ext.l %d1
move.l %d1,(4,%a5)
move.w %d0,(0xa,%a5)
clr.l %d0
move.w (%a5),%d1
subq.w #1,%d1
move.w %d1,(-0x18,%fp)
bmi.s 1f
move.w (-0x18,%fp),%d1
moveq #1,%d2
.balignw 4,0x2048
2:
move.w %d2,%d3
ext.l %d3
add.l %d3,%d0
move.w (%a5),%d3
subq.w #1,%d3
move.w %d3,(-0x18,%fp)
bmi.s 4f
move.w (-0x18,%fp),%d3
.balignw 4,0x2048
5:
addi.l #0xa,%d0
dbf %d3,5b
4:
addq.w #1,%d2
dbf %d1,2b
1:
move.w (%a5),%d1
subq.w #1,%d1
move.w %d1,(-0x18,%fp)
bmi.s 7f
move.w (-0x18,%fp),%d1
.balignw 4,0x2048
8:
move.w #1,(%a5)
addi.l #0x64,%d0
dbf %d1,8b
7:
move.l (4,%a5),%d1
subq.l #1,%d1
move.l %d1,(-0x1c,%fp)
bmi.s 10f
move.l (-0x1c,%fp),%d1
.balignw 4,0x2048
11:
move.w (0xa,%a5),%d2
subq.w #1,%d2
move.w %d2,(-0x18,%fp)
bmi.s 13f
move.w (-0x18,%fp),%d2
.balignw 4,0x2048
14:
addi.l #0xa0,%d0
dbf %d2,14b
13:
dbf %d1,11b
clr.w %d1
subq.l #1,%d1
bcc.s 11b
10:
move.l (-0x28,%fp),%d2
move.l (-0x24,%fp),%d3
movea.l (-0x20,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.CTF","aw",@progbits
.balign 4
.Ldata:
.space 12
