/* tools/exectest/a64_m68k_stubs.c - a64_stubs.c for programs compiled with
   `dpc --m68k-data' (docs/dcc-data-model.md): Pascal's pointers are 32
   bits, the lower half of the address, and its data big-endian.  Only the
   routines of tests/exec/exec.ins.pas. */

#include <stdint.h>
#include <stdio.h>

typedef uint32_t pas_ptr;               /* a pointer in a register */
#define AT(p) ((const uint8_t *)(0x100000000ull + (p)))

static uint32_t rdl(pas_ptr p)
{
    const uint8_t *b = AT(p);
    return (uint32_t)b[0] << 24 | b[1] << 16 | b[2] << 8 | b[3];
}
static uint16_t rdw(pas_ptr p) { return (uint16_t)(AT(p)[0] << 8 | AT(p)[1]); }

void dpc_print_bool(unsigned b)
{
    if (b == 0xff) printf("true\n");
    else if (b == 0) printf("false\n");
    else printf("bool?0x%02x\n", b);
}

void EXEC_$LOG_L(pas_ptr v) { printf("%d\n", (int32_t)rdl(v)); }
void EXEC_$LOG_W(pas_ptr v) { printf("%d\n", (int16_t)rdw(v)); }
void EXEC_$LOG_UW(pas_ptr v) { printf("%u\n", rdw(v)); }
void EXEC_$LOG_C(pas_ptr v) { printf("%u\n", *AT(v)); }
void EXEC_$LOG_BOOL(pas_ptr v) { dpc_print_bool(*AT(v)); }
void EXEC_$LOG_X(pas_ptr v) { printf("0x%08x\n", rdl(v)); }

void EXEC_$LOG_MEM(pas_ptr v, pas_ptr n)
{
    printf("mem");
    for (unsigned i = 0; i < rdw(n) && i < 256; i++) printf(" %02x", AT(v)[i]);
    printf("\n");
}

void EXEC_$LOGV_L(int32_t v) { printf("%d\n", v); }
void EXEC_$LOGV_W(int32_t v) { printf("%d\n", (int16_t)v); }
void EXEC_$LOGV_C(int32_t v) { printf("%u\n", v & 0xff); }
void EXEC_$MARK(int32_t v) { printf("mark %d\n", (int16_t)v); }

/* Junk above the result, as in a64_stubs.c. */
int64_t EXEC_$ID_L(pas_ptr v) { return (int64_t)(0x5a5a5a5a00000000u | rdl(v)); }
int32_t EXEC_$ID_W(pas_ptr v) { return (int32_t)(0x5a5a0000u | rdw(v)); }
int32_t EXEC_$ID_BOOL(pas_ptr v) { return (int32_t)(0x5a5a5a00u | *AT(v)); }
int64_t EXEC_$ID_P(pas_ptr v) { return (int64_t)(0x5a5a5a5a00000000u | rdl(v)); }

void EXEC_$CLOBBER(void)
{
    __asm__ volatile(
        "mov x1, #0x5a5a\n\tmov x2, #0x5a5a\n\tmov x3, #0x5a5a\n\tmov x4, #0x5a5a\n\t"
        "mov x5, #0x5a5a\n\tmov x6, #0x5a5a\n\tmov x7, #0x5a5a\n\tmov x8, #0x5a5a\n\t"
        "mov x9, #0x5a5a\n\tmov x10, #0x5a5a\n\tmov x11, #0x5a5a\n\tmov x12, #0x5a5a\n\t"
        "mov x13, #0x5a5a\n\tmov x14, #0x5a5a\n\tmov x15, #0x5a5a\n\tmov x16, #0x5a5a\n\t"
        "mov x17, #0x5a5a"
        ::: "x1", "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12",
            "x13", "x14", "x15", "x16", "x17");
}

void EXEC_$NOSAVE(void) {}
void EXEC_$NOSAVE_W(int32_t v) { printf("%d\n", (int16_t)v); }
int32_t EXEC_$NOSAVE_ID_L(pas_ptr v) { return (int32_t)rdl(v); }

