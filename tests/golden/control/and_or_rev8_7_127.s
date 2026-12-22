.text
.globl WHOLE_CONDITION
WHOLE_CONDITION:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
movea.l %a0,%a5
move.w (8,%fp),%d2
move.w (0xa,%fp),%d3
move.w (0xc,%fp),%d0
cmpi.w #3,%d0
bne.s 1f
cmpi.w #1,%d2
bne.s 1f
cmpi.w #2,%d3
bne.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
addq.w #4,%sp
1:
cmpi.w #4,%d2
beq.s 3f
cmpi.w #5,%d3
ble.s 2f
3:
subq.l #2,%sp
move.w #2,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
2:
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl UNDER_NOT
UNDER_NOT:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
movea.l %a0,%a5
move.w (8,%fp),%d2
move.w (0xa,%fp),%d0
cmpi.w #1,%d2
seq %d1
cmpi.w #2,%d0
seq %d3
and.b %d3,%d1
bmi.s 1f
subq.l #2,%sp
move.w #3,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
addq.w #4,%sp
1:
movea.l (-0x68,%a5),%a0
jsr (%a0)
cmpi.w #3,%d0
seq %d0
tst.w %d2
seq %d1
or.b %d1,%d0
bmi.s 2f
subq.l #2,%sp
move.w #4,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
2:
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl BOOLEANS
BOOLEANS:
link.w %fp,#0
movem.l %a2/%a5,-(%sp)
movea.l %a0,%a5
movea.l (0xc,%fp),%a2
movea.l (8,%fp),%a0
move.b (%a0),%d0
and.b (%a2),%d0
bpl.s 1f
subq.l #2,%sp
move.w #5,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
addq.w #4,%sp
1:
movea.l (-0x6c,%a5),%a0
jsr (%a0)
and.b (%a2),%d0
bpl.s 2f
subq.l #2,%sp
move.w #6,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
2:
movem.l (-8,%fp),%a2/%a5
unlk %fp
rts
.globl MEMBERS
MEMBERS:
link.w %fp,#0
movem.l %d2-%d3/%a5,-(%sp)
movea.l %a0,%a5
move.b (8,%fp),%d2
move.w (0xe,%fp),%d3
cmpi.b #0x30,%d2
scc %d0
movea.l (0xa,%fp),%a0
and.b (%a0),%d0
bpl.s 1f
cmpi.b #0x39,%d2
bhi.s 1f
subq.l #2,%sp
move.w #7,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
addq.w #4,%sp
1:
cmpi.w #2,%d3
ble.s 2f
cmpi.b #0x61,%d2
beq.s 3f
cmpi.b #0x62,%d2
bne.s 2f
3:
subq.l #2,%sp
move.w #8,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
2:
movem.l (-0xc,%fp),%d2-%d3/%a5
unlk %fp
rts
.globl CALL_COMPARED
CALL_COMPARED:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
movea.l %a0,%a5
movea.l (-0x68,%a5),%a0
jsr (%a0)
cmpi.w #1,%d0
seq %d2
tst.b %d2
bpl.s 1f
subq.l #2,%sp
move.w #9,-(%sp)
movea.l (-0x64,%a5),%a0
jsr (%a0)
1:
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
.globl LABELS
LABELS:
link.w %fp,#0
pea (%a5)
movea.l %a0,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
cmpi.w #1,%d1
beq.s 2f
cmpi.w #2,%d1
beq.s 2f
cmpi.w #0x1f4,%d1
beq.s 3f
bra.s 1f
2:
subq.l #2,%sp
move.w #0xa,-(%sp)
bra.s 4f
3:
subq.l #2,%sp
move.w #0xb,-(%sp)
4:
movea.l (-0x64,%a5),%a0
jsr (%a0)
1:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.AND_OR_REV8_7_127","aw",@progbits
.balign 4
.long FOLDING
.long MY_PID
.long HIT
LABELS$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long LABELS
.long 0
CALL_COMPARED$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long CALL_COMPARED
.long 0
MEMBERS$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long MEMBERS
.long 0
BOOLEANS$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long BOOLEANS
.long 0
UNDER_NOT$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long UNDER_NOT
.long 0
WHOLE_CONDITION$ecb:
.short 0x41f9
.long .Ldata
.short 0x4ef9
.long WHOLE_CONDITION
.long 0
.Ldata:
