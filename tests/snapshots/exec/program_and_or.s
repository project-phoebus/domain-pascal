.text
.globl POF_$RUN
POF_$RUN:
link.w %fp,#-0x14
movem.l %d2-%d7,-(%sp)
clr.w %d2
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
2:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bmi.s 5f
cmpi.w #1,%d4
bne.s 4f
cmpi.w #1,(-0xa,%fp)
bne.s 4f
5:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
4:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bmi.s 7f
cmpi.w #1,%d4
bne.s 6f
cmpi.w #1,(-0xa,%fp)
bne.s 6f
7:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
6:
.balignw 4,0x2048
8:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 9f
9:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 10f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 11f
10:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bmi.s 8b
cmpi.w #1,%d4
bne.s 12f
cmpi.w #1,(-0xa,%fp)
beq.s 8b
12:
11:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,2b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
14:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 16f
cmpi.w #1,%d4
beq.s 17f
cmpi.w #1,(-0xa,%fp)
bne.s 16f
17:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
16:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 18f
cmpi.w #1,%d4
beq.s 19f
cmpi.w #1,(-0xa,%fp)
bne.s 18f
19:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
18:
.balignw 4,0x2048
20:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 21f
21:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 22f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 23f
22:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 24f
cmpi.w #1,%d4
beq.s 20b
cmpi.w #1,(-0xa,%fp)
beq.s 20b
24:
23:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,14b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
26:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
cmpi.w #1,%d4
seq %d6
or.b %d6,%d5
bpl.s 29f
cmpi.w #1,%d4
bne.s 28f
cmpi.w #1,(-0xa,%fp)
bne.s 28f
29:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
28:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
cmpi.w #1,%d4
seq %d6
or.b %d6,%d5
bpl.s 31f
cmpi.w #1,%d4
bne.s 30f
cmpi.w #1,(-0xa,%fp)
bne.s 30f
31:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
30:
.balignw 4,0x2048
32:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 33f
33:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 34f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 35f
34:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
cmpi.w #1,%d4
seq %d6
or.b %d6,%d5
bpl.s 32b
cmpi.w #1,%d4
bne.s 36f
cmpi.w #1,(-0xa,%fp)
beq.s 32b
36:
35:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,26b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
38:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
sne %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bpl.s 40f
cmpi.w #1,%d4
bne.s 41f
cmpi.w #1,(-0xa,%fp)
bne.s 40f
41:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
40:
cmpi.w #1,%d1
sne %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bpl.s 42f
cmpi.w #1,%d4
bne.s 43f
cmpi.w #1,(-0xa,%fp)
bne.s 42f
43:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
42:
.balignw 4,0x2048
44:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 45f
45:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 46f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 47f
46:
cmpi.w #1,%d1
sne %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bpl.s 48f
cmpi.w #1,%d4
bne.s 44b
cmpi.w #1,(-0xa,%fp)
beq.s 44b
48:
47:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,38b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
50:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
moveq #2,%d6
moveq #0x1f,%d7
cmp.w %d3,%d7
btst %d3,%d6
sls %d6
and.b %d6,%d5
bmi.s 53f
cmpi.w #1,%d4
bne.s 52f
move.w (-0xa,%fp),%d5
moveq #0x1f,%d6
cmp.w %d5,%d6
bcs.s 54f
moveq #2,%d6
btst %d5,%d6
bhi.s 52f
54:
53:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
52:
cmpi.w #1,%d1
seq %d5
moveq #2,%d6
moveq #0x1f,%d7
cmp.w %d3,%d7
btst %d3,%d6
sls %d6
and.b %d6,%d5
bmi.s 56f
cmpi.w #1,%d4
bne.s 55f
move.w (-0xa,%fp),%d5
moveq #0x1f,%d6
cmp.w %d5,%d6
bcs.s 57f
moveq #2,%d6
btst %d5,%d6
bhi.s 55f
57:
56:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
55:
.balignw 4,0x2048
58:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 59f
59:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 60f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 61f
60:
cmpi.w #1,%d1
seq %d5
moveq #2,%d6
moveq #0x1f,%d7
cmp.w %d3,%d7
btst %d3,%d6
sls %d6
and.b %d6,%d5
bmi.s 58b
cmpi.w #1,%d4
bne.s 62f
move.w (-0xa,%fp),%d5
moveq #0x1f,%d6
cmp.w %d5,%d6
bcs.s 58b
moveq #2,%d6
btst %d5,%d6
bls.s 58b
62:
61:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,50b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
65:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d4
bne.s 67f
cmpi.w #1,%d1
bne.s 67f
cmpi.w #1,%d3
bne.s 67f
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
67:
cmpi.w #1,%d4
bne.s 68f
cmpi.w #1,%d1
bne.s 68f
cmpi.w #1,%d3
bne.s 68f
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
68:
.balignw 4,0x2048
69:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 70f
70:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 71f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 72f
71:
cmpi.w #1,%d4
bne.s 73f
cmpi.w #1,%d1
bne.s 74f
cmpi.w #1,%d3
beq.s 69b
74:
73:
72:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,65b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
76:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d5
beq.s 79f
cmpi.w #1,%d4
beq.s 80f
cmpi.w #1,%d1
beq.s 81f
cmpi.w #1,%d3
bne.s 78f
81:
80:
79:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
78:
cmpi.w #1,(-0xa,%fp)
beq.s 83f
cmpi.w #1,%d4
beq.s 84f
cmpi.w #1,%d1
beq.s 85f
cmpi.w #1,%d3
bne.s 82f
85:
84:
83:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
82:
.balignw 4,0x2048
86:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 87f
87:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 88f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 89f
88:
cmpi.w #1,(-0xa,%fp)
beq.s 86b
cmpi.w #1,%d4
beq.s 86b
cmpi.w #1,%d1
beq.s 86b
cmpi.w #1,%d3
beq.s 86b
89:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,76b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
91:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 94f
cmpi.w #1,%d4
bne.s 93f
cmpi.w #1,(-0xa,%fp)
bne.s 93f
94:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
93:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 96f
cmpi.w #1,%d4
bne.s 95f
cmpi.w #1,(-0xa,%fp)
bne.s 95f
96:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
95:
.balignw 4,0x2048
97:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 98f
98:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 99f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 100f
99:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 97b
cmpi.w #1,%d4
bne.s 101f
cmpi.w #1,(-0xa,%fp)
beq.s 97b
101:
100:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,91b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
103:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 105f
cmpi.w #1,%d4
bne.s 106f
cmpi.w #1,(-0xa,%fp)
beq.s 105f
106:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
105:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 107f
cmpi.w #1,%d4
bne.s 108f
cmpi.w #1,(-0xa,%fp)
beq.s 107f
108:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
107:
.balignw 4,0x2048
109:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 110f
110:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 111f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 112f
111:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
or.b %d6,%d5
bmi.s 113f
cmpi.w #1,%d4
bne.s 109b
cmpi.w #1,(-0xa,%fp)
bne.s 109b
113:
112:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,103b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.w (-0xc,%fp)
clr.w (-0xe,%fp)
clr.w (-0x10,%fp)
moveq #0xf,%d0
clr.w (-2,%fp)
.balignw 4,0x2048
115:
moveq #1,%d1
move.w (-2,%fp),%d3
and.w (-2,%fp),%d1
ext.l %d3
move.w (-2,%fp),%d4
lsr.l #1,%d3
ext.l %d4
andi.l #1,%d3
lsr.l #2,%d4
move.w (-2,%fp),%d5
andi.l #1,%d4
ext.l %d5
lsr.l #3,%d5
andi.l #1,%d5
move.w %d5,(-0xa,%fp)
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 118f
cmpi.w #1,%d4
beq.s 117f
cmpi.w #1,(-0xa,%fp)
beq.s 117f
118:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xc,%fp),%d5
move.w %d5,(-0xc,%fp)
117:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 120f
cmpi.w #1,%d4
beq.s 119f
cmpi.w #1,(-0xa,%fp)
beq.s 119f
120:
moveq #1,%d5
move.w (-2,%fp),%d6
lsl.w %d6,%d5
or.w (-0xe,%fp),%d5
move.w %d5,(-0xe,%fp)
119:
.balignw 4,0x2048
121:
move.w %d1,%d5
add.w %d3,%d5
lsr.b #1,%d5
bcc.w 122f
122:
addq.w #1,%d2
cmpi.w #1,%d2
ble.s 123f
moveq #1,%d1
move.w (-2,%fp),%d2
lsl.w %d2,%d1
or.w (-0x10,%fp),%d1
move.w %d1,(-0x10,%fp)
bra.s 124f
123:
cmpi.w #1,%d1
seq %d5
cmpi.w #1,%d3
seq %d6
and.b %d6,%d5
bpl.s 121b
cmpi.w #1,%d4
beq.s 125f
cmpi.w #1,(-0xa,%fp)
bne.s 121b
125:
124:
clr.w %d2
addq.w #1,(-2,%fp)
dbf %d0,115b
pea (-0xc,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0xe,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (-0x10,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x2c,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
