/* tools/exectest/a64_stubs.c - the execution tests' stub routines
   (tests/exec/exec.ins.pas) for aarch64 (tools/exectest_a64.py): native C
   under Apple's arm64 calling convention, printing what
   tools/exectest/runner.c prints for the m68k. */

#include <stdint.h>
#include <stdio.h>

/* A Pascal longword or pointer is only word (2-byte) aligned (ref 3.10.5,
   a record's fields): read through these, so that a strictly aligned
   target (aarch64_be-apollo-domainos under the SAU 31 PROM, MMU off;
   tools/exectest_be.py) splits the access.  No change where unaligned
   access is allowed. */
typedef int32_t pas_i32 __attribute__((aligned(2)));
typedef uint32_t pas_u32 __attribute__((aligned(2)));

/* A Pascal pointer in memory: 4 bytes on aarch64_be-apollo-domainos
   (ILP32), where C, compiled LP64 (clang has no ILP32 for it), must hold
   one in a 32-bit integer; 8 bytes on macOS. */
#ifdef __AARCH64EB__
typedef uint32_t pas_ptr __attribute__((aligned(2)));
#else
typedef const void *pas_ptr __attribute__((aligned(2)));
#endif
#define PAS_TO_PTR(p) ((const void *)(uintptr_t)(p))

void dpc_print_bool(unsigned b)
{
    if (b == 0xff) printf("true\n");
    else if (b == 0) printf("false\n");
    else printf("bool?0x%02x\n", b);
}

void EXEC_$LOG_L(const pas_i32 *v) { printf("%d\n", *v); }
void EXEC_$LOG_W(const int16_t *v) { printf("%d\n", *v); }
void EXEC_$LOG_UW(const uint16_t *v) { printf("%u\n", *v); }
void EXEC_$LOG_C(const uint8_t *v) { printf("%u\n", *v); }
void EXEC_$LOG_BOOL(const uint8_t *v) { dpc_print_bool(*v); }
void EXEC_$LOG_X(const pas_u32 *v) { printf("0x%08x\n", *v); }

void EXEC_$LOG_MEM(const uint8_t *v, const uint16_t *n)
{
    printf("mem");
    for (unsigned i = 0; i < *n && i < 256; i++) printf(" %02x", v[i]);
    printf("\n");
}

/* By value: the caller extends a value of less than 32 bits to 32. */
void EXEC_$LOGV_L(int32_t v) { printf("%d\n", v); }
void EXEC_$LOGV_W(int32_t v) { printf("%d\n", (int16_t)v); }
void EXEC_$LOGV_C(int32_t v) { printf("%u\n", v & 0xff); }
void EXEC_$MARK(int32_t v) { printf("mark %d\n", (int16_t)v); }

/* Junk in the bits above a result smaller than 32 bits, as the m68k
   runner leaves it, and in x0 above a 32-bit one, which AAPCS64 leaves
   undefined (declared wider here to put it there). */
int64_t EXEC_$ID_L(const pas_i32 *v) { return (int64_t)(0x5a5a5a5a00000000u | (uint32_t)*v); }
int32_t EXEC_$ID_W(const int16_t *v) { return (int32_t)(0x5a5a0000u | (uint16_t)*v); }
int32_t EXEC_$ID_BOOL(const uint8_t *v) { return (int32_t)(0x5a5a5a00u | *v); }
const void *EXEC_$ID_P(const pas_ptr *v) { return PAS_TO_PTR(*v); }

/* A pointer as the ninth argument, on the stack: C reads all 8 bytes
   (tests/exec-a64/ilp32.pas). */
int32_t EXEC_$NINTH_P(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int32_t g,
                      int32_t h, const pas_i32 *p)
{
    return a + b + c + d + e + f + g + h == 36 ? *p : -1;
}

/* Clobber the scratch registers a call may change (x0-x17). */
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

/* options(nosave) (ref 5.5.8): on aarch64 these are ordinary C
   routines, which preserve x19-x28. */
void EXEC_$NOSAVE(void) {}
void EXEC_$NOSAVE_W(int32_t v) { printf("%d\n", (int16_t)v); }
int32_t EXEC_$NOSAVE_ID_L(const pas_i32 *v) { return *v; }

