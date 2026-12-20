.text
SEL:
link.w %fp,#-8
move.b (6,%a5),%d0
ext.w %d0
tst.w %d0
beq.s 2f
cmpi.w #-1,%d0
beq.s 3f
bra.s 4f
2:
moveq #1,%d0
bra.s 1f
3:
moveq #2,%d0
bra.s 1f
4:
moveq #3,%d0
1:
unlk %fp
rts
.globl DISASM_FORMS
DISASM_FORMS:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l #0x1000000,(%a5)
move.w #8,(4,%a5)
clr.l %d0
subq.l #2,%sp
and.l (%a5),%d0
bne.s 3f
moveq #-1,%d0
and.w (4,%a5),%d0
beq.s 1f
3:
st %d0
bra.s 2f
1:
clr.b %d0
2:
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
move.l #0x1000010,(%a5)
clr.w (4,%a5)
clr.l %d0
subq.l #2,%sp
and.l (%a5),%d0
bne.s 6f
moveq #-1,%d0
and.w (4,%a5),%d0
beq.s 4f
6:
st %d0
bra.s 5f
4:
clr.b %d0
5:
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
clr.b (6,%a5)
subq.l #2,%sp
bsr.w SEL
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
st (6,%a5)
subq.l #2,%sp
bsr.w SEL
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
move.b #5,(6,%a5)
subq.l #2,%sp
bsr.w SEL
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.DISASM_FORMS","aw",@nobits
.balign 4
.Ldata:
.space 8
