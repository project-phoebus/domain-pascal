/* tools/sau31/prog.ld - a test program for the SAU 31 PROM: file byte 0
   (its header, tools/sau31/head.S) at PROM_END, as sau31-prom's
   test/test.ld lays out its own test program. */
ENTRY(dpc_start)
SECTIONS
{
    . = 0x200000;
    .head : { KEEP(*(.head)) }
    .text : { *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.* .moddata.* .cells) }
    /* Not in the file: dpc_start clears it. */
    .bss (NOLOAD) : { __bss_start = .; *(.bss .bss.* COMMON) __bss_end = .; }
    /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) }
}