/* A device register on the m68k (the runner counts reads); a plain
   variable here: tests that rely on the counting are skipped
   (tests/exec/aarch64.txt). */
int16_t EXEC_$COUNTER;

/* Twelve value arguments of mixed sizes, nine past x7 on the stack at
   their natural size and alignment (Apple's arm64 convention;
   tests/exec-a64/stack_args.pas, bead domain-pascal-z796). */
void EXEC_$LOG12(int32_t a, int16_t b, uint8_t c, int32_t d, int16_t e, uint8_t f,
                 int32_t g, int16_t h, uint8_t i, int16_t j, uint8_t k, int32_t l)
{
    printf("%d %d %u %d %d %u %d %d %u %d %u %d\n", a, b, c, d, e, f, g, h, i, j, k, l);
}

/* Reals by value in floating point registers, mixed with an integer, and
   a real result (Apple's arm64 convention; tests/exec-a64/fp_args.pas,
   bead domain-pascal-s6tc). */
double EXEC_$FMIX(double a, float b, int32_t c, double d)
{
    return a * b + c + d;
}

/* Record results under Apple's arm64 convention (tests/exec-a64/
   record_results_c.pas; owner 2026-11-27): 16 bytes or less in x0/x1, a
   homogeneous floating point aggregate in v0-v3, anything larger in
   memory at the address passed in x8.  C returns them to Pascal, and
   calls Pascal functions that return them, through function pointers. */
struct rec6 { int16_t a, b, c; };
struct rec12 { int32_t a, b, c; };
struct rec20 { int32_t a, b, c, d, e; };
struct dpair { double x, y; };
struct ftrip { float a, b, c; };

struct rec6 EXEC_$MK6(int32_t n) { struct rec6 r = { (int16_t)n, (int16_t)(n + 1), (int16_t)(n + 2) }; return r; }
struct rec12 EXEC_$MK12(int32_t n) { struct rec12 r = { n, n * 2, n * 3 }; return r; }
struct rec20 EXEC_$MK20(int32_t n) { struct rec20 r = { n, n + 10, n + 20, n + 30, n + 40 }; return r; }
struct dpair EXEC_$MKPAIR(double x) { struct dpair r = { x, x * 2 }; return r; }
struct ftrip EXEC_$MKTRIP(float x) { struct ftrip r = { x, x + 1, x + 2 }; return r; }

typedef struct rec6 (*mk6_t)(int32_t);
typedef struct rec12 (*mk12_t)(int32_t);
typedef struct rec20 (*mk20_t)(int32_t);
typedef struct dpair (*mkpair_t)(double);
typedef struct ftrip (*mktrip_t)(float);
typedef struct rec20 (*sum9_t)(int32_t, int32_t, int32_t, int32_t, int32_t, int32_t, int32_t,
                               int32_t, int32_t);

/* C calls Pascal functions returning records through pointers. */
void EXEC_$CALL_MKS(mk6_t f6, mk12_t f12, mk20_t f20, mkpair_t fp, mktrip_t ft, sum9_t s9)
{
    struct rec6 a = f6(7);
    struct rec12 b = f12(5);
    struct rec20 c = f20(3);
    struct dpair d = fp(1.25);
    struct ftrip e = ft(0.5f);
    struct rec20 g = s9(1, 2, 3, 4, 5, 6, 7, 8, 9);
    printf("c: %d %d %d\n", a.a, a.b, a.c);
    printf("c: %d %d %d\n", b.a, b.b, b.c);
    printf("c: %d %d %d %d %d\n", c.a, c.b, c.c, c.d, c.e);
    printf("c: %.3f %.3f\n", d.x, d.y);
    printf("c: %.2f %.2f %.2f\n", e.a, e.b, e.c);
    printf("c: %d %d %d %d %d\n", g.a, g.b, g.c, g.d, g.e);
}

/* Pascal calls C functions returning records through pointers. */
mk12_t EXEC_$PTR_MK12(void) { return EXEC_$MK12; }
mk20_t EXEC_$PTR_MK20(void) { return EXEC_$MK20; }
mkpair_t EXEC_$PTR_MKPAIR(void) { return EXEC_$MKPAIR; }

