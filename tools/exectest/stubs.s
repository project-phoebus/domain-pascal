| tools/exectest/stubs.s - the logging stubs of the execution tests
| (tests/exec/README.md).  Each label is an entry point the runner
| (tools/exectest/runner.c) recognises by its address and runs in C; the
| body, an `illegal', is never executed.

	.section	".text.exec_stubs","ax",@progbits
	.balign	2
	.irp	n,LOG_L,LOG_W,LOG_UW,LOG_C,LOG_BOOL,LOG_X,LOG_MEM,LOGV_L,LOGV_W,LOGV_C,ID_L,ID_W,ID_BOOL,ID_P,CLOBBER,MARK,NOSAVE,NOSAVE_W,NOSAVE_ID_L
	.globl	EXEC_$\n
EXEC_$\n:
	illegal
	.endr

| The floating point interpreter (runner.c, run_fpp) and its entries
| that load SA first (fpp_$esla, fpp_$eslv, fpp_$eslc).
	.irp	n,,ESLA,ESLV,ESLC
	.globl	FPP_$\n
FPP_$\n:
	illegal
	.endr

| The Pascal run time's WRITE and WRITELN (runner.c, run_pas_write).
	.globl	PAS_$WRITE
PAS_$WRITE:
	illegal
	.globl	PAS_$WRITELN
PAS_$WRITELN:
	illegal
| Its OPEN, REWRITE and CLOSE of a text file (runner.c, run_pas_file).
	.globl	PAS_$OPEN
PAS_$OPEN:
	illegal
	.globl	PAS_$REWRITE
PAS_$REWRITE:
	illegal
	.globl	PAS_$CLOSE
PAS_$CLOSE:
	illegal
| RESET, PUT, GET and EOF of a file of records; EOLN of a text file.
	.irp	n,RESET,PUT,GET,EOF,EOLN
	.globl	PAS_$\n
PAS_$\n:
	illegal
	.endr
| Its varying strings (runner.c, run_pas_string).
	.globl	PAS_$CTOV
PAS_$CTOV:
	illegal
	.globl	PAS_$SUBSTR
PAS_$SUBSTR:
	illegal
	.globl	PAS_$APPEND
PAS_$APPEND:
	illegal
	.globl	PAS_$PTOC
PAS_$PTOC:
	illegal
	.globl	PAS_$CTOP
PAS_$CTOP:
	illegal
	.globl	PAS_$STR_COMPARE
PAS_$STR_COMPARE:
	illegal
| The Pascal run time's READ and READLN (runner.c, run_pas_read).
	.globl	PAS_$READ
PAS_$READ:
	illegal
	.globl	PAS_$READLN
PAS_$READLN:
	illegal

| The Pascal run time's non-local goto, pas_$nlg2 (../source
| lib/pmlib/pas_$nlg.s, SR10.2 0xFC6E), reduced to what the tests need:
| the frame pointer argument (pushed last) and the label; the frames are
| left until the target's, SP set to just above the return address of
| the last frame left (the target's SP at its call), and the label
| jumped to.  No floating point descriptor, no SR9 entry, no stack
| adjustment at the label.
	.globl	CACHE_$CLEAR
	.globl	PAS_$NLG2
CACHE_$CLEAR:
	rts

PAS_$NLG2:
	addq.l	#4,%sp
	movea.l	(%sp)+,%a0
	movea.l	(%sp)+,%a1
1:	lea	(8,%fp),%a2
	movea.l	(%fp),%fp
	cmpa.l	%fp,%a0
	bne.s	1b
	movea.l	%a2,%sp
	jmp	(%a1)

| A cleanup handler, as pfm_$cleanup's (ref 5.5.6, p. 5-19): fault_$catch
| notes A5, A6, SP and its return address in its record and returns 0;
| fault_$throw returns 1 from the call that filled the record, every other
| register overwritten.
	.globl	FAULT_$CATCH
FAULT_$CATCH:
	movea.l	(4,%sp),%a0
	move.l	%a5,(%a0)+
	move.l	%fp,(%a0)+
	move.l	%sp,(%a0)+
	move.l	(%sp),(%a0)
	moveq	#0,%d0
	rts
	.globl	FAULT_$THROW
FAULT_$THROW:
	movea.l	(4,%sp),%a0
	movea.l	(%a0)+,%a5
	movea.l	(%a0)+,%fp
	movea.l	(%a0)+,%sp
	move.l	(%a0),(%sp)
	move.l	#0x0BADF00D,%d0
	.irp	r,d1,d2,d3,d4,d5,d6,d7,a0,a1,a2,a3,a4
	move.l	%d0,%\r
	.endr
	moveq	#1,%d0
	rts

| A "device register" (runner.c): each word read returns the next value.
	.section	".data.exec_stubs","aw",@progbits
	.balign	2
| The standard output file variable (its address passed; not read).
	.globl	PAS_$OUTPUT
PAS_$OUTPUT:
	.short	0
| The standard input file variable (its address passed; not read).
	.globl	PAS_$INPUT
PAS_$INPUT:
	.short	0
	.globl	EXEC_$COUNTER
EXEC_$COUNTER:
	.short	0
