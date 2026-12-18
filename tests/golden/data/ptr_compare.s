.text
.globl P_$SET
P_$SET:
link.w %fp,#-4
movem.l %a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
pea (%a2)
jsr (FIND_PCB).l
addq.w #4,%sp
movea.l %a0,%a3
cmpa.l (%a5),%a3
bne.s 1f
pea (%a2)
jsr (STOP_TIMER).l
1:
clr.l (%a3)
movem.l (-0x10,%fp),%a2-%a3/%a5
unlk %fp
rts
.globl P_$TWO
P_$TWO:
link.w %fp,#0
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (%a0),%a0
cmpa.l (4,%a1),%a0
beq.s 1f
pea (.Lc0,%pc)
jsr (STOP_TIMER).l
1:
unlk %fp
rts
.Lc0:
.short 0x0001
.globl P_$FIELD
P_$FIELD:
link.w %fp,#0
movea.l (8,%fp),%a0
lea (8,%a0),%a1
cmpa.l (0x10,%a0),%a1
beq.s 1f
pea (.Lc0,%pc)
jsr (STOP_TIMER).l
1:
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.PTR_COMPARE","aw",@nobits
.balign 4
.Ldata:
.space 4
