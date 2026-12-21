.text
.globl P
P:
link.w %fp,#-4
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (%a0),%d2
clr.l %d0
bset %d2,%d0
andi.l #-0x90019,%d0
beq.s 1f
pea (.Lc0,%pc)
jsr (PUT).l
addq.w #4,%sp
1:
move.w %d2,%d0
subq.w #1,%d0
clr.l %d1
bset %d0,%d1
andi.l #0x90018,%d1
bne.s 2f
pea (.Lc1,%pc)
jsr (PUT).l
2:
move.l (-8,%fp),%d2
unlk %fp
rts
.Lc0:
.short 0x0001
.Lc1:
.short 0x0002
.balignw 4,0x2048
