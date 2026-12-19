.text
.globl NW_$INTEGER
NW_$INTEGER:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
move.w (%a0),%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
ext.l %d1
subq.l #1,%d1
movea.l (0x10,%fp),%a0
cmp.l %d1,%d0
sle %d1
move.b %d1,(%a0)
unlk %fp
rts
.globl NW_$BOTH
NW_$BOTH:
link.w %fp,#0
movea.l (0xc,%fp),%a0
clr.l %d0
clr.l %d1
move.w (%a0),%d0
movea.l (8,%fp),%a0
move.w (%a0),%d1
addq.l #1,%d1
movea.l (0x10,%fp),%a0
cmp.l %d1,%d0
sne %d1
move.b %d1,(%a0)
unlk %fp
rts
.globl NW_$CONSTANT
NW_$CONSTANT:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.l %d0
move.w (%a0),%d0
addq.l #1,%d0
movea.l (0xc,%fp),%a0
cmpi.l #0x10,%d0
scc %d0
move.b %d0,(%a0)
unlk %fp
rts
.balignw 4,0x2048