/* Reals through routine pointers (tests/exec-a64/fp_pointers.pas): C
   functions Pascal calls through pointers, and Pascal functions C calls
   through pointers, single and double precision in v registers. */
double EXEC_$DMIX(double a, int32_t n, float b) { return a * n + b; }
float EXEC_$SHALF(float x) { return x / 2; }
typedef double (*dmix_t)(double, int32_t, float);
typedef float (*shalf_t)(float);
dmix_t EXEC_$PTR_DMIX(void) { return EXEC_$DMIX; }
shalf_t EXEC_$PTR_SHALF(void) { return EXEC_$SHALF; }

void EXEC_$CALL_FPS(dmix_t d, shalf_t s)
{
    printf("c: %.3f\n", d(2.5, 3, 0.25f));
    printf("c: %.3f\n", s(5.0f));
}

/* Eight integers and three reals, all in registers (x0-x7, v0-v2), and
   nine integers, the ninth on the stack (tests/exec-a64/many_args.pas). */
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

/* Records by value under c_param (ref 5.5.12; tests/exec-a64/
   record_args_c.pas): AAPCS64's composites, 16 bytes or less in x
   registers, an HFA in v registers, a larger one by reference to the
   caller's copy (which the callee may change); on the stack when the
   registers run out, after which no later argument of the class takes a
   register. */
int32_t EXEC_$TAKE_RECS(struct rec6 a, struct rec12 b, struct rec20 c, struct dpair d,
                        struct ftrip e, int32_t tail)
{
    printf("c: %d %d %d | %d %d %d | %d %d %d %d %d | %.3f %.3f | %.2f %.2f %.2f | %d\n", a.a,
           a.b, a.c, b.a, b.b, b.c, c.a, c.b, c.c, c.d, c.e, d.x, d.y, e.a, e.b, e.c, tail);
    c.a = 999; /* the caller's copy, not its variable */
    return a.a + b.a + c.b + tail;
}

typedef int32_t (*take_recs_t)(struct rec6, struct rec12, struct rec20, struct dpair, struct ftrip,
                               int32_t);

void EXEC_$CALL_TAKE(take_recs_t f)
{
    struct rec6 a = { 1, 2, 3 };
    struct rec12 b = { 4, 5, 6 };
    struct rec20 c = { 7, 8, 9, 10, 11 };
    struct dpair d = { 0.5, 1.5 };
    struct ftrip e = { 2.25f, 3.25f, 4.25f };
    int32_t r = f(a, b, c, d, e, 12);
    printf("c: => %d, c.a %d\n", r, c.a);
}

double EXEC_$SPILL_RECS(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f,
                        int32_t g, struct rec12 r, int32_t h, double x1, double x2, double x3,
                        double x4, double x5, double x6, double x7, struct dpair p, double y)
{
    printf("c: %d %d %d %d %d %d %d | %d %d %d | %d\n", a, b, c, d, e, f, g, r.a, r.b, r.c, h);
    printf("c: %.1f %.1f %.1f %.1f %.1f %.1f %.1f | %.2f %.2f | %.3f\n", x1, x2, x3, x4, x5, x6,
           x7, p.x, p.y, y);
    return r.c + h + p.y + y;
}

typedef double (*spill_recs_t)(int32_t, int32_t, int32_t, int32_t, int32_t, int32_t, int32_t,
                               struct rec12, int32_t, double, double, double, double, double,
                               double, double, struct dpair, double);

void EXEC_$CALL_SPILL(spill_recs_t f)
{
    struct rec12 r = { 31, 32, 33 };
    struct dpair p = { 0.25, 0.75 };
    printf("c: => %.3f\n", f(1, 2, 3, 4, 5, 6, 7, r, 8, 1, 2, 3, 4, 5, 6, 7, p, 0.125));
}

#ifdef __APPLE__
#define SYM(n) "_" n
#define ADR(r, n) "\tadrp " r ", _" n "@PAGE\n\tadd " r ", " r ", _" n "@PAGEOFF\n"
#else
#define SYM(n) n
#define ADR(r, n) "\tadrp " r ", " n "\n\tadd " r ", " r ", :lo12:" n "\n"
#endif
#define REC ""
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
