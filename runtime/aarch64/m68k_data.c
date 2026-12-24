/* runtime/aarch64/m68k_data.c - the start-up code of programs compiled with
   `dpc --m68k-data' (docs/dcc-data-model.md; bead domain-pascal-x7c92).

   Their pointers are the lower half of an address: macOS loads an arm64
   program just above 4 GB, and its main thread's stack and what mmap gives
   for a hint there are below 6 GB as well.  Nothing promises it, so it is
   checked.  Then each cell of an address in the units' data, which the
   assembler could only write as a distance, becomes a pointer. */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define LOW 0x100000000ull
#define HIGH 0x180000000ull

extern int32_t fix_start __asm("section$start$__DATA$__dpc_fix");
extern int32_t fix_end __asm("section$end$__DATA$__dpc_fix");

typedef uint32_t cell __attribute__((aligned(2), may_alias));

static void check(const void *p, const char *what)
{
    uintptr_t a = (uintptr_t)p;
    if (a < LOW || a >= HIGH) {
        fprintf(stderr, "dpc: %s at %p, not between 4 and 6 GB: --m68k-data cannot run\n", what, p);
        abort();
    }
}

/* Named by each unit, so that this file is linked. */
__attribute__((constructor)) void dpc_m68k_data_start(void)
{
    int here;
    check(&here, "the stack");
    check(&fix_start, "the data");
    check((const void *)dpc_m68k_data_start, "the code");
    for (int32_t *e = &fix_start; e < &fix_end; e++) {
        cell *c = (cell *)((char *)e + *e);
        char *target = (char *)c + (int32_t)*c;
        check(target, "a name's address");
        *c = __builtin_bswap32((uint32_t)(uintptr_t)target);
    }
}