int16_t EXEC_$COUNTER;

/* tests/exec-a64: arguments past x7, and reals in v registers. */
int32_t EXEC_$NINTH_P(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int32_t g,
                      int32_t h, pas_ptr p)
{
    return a + b + c + d + e + f + g + h == 36 ? (int32_t)rdl(p) : -1;
}
void EXEC_$LOG12(int32_t a, int16_t b, uint8_t c, int32_t d, int16_t e, uint8_t f,
                 int32_t g, int16_t h, uint8_t i, int16_t j, uint8_t k, int32_t l)
{
    printf("%d %d %u %d %d %u %d %d %u %d %u %d\n", a, b, c, d, e, f, g, h, i, j, k, l);
}
double EXEC_$FMIX(double a, float b, int32_t c, double d) { return a * b + c + d; }
double EXEC_$MANY(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int32_t g,
                  int32_t h, double x, float y, double z)
{
    return a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + x * 100 + y * 1000 +
           z * 10000;
}
int32_t EXEC_$NINE(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int32_t g,
                   int32_t h, int32_t i)
{
    return a + b + c + d + e + f + g + h + i * 1000;
}

#ifdef __APPLE__
#define SYM(n) "_" n
#define ADR(r, n) "\tadrp " r ", _" n "@PAGE\n\tadd " r ", " r ", _" n "@PAGEOFF\n"
#else
#define SYM(n) n
#define ADR(r, n) "\tadrp " r ", " n "\n\tadd " r ", " r ", :lo12:" n "\n"
#endif
#define REC "\tmov w0, w0\n\torr x0, x0, #0x100000000\n"
/* A cleanup handler, as pfm_$cleanup's (ref 5.5.6, p. 5-19;
   tests/exec/abnormal_registers.pas): FAULT_$CATCH notes the frame pointer,
   SP and its return address and returns 0; FAULT_$THROW returns 1 from the
   call that filled the record, with every other register and what lies below
   SP written over.  The record holds the number of the note: Pascal's 16
   bytes are too few for three addresses. */
uint64_t dpc_faults[16][3];
uint32_t dpc_nfaults;
__asm__(
    "\t.text\n\t.p2align 2\n"
    "\t.globl " SYM("FAULT_$CATCH") "\n" SYM("FAULT_$CATCH") ":\n"
    ADR("x9", "dpc_nfaults")
    "\tldr w10, [x9]\n\tadd w11, w10, #1\n\tstr w11, [x9]\n"
    "\tand x10, x10, #15\n"
    REC
    "\tstr w10, [x0]\n"
    ADR("x9", "dpc_faults")
    "\tadd x9, x9, x10, lsl #4\n\tadd x9, x9, x10, lsl #3\n"
    "\tmov x11, sp\n\tstp x29, x11, [x9]\n\tstr x30, [x9, #16]\n"
    "\tmov w0, #0\n\tret\n"
    "\t.globl " SYM("FAULT_$THROW") "\n" SYM("FAULT_$THROW") ":\n"
    REC
    "\tldr w10, [x0]\n"
    ADR("x9", "dpc_faults")
    "\tadd x9, x9, x10, lsl #4\n\tadd x9, x9, x10, lsl #3\n"
    "\tldp x29, x11, [x9]\n\tldr x30, [x9, #16]\n\tmov sp, x11\n"
    "\tmov x0, #0xf00d\n\tmovk x0, #0x0bad, lsl #16\n"
    "\tmov x12, #32\n"
    "1:\tstp x0, x0, [x11, #-16]!\n\tsubs x12, x12, #1\n\tb.ne 1b\n"
    "\t.irp r,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,19,20,21,22,23,24,25,26,27,28\n"
    "\tmov x\\r, x0\n\t.endr\n"
    "\tmov w0, #1\n\tret\n");
