/* tools/sau31/include/stdio.h - the little of <stdio.h> the execution
   tests' C (generated drivers, tools/exectest/a64_stubs.c) use, for a
   freestanding program the SAU 31 PROM runs (tools/sau31/rt.c). */
#ifndef DPC_SAU31_STDIO_H
#define DPC_SAU31_STDIO_H

int printf(const char *fmt, ...);
#define fflush(f) ((void)0)
#define stdout 0

#endif
