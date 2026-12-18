/*
 * tools/sau31/head.S - a test program's header for the SAU 31 PROM
 * (sau31-prom docs/interface.md, section 3, "The program header"):
 * loaded at PROM_END, started at dpc_start (tools/sau31/rt.c).
 */
#include "prom_if.h"

	.section .head, "a"
	.word	PROM_END		// load
	.word	dpc_start		// start
	.hword	PROM_MACHINE_TYPE	// machine type
	.hword	0
