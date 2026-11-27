.text
.globl RUN
RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
.balignw 4,0x2048
1:
jsr (Q).l
move.w (%a5),%d0
cmpi.w #4,%d0
bcc.s 1b
add.w %d0,%d0
move.w (7f,%pc,%d0.w),%d0
jmp (7f,%pc,%d0.w)
7:
.short 8f-7b
.short 4f-7b
.short 5f-7b
.short 6f-7b
4:
move.w #1,(2,%a5)
bra.s 1b
5:
move.w #2,(2,%a5)
bra.s 1b
6:
move.w #3,(2,%a5)
bra.s 1b
8:
move.w #9,(2,%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CASE_EXIT_ARM","aw",@nobits
.balign 4
.Ldata:
.space 4
