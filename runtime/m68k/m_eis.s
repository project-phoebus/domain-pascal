/*
 * runtime/m68k/m_eis.s - dpc's m68k run-time library: M$EIS$LLL, the power
 * of two integers, `x ** y' (bead domain-pascal-jpbco).
 *
 * Origin: m$eis$lll of ../source/lib/syslib/int$arith.s, a transcription of
 * SR10.2 /lib/syslib 0x00008540 (hand-written assembly).  Two changes, as
 * it is a module of its own here: the names are upper case, as dpc writes
 * external names, and M$MIS$LLL is called with `jsr abs.l' for `bsr.w'.
 *
 * It is not in the kernel: no SAU2 map segment has it, so it has no entry
 * in tests/conformance/manifest.txt.  An object of its own, so that a link
 * without a power does not take it.
 *
 * (8,A6) x, (12,A6) y, both longwords; the result in D0.  A zero x gives 0
 * at once, for y = 0 too; a negative y gives 0 unless x is 1 or -1.  D1 and
 * D2 are kept, and A0 and A1 untouched but by M$MIS$LLL.
 */

        .section ".text.M$EIS","ax",@progbits
        .balign 2

        .global M$EIS$LLL
M$EIS$LLL:
        link    %fp,#0
        move.l  (8,%fp),%d0
        beq.s   5f
        movem.l %d1-%d2,-(%sp)
        moveq   #1,%d2
        move.l  (12,%fp),%d1
        bgt.s   4f
        beq.s   6f
        cmp.l   %d2,%d0
        beq.s   6f
        cmpi.l  #-1,%d0
        bne.s   1f
        btst    #0,%d1
        beq.s   6f
        neg.l   %d2
        bra.s   6f
1:      moveq   #0,%d2
        bra.s   6f
2:      move.l  %d0,-(%sp)
        move.l  %d2,-(%sp)
        jsr     (M$MIS$LLL).l
        addq.l  #4,%sp
        move.l  %d0,%d2
        move.l  (%sp)+,%d0
3:      move.l  %d0,-(%sp)
        move.l  %d0,-(%sp)
        jsr     (M$MIS$LLL).l
        addq.l  #8,%sp
4:      lsr.l   #1,%d1
        bcc.s   3b
        bne.s   2b
        move.l  %d0,-(%sp)
        move.l  %d2,-(%sp)
        jsr     (M$MIS$LLL).l
        addq.l  #8,%sp
        movem.l (%sp)+,%d1-%d2
5:      unlk    %fp
        rts
6:      move.l  %d2,%d0
        movem.l (%sp)+,%d1-%d2
        unlk    %fp
        rts
