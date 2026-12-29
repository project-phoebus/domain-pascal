/*
 * tools/exectest/runner.c - run dpc output on the Musashi 68010 emulator.
 *
 * The execution-test harness (tests/exec/README.md, CLAUDE.md section 6.5
 * done on m68k; bead domain-pascal-f03).  tools/exectest.py links a test
 * module with tools/exectest/stubs.s and M$ARITH (../source's arith.s),
 * converts it to a flat binary and runs this program on it:
 *
 *   runner [--trace] [--mathchip] [--max-steps N] --bin FILE --base ADDR [--end ADDR]
 *          [--text-end ADDR] [--stub NAME=ADDR]... --call 'ADDR [ARG]... [-> KIND]'...
 *
 * --mathchip: an MC68020 with the MC68881 instructions of fpu881.h.
 *
 * Memory is a flat 16 MB (the 68010's 24-bit bus).  The binary is loaded
 * at ADDR (--end: the end of its bss, past the flat file); the rest is zero except the stack region, which is filled with
 * a 0xA5 pattern so that a read of an uninitialised frame slot shows up.
 *
 *   0x000000..0x0003FF  exception vectors; vector n points to
 *                       VEC_HANDLERS + 2n, so landing there identifies n.
 *   0x000E00            RET_SENTINEL: the return address of every --call.
 *   0x000F00..          VEC_HANDLERS.
 *   0x060000..0x06FFFF  argument cells for by-address --call arguments.
 *   0x070000..0x07FFFF  the stack; SP starts at STACK_TOP.
 *   ADDR..              the test binary (tools/exectest.py links at 0x10000).
 *
 * The CPU is single-stepped.  Before each instruction the PC is checked:
 *
 *   - at a stub (a symbol of stubs.s, named by --stub), the stub is run in
 *     C: it logs its argument and returns as a Pascal-called routine
 *     would, clobbering D0/D1/A0/A1 (except its result) and the CCR
 *     (an EXEC_$NOSAVE* stub also D2-D7/A2-A4, as an options(nosave)
 *     routine may);
 *   - at RET_SENTINEL the call is complete: D2-D7/A2-A6 must hold the
 *     canaries loaded before the call, SP must be just above the return
 *     address (the caller pops the arguments), and a guard area above
 *     the arguments must be intact;
 *   - in VEC_HANDLERS an exception was taken: address error (a word or
 *     longword access at an odd address), illegal instruction (including
 *     68020-only encodings, which Musashi refuses in 68010 mode), zero
 *     divide, ...: the run fails.
 *
 * EXEC_$COUNTER (stubs.s) is a word in the data that behaves like a device
 * register: each word read by the program returns the next value.
 *
 * Accesses outside the binary, the stack and the argument cells are
 * reported as wild and fail the run; so are writes below --text-end (the
 * code and its constants), any access to low memory (a nil pointer), and
 * a stub argument that points outside them.
 *
 * Arguments of --call, pushed right to left after a pad when their slots
 * do not total a multiple of 4 (codegen-patterns 1.3, word slots):
 *
 *   l:N  w:N  b:N        a value in a 4-, 2- or 2-byte slot (a byte in the
 *                        high half of its word slot)
 *   @l:N @w:N @b:N       by address: N in a fresh argument cell, its
 *                        address pushed
 *   suffix !             after the call, print `out N' with the cell's value
 *
 *   -> l | w | uw | b | c | a0   print the result `=> V': D0 (signed long,
 *                        signed word, unsigned word, boolean byte,
 *                        unsigned byte) or A0 (hex).
 *
 * Output: one line per logged value and result.  Errors go to stdout too
 * (prefixed `!! ') so that they appear in the compared output, and the
 * exit status is 1.
 *
 * Musashi (Copyright 1998-2001 Karl Stenerud, free for non-commercial use)
 * is not part of this repository; the Makefile builds it from MUSASHI_DIR.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdint.h>
#include <stdarg.h>
#include "m68k.h"

/* The checks below rely on these Musashi build options (m68kconf.h in
   MUSASHI_DIR): without them an odd-address access would pass silently. */
#if !M68K_EMULATE_ADDRESS_ERROR
#error "exectest needs M68K_EMULATE_ADDRESS_ERROR = OPT_ON in Musashi's m68kconf.h"
#endif
#if !M68K_EMULATE_010
#error "exectest needs M68K_EMULATE_010 = OPT_ON in Musashi's m68kconf.h"
#endif

#define MEM_SIZE     0x1000000u
#define RET_SENTINEL 0x000E00u
#define VEC_HANDLERS 0x000F00u
#define ARG_BASE     0x060000u
#define ARG_TOP      0x070000u
#define STACK_BASE   0x070000u
#define STACK_TOP    0x07F000u   /* above it: the caller's guard area */
#define GUARD_TOP    0x080000u

static uint8_t *mem;
static uint32_t bin_base, bin_end;
static int trace;
static int failed;
static int in_setup = 1;          /* host writes: no wild-access checks */
static uint32_t wild_addr = 0xffffffffu;
static const char *wild_kind;

static void fail(const char *fmt, ...)
{
    va_list ap;
    printf("!! ");
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
    failed = 1;
}

/* ------------------------------------------------------------------ */
/* Memory                                                               */
/* ------------------------------------------------------------------ */

/* Low memory (the vectors and their handlers) is not valid: a nil or
   small-integer pointer must not read the vector table unnoticed.  The
   CPU's own vector fetch on an exception is flagged too, but do_call
   reports the exception (the PC in VEC_HANDLERS) ahead of it. */
static int valid(uint32_t a)
{
    if (a >= bin_base && a < bin_end) return 1;
    if (a >= ARG_BASE && a < GUARD_TOP) return 1;
    return 0;
}

static uint32_t text_end;         /* --text-end: code is not written */

static void check(uint32_t a, unsigned n, const char *kind)
{
    a &= 0xffffff;
    if (in_setup) return;
    if (!valid(a) || !valid(a + n - 1) ||
        (kind[0] == 'w' && a < text_end && a + n > bin_base)) {
        if (wild_addr == 0xffffffffu) {
            wild_addr = a;
            wild_kind = kind;
        }
    }
}

static uint32_t rd8(uint32_t a)  { return mem[a & 0xffffff]; }
static uint32_t rd16(uint32_t a) { return (rd8(a) << 8) | rd8(a + 1); }
static uint32_t rd32(uint32_t a) { return (rd16(a) << 16) | rd16(a + 2); }
static void wr8(uint32_t a, uint32_t v)  { mem[a & 0xffffff] = (uint8_t)v; }
static void wr16(uint32_t a, uint32_t v) { wr8(a, v >> 8); wr8(a + 1, v); }
static void wr32(uint32_t a, uint32_t v) { wr16(a, v >> 16); wr16(a + 2, v); }

unsigned int m68k_read_memory_8(unsigned int a)  { check(a, 1, "read.b");  return rd8(a); }
static uint32_t counter_addr = 0xffffffffu;   /* EXEC_$COUNTER */
static uint32_t output_addr = 0xffffffffu;    /* PAS_$OUTPUT */
static uint32_t counter;
unsigned int m68k_read_memory_16(unsigned int a)
{
    check(a, 2, "read.w");
    /* a device register: each word read returns the next value */
    if (!in_setup && (a & 0xffffff) == counter_addr) return counter++ & 0xffff;
    return rd16(a);
}
unsigned int m68k_read_memory_32(unsigned int a) { check(a, 4, "read.l");  return rd32(a); }
void m68k_write_memory_8(unsigned int a, unsigned int v)  { check(a, 1, "write.b"); wr8(a, v); }
void m68k_write_memory_16(unsigned int a, unsigned int v)
{
    check(a, 2, "write.w");
    if (!in_setup && (a & 0xffffff) == counter_addr) counter = v & 0xffff;
    wr16(a, v);
}
void m68k_write_memory_32(unsigned int a, unsigned int v) { check(a, 4, "write.l"); wr32(a, v); }
unsigned int m68k_read_disassembler_8(unsigned int a)  { return rd8(a); }
unsigned int m68k_read_disassembler_16(unsigned int a) { return rd16(a); }
unsigned int m68k_read_disassembler_32(unsigned int a) { return rd32(a); }

/* ------------------------------------------------------------------ */
/* Registers                                                            */
/* ------------------------------------------------------------------ */

static uint32_t reg(m68k_register_t r) { return m68k_get_reg(NULL, r); }
static void setreg(m68k_register_t r, uint32_t v) { m68k_set_reg(r, v); }

static uint32_t clobber_seed = 0x5a5a1234u;
static uint32_t garbage(void)
{
    /* xorshift: varied junk so that a value assumed to survive a call is
       caught whatever it is compared with */
    clobber_seed ^= clobber_seed << 13;
    clobber_seed ^= clobber_seed >> 17;
    clobber_seed ^= clobber_seed << 5;
    return clobber_seed | 0x00010001u;   /* never zero in either half */
}

/* ------------------------------------------------------------------ */
/* Stubs                                                                */
/* ------------------------------------------------------------------ */

enum res { R_NONE, R_D0L, R_D0W, R_D0B, R_A0 };

struct stub {
    const char *name;
    uint32_t addr;
    int defined;
};

/* The stub routines tests/exec/exec.ins.pas declares.  Arguments are
   read at 4(SP) (the first argument; pushed last). */
static struct stub stubs[] = {
    { "EXEC_$LOG_L" },    /* (in v: integer32)            by address */
    { "EXEC_$LOG_W" },    /* (in v: integer)              by address */
    { "EXEC_$LOG_UW" },   /* (in v: 0..65535)             by address */
    { "EXEC_$LOG_C" },    /* (in v: 0..255 / char)        by address */
    { "EXEC_$LOG_BOOL" }, /* (in v: boolean)              by address */
    { "EXEC_$LOG_X" },    /* (in v: integer32)            by address, hex */
    { "EXEC_$LOG_MEM" },  /* (in v: univ ...; in n: integer) hex bytes */
    { "EXEC_$LOGV_L" },   /* (v: integer32); val_param */
    { "EXEC_$LOGV_W" },   /* (v: integer); val_param */
    { "EXEC_$LOGV_C" },   /* (v: 0..255); val_param: high byte of slot */
    { "EXEC_$ID_L" },     /* (in v: integer32): integer32 */
    { "EXEC_$ID_W" },     /* (in v: integer): integer, junk in D0's high half */
    { "EXEC_$ID_BOOL" },  /* (in v: boolean): boolean, junk in D0 bits 8-31 */
    { "EXEC_$ID_P" },     /* (in v: univ_ptr): univ_ptr, in A0 */
    { "EXEC_$CLOBBER" },  /* no arguments */
    { "EXEC_$MARK" },     /* (v: integer); val_param: prints `mark N' */
    /* options(nosave) (ref 5.5.8, p. 5-19): these also clobber D2-D7 and
       A2-A4, which such a routine does not preserve (A5 and A6 kept) */
    { "EXEC_$NOSAVE" },   /* no arguments */
    { "EXEC_$NOSAVE_W" }, /* (v: integer); val_param: prints the value */
    { "EXEC_$NOSAVE_ID_L" }, /* (in v: integer32): integer32 */
    { "FPP_$" },          /* the floating point interpreter (below) */
    { "FPP_$ESLA" },      /* its entries that first load SA from an address, */
    { "FPP_$ESLV" },      /* a value on the stack */
    { "FPP_$ESLC" },      /* or the longword after the jsr */
    { "PAS_$WRITE" },     /* the Pascal run time's WRITE (below) */
    { "PAS_$WRITELN" },   /* its WRITELN */
    { "PAS_$READ" },      /* its READ (below) */
    { "PAS_$READLN" },    /* its READLN */
    { "PAS_$OPEN" },      /* its OPEN, REWRITE and CLOSE of a text file */
    { "PAS_$REWRITE" },   /* (below) */
    { "PAS_$CLOSE" },
    { "PAS_$RESET" },     /* the rest of a file of records (below) */
    { "PAS_$PUT" },
    { "PAS_$GET" },
    { "PAS_$EOF" },
    { "PAS_$EOLN" },
    { "PAS_$CTOV" },      /* its varying strings: pas_$ctov, pas_$substr, */
    { "PAS_$SUBSTR" },    /* pas_$append (below) */
    { "PAS_$APPEND" },
    { "PAS_$STR_COMPARE" }, /* its comparison of them (below) */
    { "PAS_$PTOC" },      /* `ptoc' and `ctop' (below) */
    { "PAS_$CTOP" },
    { "PAS_$OUTPUT" },    /* data, not a routine: the standard output's
                             file variable, whose address WRITE gets */
    { "EXEC_$COUNTER" },  /* data, not a routine: a word "device register";
                             each read.w returns the next value, a write.w
                             sets it */
    { NULL }
};

static void print_bool(uint32_t b)
{
    if (b == 0xff) printf("true\n");
    else if (b == 0) printf("false\n");
    else printf("bool?0x%02x\n", b);
}

/* FPP_$: the Pascal run time's software floating point interpreter
   (syslib's fpp.asm, SR10.2), as far as dpc's real arithmetic uses it
   (bead domain-pascal-338r): the operation words after the call (from
   ../source evidence/lib/syslib/fpp_ops.tsv), the operands popped from the
   stack in use order, SA a single and DA a double, done in the host's
   IEEE arithmetic.  A `ret' word ends the sequence; the call returns past
   the words with the operands popped. */
static float bits_f(uint32_t b) { float f; memcpy(&f, &b, 4); return f; }
static uint32_t f_bits(float f) { uint32_t b; memcpy(&b, &f, 4); return b; }
static double bits_d(uint64_t b) { double d; memcpy(&d, &b, 8); return d; }
static uint64_t d_bits(double d) { uint64_t b; memcpy(&b, &d, 8); return b; }
static double rd_d(uint32_t a) { return bits_d(((uint64_t)rd32(a) << 32) | rd32(a + 4)); }
static void wr_d(uint32_t a, double d) { uint64_t b = d_bits(d); wr32(a, b >> 32); wr32(a + 4, (uint32_t)b); }
static int32_t fix32(double v)
{
    double t = trunc(v);
    return (t >= 2147483648.0 || t < -2147483648.0) ? 0 : (int32_t)t;
}
static int32_t sign_of(double a, double b) { return a < b ? -1 : a > b ? 1 : 0; }

#include "fpu881.h"

static int cpu_type = M68K_CPU_TYPE_68010;

/* Whether the word leaves a double in the accumulator.  The interpreter
   keeps SA and DA in the same registers (D3-D5), so stest and sabs work on
   the one computed last (/lib/gprlib circle 0x5405A `dload_a; stest',
   0x541FE `dload_a; sabs; dcmp_i'; bead domain-pascal-uz5e). */
static int leaves_double(uint32_t w)
{
    return w == 0x0074 || w == 0x0078 || (w >= 0x0084 && w <= 0x00C4)
        || w == 0x00D8 || w == 0x00E0 || w == 0x00E8 || w == 0x00F0
        || w == 0x00F8 || w == 0x0100 || w == 0x0110 || w == 0x0148
        || w == 0x014C || w == 0x015C || w == 0x0180 || w == 0x01D8;
}

static void run_fpp(const char *entry)
{
    uint32_t sp = reg(M68K_REG_A7);
    uint32_t pc = rd32(sp), osp = sp + 4;
    float sa = 0;
    double da = 0;
    uint32_t d0 = garbage();
    int cc = 0;     /* a compare or test: the condition codes from D0 */
    int dbl = 0, was = 0;   /* a double in the accumulator */
#define POP() (osp += 4, rd32(osp - 4))
#define POPW() (osp += 2, (int16_t)(rd32(osp - 2) >> 16))
#define INL4() (pc += 4, rd32(pc - 4))
#define INL8() (pc += 8, rd_d(pc - 8))
    /* fpp_$esla, fpp_$eslv, fpp_$eslc: sload_a, sload_v, sload_i first */
    if (!strcmp(entry, "FPP_$ESLA")) sa = bits_f(rd32(POP()));
    else if (!strcmp(entry, "FPP_$ESLV")) sa = bits_f(POP());
    else if (!strcmp(entry, "FPP_$ESLC")) sa = bits_f(INL4());
    for (;;) {
        uint32_t w = rd16(pc);
        pc += 2;
        was = dbl;
        if (w != 0xFFD0 && w != 0x0070 && w != 0x006C)
            dbl = leaves_double(w);
        switch (w) {
        case 0xFF8A: sa = bits_f(rd32(POP())); continue;           /* sload_a */
        case 0xFFAA: sa = bits_f(INL4()); continue;                /* sload_i */
        case 0xFF34: {                                             /* stest */
            double x = was ? da : sa;
            d0 = x < 0 ? 0xFFFF0000u : x > 0 ? 1 : 0; cc = 1; break;
        }
        case 0x01D4: sa = (float)POP(); continue;                  /* sfltu32_v */
        case 0x0000: sa = sa + bits_f(POP()); continue;            /* sadd_v */
        case 0x000C: sa = sa - bits_f(POP()); continue;            /* ssub_v */
        case 0x0018: sa = bits_f(POP()) - sa; continue;            /* srsub_v */
        case 0x001C: sa = bits_f(rd32(POP())) - sa; continue;      /* srsub_a */
        case 0x0020: sa = bits_f(INL4()) - sa; continue;           /* srsub_i */
        case 0x0024: sa = sa * bits_f(POP()); continue;            /* smul_v */
        case 0x0030: sa = sa / bits_f(POP()); continue;            /* sdiv_v */
        case 0x003C: sa = bits_f(POP()) / sa; continue;            /* srdiv_v */
        case 0x0040: sa = bits_f(rd32(POP())) / sa; continue;      /* srdiv_a */
        case 0x0044: sa = bits_f(INL4()) / sa; continue;           /* srdiv_i */
        case 0x0048: d0 = (uint32_t)sign_of(sa, bits_f(POP())); cc = 1; break; /* scmp_v */
        case 0x0130: sa = powf(sa, bits_f(POP())); continue;       /* spow_v */
        case 0xFF6A: sa = bits_f(POP()); continue;                 /* sload_v */
        case 0xFFD0: wr32(POP(), f_bits(sa)); continue;            /* sstore_a */
        case 0xFF3E: wr32(POP(), f_bits(sa)); break;               /* sstore_a_ret */
        case 0x005C: sa = (float)(int32_t)POP(); continue;         /* sflt32_v */
        case 0x0068: d0 = (uint32_t)fix32(sa); break;              /* sfix32 */
        case 0x006C: if (was) da = da == 0 ? 0 : -da; else sa = sa == 0 ? 0 : -sa; continue; /* sneg */
        case 0x0070: if (was) da = fabs(da); else sa = fabsf(sa); continue; /* sabs */
        case 0x0154: sa = roundf(sa); continue;                    /* sanint */
        case 0x0004: sa = sa + bits_f(rd32(POP())); continue;      /* sadd_a */
        case 0x0008: sa = sa + bits_f(INL4()); continue;           /* sadd_i */
        case 0x0010: sa = sa - bits_f(rd32(POP())); continue;      /* ssub_a */
        case 0x0014: sa = sa - bits_f(INL4()); continue;           /* ssub_i */
        case 0x0028: sa = sa * bits_f(rd32(POP())); continue;      /* smul_a */
        case 0x002C: sa = sa * bits_f(INL4()); continue;           /* smul_i */
        case 0x0034: sa = sa / bits_f(rd32(POP())); continue;      /* sdiv_a */
        case 0x0038: sa = sa / bits_f(INL4()); continue;           /* sdiv_i */
        case 0x004C: d0 = (uint32_t)sign_of(sa, bits_f(rd32(POP()))); cc = 1; break; /* scmp_a */
        case 0x0050: d0 = (uint32_t)sign_of(sa, bits_f(INL4())); cc = 1; break;      /* scmp_i */
        case 0x0074: da = rd_d(POP()); continue;                   /* dload_a */
        case 0x0078: da = INL8(); continue;                        /* dload_i */
        case 0x007C: wr_d(POP(), da); continue;                    /* dstore_a */
        case 0x0080: wr_d(POP(), da); break;                       /* dstore_a_ret */
        case 0x0084: da = da + rd_d(POP()); continue;              /* dadd_a */
        case 0x0088: da = da + INL8(); continue;                   /* dadd_i */
        case 0x008C: da = da - rd_d(POP()); continue;              /* dsub_a */
        case 0x0090: da = da - INL8(); continue;                   /* dsub_i */
        case 0x0098: da = INL8() - da; continue;                   /* drsub_i */
        case 0x009C: da = da * rd_d(POP()); continue;              /* dmul_a */
        case 0x00A0: da = da * INL8(); continue;                   /* dmul_i */
        case 0x00A4: da = da / rd_d(POP()); continue;              /* ddiv_a */
        case 0x00A8: da = da / INL8(); continue;                   /* ddiv_i */
        case 0x00B4: d0 = (uint32_t)sign_of(da, rd_d(POP())); cc = 1; break; /* dcmp_a */
        case 0x00B8: d0 = (uint32_t)sign_of(da, INL8()); cc = 1; break;      /* dcmp_i */
        case 0x00C4: da = (double)(int32_t)POP(); continue;        /* dflt32_v */
        case 0x01D8: da = (double)POP(); continue;                 /* dfltu32_v */
        case 0x00BC: da = (double)POPW(); continue;                /* dflt16_v */
        case 0x0054: sa = (float)POPW(); continue;                 /* sflt16_v */
        case 0x0094: da = rd_d(POP()) - da; continue;              /* drsub_a */
        case 0x00AC: da = rd_d(POP()) / da; continue;              /* drdiv_a */
        case 0x00D0: d0 = (uint32_t)fix32(da); break;              /* dfix32 */
        case 0x00D4: sa = (float)da; continue;                     /* dtos */
        case 0x00D8: da = (double)sa; continue;                    /* stod */
        case 0x015C: da = round(da); continue;                     /* danint */
        case 0x0180: { double x = rd_d(POP()); da = da > x ? da : x; continue; } /* dmax_a */
        case 0x012C: sa = powf(sa, bits_f(rd32(POP()))); continue; /* spow_a */
        case 0x0134: sa = powf(sa, bits_f(INL4())); continue;      /* spow_i */
        case 0x0148: da = pow(da, rd_d(POP())); continue;          /* dpow_a */
        case 0x014C: da = pow(da, INL8()); continue;               /* dpow_i */
        case 0x00DC: sa = sqrtf(sa); continue;                     /* ssqrt */
        case 0x00E0: da = sqrt(da); continue;                      /* dsqrt */
        case 0x00E4: sa = expf(sa); continue;                      /* sexp */
        case 0x00E8: da = exp(da); continue;                       /* dexp */
        case 0x00EC: sa = logf(sa); continue;                      /* slog */
        case 0x00F0: da = log(da); continue;                       /* dlog */
        case 0x00F4: sa = sinf(sa); continue;                      /* ssin */
        case 0x00F8: da = sin(da); continue;                       /* dsin */
        case 0x00FC: sa = cosf(sa); continue;                      /* scos */
        case 0x0100: da = cos(da); continue;                       /* dcos */
        case 0x010C: sa = atanf(sa); continue;                     /* satan */
        case 0x0110: da = atan(da); continue;                      /* datan */
        default: fail("FPP_$: unknown operation word 0x%04x at 0x%06x", w, pc - 2);
        }
        break;
    }
#undef POP
#undef INL4
#undef INL8
    /* What the interpreter writes: D0-D5, A0, A1 (D6, D7 and A2 only for
       complex operands, which dpc does not use). */
    static const m68k_register_t junk[] = {
        M68K_REG_D1, M68K_REG_D2, M68K_REG_D3, M68K_REG_D4, M68K_REG_D5,
        M68K_REG_A0, M68K_REG_A1,
    };
    for (unsigned i = 0; i < sizeof junk / sizeof junk[0]; i++)
        setreg(junk[i], garbage());
    setreg(M68K_REG_D0, d0);
    /* A compare or test sets the condition codes as D0 (N, Z; V and C
       clear), which the caller branches on without a `tst' (/com/lst
       0x92D2); otherwise they are garbage. */
    if (cc)
        setreg(M68K_REG_SR, (reg(M68K_REG_SR) & 0xff00u) | (garbage() & 0x10)
               | ((int32_t)d0 < 0 ? 8 : 0) | (d0 == 0 ? 4 : 0));
    else
        setreg(M68K_REG_SR, (reg(M68K_REG_SR) & 0xff00u) | (garbage() & 0x1f));
    setreg(M68K_REG_PC, pc);
    setreg(M68K_REG_A7, osp);
}

/* PAS_$WRITE and PAS_$WRITELN: the Pascal run time's text output to the
   standard output, as far as dpc's write and writeln use it (bead
   domain-pascal-338r; the headings and the format word from ../source
   lib/ftnlib/pasio.pas and evidence/lib/ftnlib/pasio.codegen.md):
   pas_$write(fmt: word; var f; in v; width, digits: word; in names),
   val_param.  Printed to stdout; WRITELN ends the line.  Reals only with
   digits (form 2). */
static void pad_out(int n) { while (n-- > 0) putchar(' '); }

/* Text files other than the standard output (owner 2026-12-11,
   bead domain-pascal-6t2v; headings from ../source lib/ftnlib/pasio.pas):
   pas_$open(nargs: word; var f; size: long; in name; namelen: word; in
   history; histlen: word; out st; bufsize: word), pas_$rewrite(var f;
   size: long), both val_param, and pas_$close(var f).  The model checks
   the arguments dpc passes (nargs 7, size -1 for a text file) and keeps
   each open file by its variable's address; WRITE and WRITELN to one
   that was not opened and rewritten fail.  Its lines go to stdout, each
   begun with `[name] ', so a test sees which file a write reached.

   A file of T (bead domain-pascal-ra1ie; SR10.2 /etc/audit/audit_daemon
   0x8BFA..0x8C54, 0x962C..0x96C8): the size is T's, the variable the
   buffer.  PUT appends the buffer to the file's contents, RESET fills it
   with the first component and GET with the next, EOF tells whether there
   was none.  One such file's contents are kept after CLOSE, by its name. */
static struct tfile { uint32_t f, size; int rewritten, reading, eof, pos, bol; char name[32]; }
    tfiles[8];
static struct { char name[32]; unsigned char b[1024]; int n; } rfile;

static void rfile_fill(struct tfile *t)
{
    t->eof = t->pos + (int)t->size > rfile.n;
    if (t->eof) return;
    for (uint32_t i = 0; i < t->size; i++) wr8(t->f + i, rfile.b[t->pos + i]);
    t->pos += (int)t->size;
}

static struct tfile *tfile_of(uint32_t f)
{
    for (int i = 0; i < 8; i++)
        if (tfiles[i].f == f && f) return &tfiles[i];
    return NULL;
}

static void run_pas_file(const char *name)
{
    uint32_t sp = reg(M68K_REG_A7);
    if (!strcmp(name, "PAS_$OPEN")) {
        uint32_t nargs = rd16(sp + 4), f = rd32(sp + 6), size = rd32(sp + 10);
        uint32_t nm = rd32(sp + 14), nlen = rd16(sp + 18), st = rd32(sp + 26);
        if (nargs != 7 && nargs != 6) fail("PAS_$OPEN: nargs %u, not 6 or 7", nargs);
        if (tfile_of(f)) fail("PAS_$OPEN: 0x%06x is open already", f);
        struct tfile *t = NULL;
        for (int i = 0; i < 8 && !t; i++) if (!tfiles[i].f) t = &tfiles[i];
        if (!t) fail("PAS_$OPEN: too many files");
        t->f = f; t->size = size; t->rewritten = t->reading = 0; t->bol = 1;
        if (nlen >= sizeof t->name) nlen = sizeof t->name - 1;
        for (uint32_t i = 0; i < nlen; i++) t->name[i] = (char)rd8(nm + i);
        t->name[nlen] = 0;
        if (nargs == 7) wr32(st, 0);
        if (size != 0xffffffffu && strcmp(rfile.name, t->name)) {
            strcpy(rfile.name, t->name);
            rfile.n = 0;
        }
    } else if (!strcmp(name, "PAS_$REWRITE")) {
        uint32_t f = rd32(sp + 4), size = rd32(sp + 8);
        struct tfile *t = tfile_of(f);
        if (!t) fail("PAS_$REWRITE: 0x%06x is not open", f);
        if (size != t->size) fail("PAS_$REWRITE: size 0x%x, not OPEN's 0x%x", size, t->size);
        t->rewritten = 1; t->reading = 0;
        if (size != 0xffffffffu) rfile.n = 0;
    } else if (!strcmp(name, "PAS_$RESET")) {
        uint32_t f = rd32(sp + 4), size = rd32(sp + 8);
        struct tfile *t = tfile_of(f);
        if (!t || size != t->size) fail("PAS_$RESET: 0x%06x, size 0x%x: not open so", f, size);
        t->rewritten = 0; t->reading = 1; t->pos = 0;
        if (size != 0xffffffffu) rfile_fill(t);
    } else if (!strcmp(name, "PAS_$PUT")) {
        struct tfile *t = tfile_of(rd32(sp + 4));
        if (!t || !t->rewritten || rfile.n + t->size > sizeof rfile.b) fail("PAS_$PUT: not writing");
        for (uint32_t i = 0; i < t->size; i++) rfile.b[rfile.n++] = (unsigned char)rd8(t->f + i);
    } else if (!strcmp(name, "PAS_$GET")) {
        struct tfile *t = tfile_of(rd32(sp + 4));
        if (!t || !t->reading || t->eof) fail("PAS_$GET: not reading, or at the end");
        rfile_fill(t);
    } else {
        struct tfile *t = tfile_of(rd32(sp + 4));
        if (!t) fail("PAS_$CLOSE: 0x%06x is not open", rd32(sp + 4));
        printf("[%s] closed\n", t->name);
        memset(t, 0, sizeof *t);
    }
}

/* The file argument `f' of WRITE or WRITELN: the standard output, or an
   open file whose line prefix is printed at a line's start. */
static void pas_file_out(uint32_t f, const char *who)
{
    if (f == output_addr) return;
    struct tfile *t = tfile_of(f);
    if (!t || !t->rewritten) fail("%s: file 0x%06x is not open for writing", who, f);
    if (t->bol) printf("[%s] ", t->name);
    t->bol = 0;
}

static void run_pas_write(void)
{
    uint32_t sp = reg(M68K_REG_A7);
    uint32_t fmt = rd16(sp + 4), v = rd32(sp + 10);
    pas_file_out(rd32(sp + 6), "PAS_$WRITE");
    int width = (int16_t)rd16(sp + 14), digits = (int16_t)rd16(sp + 16);
    uint32_t names = rd32(sp + 18);
    int form = (fmt >> 6) & 3, size = (fmt >> 4) & 3, kind = fmt & 15;
    int w = form > 0 ? width : (int)(fmt >> 8);
    char buf[128];
    switch (kind) {
    case 0: case 1: case 8: case 9: {
        long x;
        if (kind == 1 || kind == 9) x = kind == 1 ? (long)(int32_t)rd32(v) : (long)rd32(v);
        else if (size == 1) x = kind == 0 ? (long)(int8_t)rd8(v) : (long)rd8(v);
        else x = kind == 0 ? (long)(int16_t)rd16(v) : (long)rd16(v);
        int n = snprintf(buf, sizeof buf, "%ld", x);
        pad_out(w - n);
        fputs(buf, stdout);
        break;
    }
    case 2: pad_out(w - 1); putchar(rd8(v)); break;
    case 3: case 10: {
        int n = kind == 3 ? width : (int)rd16(v);
        uint32_t c = kind == 3 ? v : v + 2;
        int field = kind == 3 ? digits : width;
        if (form > 0) {
            if (field < 0) { while (n > 0 && rd8(c + n - 1) == ' ') n--; }
            else if (field > n) pad_out(field - n);
            else n = field;
        }
        for (int i = 0; i < n; i++) putchar(rd8(c + i));
        break;
    }
    case 4: {
        const char *t = (int8_t)rd8(v) ? "TRUE" : "FALSE";
        pad_out(w - (int)strlen(t));
        fputs(t, stdout);
        break;
    }
    case 5: {
        uint32_t u = size == 3 ? rd32(v) : size == 1 ? rd8(v) : rd16(v);
        uint32_t p = names + 2;
        for (uint32_t i = 0; i < u; i++) p += rd8(p) + 1;
        int n = rd8(p);
        pad_out(w - n);
        for (int i = 0; i < n; i++) putchar(rd8(p + 1 + i));
        break;
    }
    case 6: case 7: {
        double d = kind == 6 ? bits_f(rd32(v)) : rd_d(v);
        if (form != 2) fail("PAS_$WRITE: a real without digits is not modelled");
        printf("%*.*f", width, digits, d);
        break;
    }
    default: fail("PAS_$WRITE: kind %d", kind);
    }
    (void)names;
}

/* PAS_$READ and PAS_$READLN: the Pascal run time's text input from the
   standard input, as far as dpc's read and readln use it (owner
   2026-11-26, bead domain-pascal-54tf; heading from ../source
   lib/ftnlib/pasio.pas: pas_$read(fmt: word; var f; var v; max, digits:
   word; in names), val_param): a char (a line end reads as a blank), an
   integer of 1, 2 or 4 bytes after blanks and line ends, a character
   array or varying string to the line's end (at most max, the array
   padded with blanks).  READLN skips past the next line end.  A text file
   that was opened and reset reads the same input; one opened and not
   reset fails. */
static void check_reading(uint32_t f)
{
    struct tfile *t = tfile_of(f);
    if (t && !t->reading) fail("read from [%s]: not reset", t->name);
}

static void run_pas_read(void)
{
    uint32_t sp = reg(M68K_REG_A7);
    check_reading(rd32(sp + 6));
    uint32_t fmt = rd16(sp + 4), v = rd32(sp + 10);
    int max = (int16_t)rd16(sp + 14);
    int size = (fmt >> 4) & 3, kind = fmt & 15;
    int c;
    switch (kind) {
    case 0: case 1: case 8: case 9: {
        long x = 0;
        int neg = 0;
        do c = getchar(); while (c == ' ' || c == '\t' || c == '\n');
        if (c == '-' || c == '+') { neg = c == '-'; c = getchar(); }
        while (c >= '0' && c <= '9') { x = x * 10 + (c - '0'); c = getchar(); }
        if (c != EOF) ungetc(c, stdin);
        if (neg) x = -x;
        if (kind == 1 || kind == 9) wr32(v, (uint32_t)x);
        else if (size == 1) wr8(v, (uint32_t)x);
        else wr16(v, (uint32_t)x);
        break;
    }
    case 2:
        c = getchar();
        if (c == '\n') { ungetc(c, stdin); c = ' '; }
        if (c == EOF) c = ' ';
        wr8(v, (uint32_t)c);
        break;
    case 3: case 10: {
        int n = 0;
        uint32_t d = kind == 3 ? v : v + 2;
        while (n < max && (c = getchar()) != EOF) {
            if (c == '\n') { ungetc(c, stdin); break; }
            wr8(d + n++, (uint32_t)c);
        }
        if (kind == 3) for (int i = n; i < max; i++) wr8(d + i, ' ');
        else wr16(v, (uint32_t)n);
        break;
    }
    default: fail("PAS_$READ: kind %d", kind);
    }
}

/* PAS_$CTOV, PAS_$SUBSTR, PAS_$APPEND: the Pascal run time's varying
   strings (`substr', `append'; ref pp. 4-189, 4-21), as the headings of
   ../source lib/ftnlib/strings.pas have them: pas_$ctov(in c; len):
   vstring and pas_$substr(in s; start, len): vstring, val_param, the
   result's address pushed last; pas_$append(nargs, maxlen; in out dst;
   in s1 .. s9), val_param.  A varying string is its length word, then
   its characters; each routine puts a null after them. */
static void run_pas_string(const char *name)
{
    uint32_t sp = reg(M68K_REG_A7);
    if (!strcmp(name, "PAS_$PTOC")) {        /* ref p. 4-149: a null after the characters */
        uint32_t s = rd32(sp + 4);
        wr8(s + 2 + rd16(s), 0);
    } else if (!strcmp(name, "PAS_$CTOP")) { /* ref p. 4-61: the length from the null */
        uint32_t s = rd32(sp + 4), n = 0;
        while (rd8(s + 2 + n) != 0)
            if (++n > 0xffff) fail("PAS_$CTOP: no null byte");
        wr16(s, n);
    } else if (!strcmp(name, "PAS_$CTOV")) {
        uint32_t res = rd32(sp + 4), c = rd32(sp + 8), len = rd16(sp + 12);
        wr16(res, len);
        for (uint32_t i = 0; i < len; i++) wr8(res + 2 + i, rd8(c + i));
        wr8(res + 2 + len, 0);
    } else if (!strcmp(name, "PAS_$SUBSTR")) {
        uint32_t res = rd32(sp + 4), src = rd32(sp + 8);
        uint32_t start = rd16(sp + 12), len = rd16(sp + 14);
        if (start == 0 || start + len - 1 > rd16(src))
            fail("PAS_$SUBSTR: %u characters from %u of a string of %u", len, start, rd16(src));
        wr16(res, len);
        for (uint32_t i = 0; i < len; i++) wr8(res + 2 + i, rd8(src + 2 + start - 1 + i));
        wr8(res + 2 + len, 0);
    } else {
        uint32_t nargs = rd16(sp + 4), maxlen = rd16(sp + 6), dst = rd32(sp + 8);
        uint32_t len = rd16(dst);
        if (nargs < 3 || nargs > 11) fail("PAS_$APPEND: nargs %u", nargs);
        for (uint32_t k = 2; k < nargs; k++) {
            uint32_t src = rd32(sp + 12 + 4 * (k - 2)), n = rd16(src);
            if (maxlen != 0 && len + n > maxlen)
                fail("PAS_$APPEND: %u characters to %u, more than %u", n, len, maxlen);
            for (uint32_t i = 0; i < n; i++) wr8(dst + 2 + len + i, rd8(src + 2 + i));
            len += n;
        }
        wr16(dst, len);
        wr8(dst + 2 + len, 0);
    }
}

/* PAS_$STR_COMPARE(in s1, s2; rel): boolean, val_param (../source
   lib/ftnlib/strings.pas): s1 rel s2 for rel 0..5, =, <>, <=, >=, <, >;
   the shorter string as if padded with blanks (ref p. 4-207), characters
   unsigned.  Returns D0.b, 0xFF for true. */
static uint32_t run_pas_str_compare(void)
{
    uint32_t sp = reg(M68K_REG_A7);
    uint32_t s1 = rd32(sp + 4), s2 = rd32(sp + 8), rel = rd16(sp + 12);
    uint32_t n1 = rd16(s1), n2 = rd16(s2), c1 = ' ', c2 = ' ';
    for (uint32_t i = 0; i < (n1 > n2 ? n1 : n2) && c1 == c2; i++) {
        c1 = i < n1 ? rd8(s1 + 2 + i) : ' ';
        c2 = i < n2 ? rd8(s2 + 2 + i) : ' ';
    }
    int r = 0;
    switch (rel) {
    case 0: r = c1 == c2; break;
    case 1: r = c1 != c2; break;
    case 2: r = c1 <= c2; break;
    case 3: r = c1 >= c2; break;
    case 4: r = c1 < c2; break;
    case 5: r = c1 > c2; break;
    default: fail("PAS_$STR_COMPARE: relation %u", rel);
    }
    return r ? 0xff : 0;
}

/* Run stub `s' with SP pointing at the return address; then return. */
static void run_stub(struct stub *s)
{
    if (!strncmp(s->name, "FPP_$", 5)) {
        run_fpp(s->name);
        return;
    }
    if (!strcmp(s->name, "PAS_$WRITE") || !strcmp(s->name, "PAS_$WRITELN")
        || !strcmp(s->name, "PAS_$READ") || !strcmp(s->name, "PAS_$READLN")
        || !strcmp(s->name, "PAS_$OPEN") || !strcmp(s->name, "PAS_$REWRITE")
        || !strcmp(s->name, "PAS_$CLOSE") || !strcmp(s->name, "PAS_$CTOV")
        || !strcmp(s->name, "PAS_$SUBSTR") || !strcmp(s->name, "PAS_$APPEND")
        || !strcmp(s->name, "PAS_$STR_COMPARE") || !strcmp(s->name, "PAS_$PTOC")
        || !strcmp(s->name, "PAS_$CTOP") || !strcmp(s->name, "PAS_$RESET")
        || !strcmp(s->name, "PAS_$PUT") || !strcmp(s->name, "PAS_$GET")
        || !strcmp(s->name, "PAS_$EOF") || !strcmp(s->name, "PAS_$EOLN")) {
        uint32_t sp = reg(M68K_REG_A7);
        uint32_t d0 = garbage();
        if (!strcmp(s->name, "PAS_$WRITE")) run_pas_write();
        else if (!strcmp(s->name, "PAS_$WRITELN")) {
            uint32_t f = rd32(sp + 4);
            pas_file_out(f, "PAS_$WRITELN");
            putchar('\n');
            if (tfile_of(f)) tfile_of(f)->bol = 1;
        }
        else if (!strcmp(s->name, "PAS_$OPEN") || !strcmp(s->name, "PAS_$REWRITE")
                 || !strcmp(s->name, "PAS_$CLOSE") || !strcmp(s->name, "PAS_$RESET")
                 || !strcmp(s->name, "PAS_$PUT") || !strcmp(s->name, "PAS_$GET"))
            run_pas_file(s->name);
        else if (!strcmp(s->name, "PAS_$EOF")) {
            struct tfile *t = tfile_of(rd32(sp + 4));
            /* The standard input, or a text file (its lines are the test's
               input too), else a file of records. */
            if (!t || t->size == 0xffffffffu) {
                check_reading(rd32(sp + 4));
                int c = getchar();
                if (c != EOF) ungetc(c, stdin);
                d0 = (d0 & 0xffffff00) | (c == EOF ? 0xff : 0);
            } else
                d0 = (d0 & 0xffffff00) | (t->rewritten || t->eof ? 0xff : 0);
        }
        else if (!strcmp(s->name, "PAS_$EOLN")) {
            check_reading(rd32(sp + 4));
            int c = getchar();
            if (c == EOF) fail("PAS_$EOLN: read past the end of the file");
            ungetc(c, stdin);
            d0 = (d0 & 0xffffff00) | (c == '\n' ? 0xff : 0);
        }
        else if (!strcmp(s->name, "PAS_$READ")) run_pas_read();
        else if (!strcmp(s->name, "PAS_$CTOV") || !strcmp(s->name, "PAS_$SUBSTR")
                 || !strcmp(s->name, "PAS_$APPEND") || !strcmp(s->name, "PAS_$PTOC")
                 || !strcmp(s->name, "PAS_$CTOP")) run_pas_string(s->name);
        else if (!strcmp(s->name, "PAS_$STR_COMPARE"))
            d0 = (d0 & 0xffffff00) | run_pas_str_compare();
        else { int c; while ((c = getchar()) != EOF && c != '\n') ; }
        setreg(M68K_REG_D0, d0);
        setreg(M68K_REG_D1, garbage());
        setreg(M68K_REG_A0, garbage());
        setreg(M68K_REG_A1, garbage());
        setreg(M68K_REG_PC, rd32(sp));
        setreg(M68K_REG_A7, sp + 4);
        return;
    }
    uint32_t sp = reg(M68K_REG_A7);
    uint32_t a1 = rd32(sp + 4);       /* first slot as a longword */
    uint32_t w1 = rd16(sp + 4);       /* first slot as a word */
    const char *n = s->name + 6;      /* after EXEC_$ */
    enum res res = R_NONE;
    uint32_t rv = 0;

    /* A by-address argument must point at memory the program may use,
       and a word or longword at an even address (a real callee's access
       would take an address error): the stubs read in setup mode, so
       check here what the CPU would have. */
    if (strncmp(n, "LOGV_", 5) && strcmp(n, "MARK") && strcmp(n, "CLOBBER") &&
        strcmp(n, "NOSAVE") && strcmp(n, "NOSAVE_W")) {
        unsigned sz = (!strcmp(n, "LOG_C") || !strcmp(n, "LOG_BOOL") ||
                       !strcmp(n, "ID_BOOL") || !strcmp(n, "LOG_MEM")) ? 1 :
                      (!strcmp(n, "LOG_W") || !strcmp(n, "LOG_UW") ||
                       !strcmp(n, "ID_W")) ? 2 : 4;
        if (!valid(a1 & 0xffffff) || !valid((a1 + sz - 1) & 0xffffff)) {
            fail("%s: argument address 0x%08x is wild", s->name, a1);
            return;
        }
        if (sz > 1 && (a1 & 1)) {
            fail("%s: argument address 0x%08x is odd", s->name, a1);
            return;
        }
        if (!strcmp(n, "LOG_MEM")) {
            uint32_t pn = rd32(sp + 8);
            if (!valid(pn & 0xffffff) || (pn & 1)) {
                fail("%s: count address 0x%08x is wild or odd", s->name, pn);
                return;
            }
            uint32_t cnt = rd16(pn);
            if (cnt && !valid((a1 + cnt - 1) & 0xffffff)) {
                fail("%s: %u bytes at 0x%08x run wild", s->name, cnt, a1);
                return;
            }
        }
    }

    in_setup = 1;
    if (!strcmp(n, "LOG_L")) printf("%d\n", (int32_t)rd32(a1));
    else if (!strcmp(n, "LOG_W")) printf("%d\n", (int16_t)rd16(a1));
    else if (!strcmp(n, "LOG_UW")) printf("%u\n", rd16(a1));
    else if (!strcmp(n, "LOG_C")) printf("%u\n", rd8(a1));
    else if (!strcmp(n, "LOG_BOOL")) print_bool(rd8(a1));
    else if (!strcmp(n, "LOG_X")) printf("0x%08x\n", rd32(a1));
    else if (!strcmp(n, "LOG_MEM")) {
        uint32_t cnt = rd16(rd32(sp + 8));
        printf("mem");
        for (uint32_t i = 0; i < cnt && i < 256; i++) printf(" %02x", rd8(a1 + i));
        printf("\n");
    }
    else if (!strcmp(n, "LOGV_L")) printf("%d\n", (int32_t)a1);
    else if (!strcmp(n, "LOGV_W")) printf("%d\n", (int16_t)w1);
    else if (!strcmp(n, "LOGV_C")) printf("%u\n", w1 >> 8);
    else if (!strcmp(n, "MARK")) printf("mark %d\n", (int16_t)w1);
    else if (!strcmp(n, "ID_L")) { res = R_D0L; rv = rd32(a1); }
    else if (!strcmp(n, "ID_W")) { res = R_D0W; rv = rd16(a1); }
    else if (!strcmp(n, "ID_BOOL")) { res = R_D0B; rv = rd8(a1); }
    else if (!strcmp(n, "ID_P")) { res = R_A0; rv = rd32(a1); }
    else if (!strcmp(n, "CLOBBER")) { }
    else if (!strcmp(n, "NOSAVE")) { }
    else if (!strcmp(n, "NOSAVE_W")) printf("%d\n", (int16_t)w1);
    else if (!strcmp(n, "NOSAVE_ID_L")) { res = R_D0L; rv = rd32(a1); }
    else fail("unknown stub %s", s->name);
    in_setup = 0;

    /* The scratch registers a call may change (codegen-patterns 2). */
    setreg(M68K_REG_D0, garbage());
    setreg(M68K_REG_D1, garbage());
    setreg(M68K_REG_A0, garbage());
    setreg(M68K_REG_A1, garbage());
    if (!strncmp(n, "NOSAVE", 6)) {
        static const m68k_register_t nosave[] = {
            M68K_REG_D2, M68K_REG_D3, M68K_REG_D4, M68K_REG_D5, M68K_REG_D6,
            M68K_REG_D7, M68K_REG_A2, M68K_REG_A3, M68K_REG_A4,
        };
        for (unsigned i = 0; i < sizeof nosave / sizeof nosave[0]; i++)
            setreg(nosave[i], garbage());
    }
    switch (res) {
    case R_D0L: setreg(M68K_REG_D0, rv); break;
    case R_D0W: setreg(M68K_REG_D0, (garbage() & 0xffff0000u) | rv); break;
    case R_D0B: setreg(M68K_REG_D0, (garbage() & 0xffffff00u) | rv); break;
    case R_A0:  setreg(M68K_REG_A0, rv); break;
    default: break;
    }
    /* condition codes: junk too (X N Z V C) */
    setreg(M68K_REG_SR, (reg(M68K_REG_SR) & 0xff00u) | (garbage() & 0x1f));
    /* rts */
    setreg(M68K_REG_PC, rd32(sp));
    setreg(M68K_REG_A7, sp + 4);
}

/* ------------------------------------------------------------------ */
/* Calls                                                                */
/* ------------------------------------------------------------------ */

#define MAX_ARGS 16
struct arg {
    int byaddr, out;
    char size;            /* 'l', 'w', 'b' */
    int64_t val;
    uint32_t cell;
};

static uint32_t arg_next = ARG_BASE;

static int parse_arg(const char *t, struct arg *a)
{
    memset(a, 0, sizeof *a);
    if (*t == '@') { a->byaddr = 1; t++; }
    if ((t[0] != 'l' && t[0] != 'w' && t[0] != 'b') || t[1] != ':') return -1;
    a->size = t[0];
    char *end;
    a->val = strtoll(t + 2, &end, 0);
    if (*end == '!') { a->out = 1; end++; }
    if (*end) return -1;
    if (a->out && !a->byaddr) return -1;
    return 0;
}

static const uint32_t canary[16] = {
    0, 0, 0xd2d2d2d2u, 0xd3d3d3d3u, 0xd4d4d4d4u, 0xd5d5d5d5u,
    0xd6d6d6d6u, 0xd7d7d7d7u,
    0, 0, 0x0a2a2a2au, 0x0a3a3a3au, 0x0a4a4a4au, 0x0a5a5a5au,
    0x0a6a6a6au, 0,
};

static long max_steps = 2000000;
static struct stub *stub_at(uint32_t pc)
{
    for (struct stub *s = stubs; s->name; s++)
        if (s->defined && s->addr == pc && s->addr != counter_addr && s->addr != output_addr)
            return s;
    return NULL;
}

static const char *exc_name(unsigned v)
{
    switch (v) {
    case 2: return "bus error";
    case 3: return "address error (word/long access at an odd address)";
    case 4: return "illegal instruction";
    case 5: return "zero divide";
    case 6: return "CHK";
    case 7: return "TRAPV";
    case 8: return "privilege violation";
    case 9: return "trace";
    case 10: return "line 1010 (A-line)";
    case 11: return "line 1111 (F-line)";
    default: return (v >= 32 && v < 48) ? "TRAP" : "exception";
    }
}

/* Run one call; return 0 on success. */
static int do_call(char *spec)
{
    char *toks[MAX_ARGS + 4];
    int nt = 0;
    for (char *t = strtok(spec, " \t"); t && nt < MAX_ARGS + 4; t = strtok(NULL, " \t"))
        toks[nt++] = t;
    if (nt < 1) { fail("empty --call"); return -1; }
    uint32_t entry = (uint32_t)strtoul(toks[0], NULL, 0);
    struct arg args[MAX_ARGS];
    int na = 0;
    const char *rkind = NULL;
    for (int i = 1; i < nt; i++) {
        if (!strcmp(toks[i], "->")) {
            if (i + 1 >= nt) { fail("-> needs a kind"); return -1; }
            rkind = toks[++i];
            continue;
        }
        if (na == MAX_ARGS || parse_arg(toks[i], &args[na]) < 0) {
            fail("bad argument `%s'", toks[i]);
            return -1;
        }
        na++;
    }

    in_setup = 1;
    /* Fresh stack, filled with a pattern; a guard area above it. */
    memset(mem + STACK_BASE, 0xa5, STACK_TOP - STACK_BASE);
    for (uint32_t a = STACK_TOP; a < GUARD_TOP; a += 4) wr32(a, 0x6a6a0000u | (a & 0xffff));

    /* Argument cells */
    for (int i = 0; i < na; i++) {
        struct arg *a = &args[i];
        if (!a->byaddr) continue;
        arg_next = (arg_next + 3) & ~3u;
        if (arg_next + 8 > ARG_TOP) { fail("out of argument cells"); return -1; }
        a->cell = arg_next;
        arg_next += 4;
        if (a->size == 'l') wr32(a->cell, (uint32_t)a->val);
        else if (a->size == 'w') wr16(a->cell, (uint32_t)a->val);
        else wr8(a->cell, (uint32_t)a->val);
    }
    /* Pushes: slot sizes, a pad first when they do not total 4n. */
    uint32_t sp = STACK_TOP;
    unsigned total = 0;
    for (int i = 0; i < na; i++)
        total += (args[i].byaddr || args[i].size == 'l') ? 4 : 2;
    if (total % 4) sp -= 2;
    for (int i = na - 1; i >= 0; i--) {
        struct arg *a = &args[i];
        if (a->byaddr) { sp -= 4; wr32(sp, a->cell); }
        else if (a->size == 'l') { sp -= 4; wr32(sp, (uint32_t)a->val); }
        else if (a->size == 'w') { sp -= 2; wr16(sp, (uint32_t)a->val); }
        else { sp -= 2; wr8(sp, (uint32_t)a->val); }   /* high byte */
    }
    uint32_t sp_args = sp;
    sp -= 4;
    wr32(sp, RET_SENTINEL);

    for (int r = 0; r < 16; r++) {
        if (r == 15) continue;
        uint32_t v = canary[r];
        if (r == 0 || r == 1 || r == 8 || r == 9) v = garbage();
        setreg((m68k_register_t)(M68K_REG_D0 + r), v);
    }
    setreg(M68K_REG_A7, sp);
    setreg(M68K_REG_PC, entry);
    in_setup = 0;
    fp_setup();
    wild_addr = 0xffffffffu;

    long steps = 0;
    uint32_t last_pc = entry;
    for (;;) {
        uint32_t pc = reg(M68K_REG_PC);
        if (pc == RET_SENTINEL) break;
        if (pc >= VEC_HANDLERS && pc < VEC_HANDLERS + 0x200) {
            unsigned v = (pc - VEC_HANDLERS) / 2;
            fail("%s (vector %u) at pc 0x%06x", exc_name(v), v, last_pc);
            if (v == 3) {
                extern unsigned int m68ki_aerr_address;
                printf("!! access address 0x%06x\n", m68ki_aerr_address);
            }
            return -1;
        }
        struct stub *s = stub_at(pc);
        if (s) {
            run_stub(s);
            if (failed) return -1;
            continue;
        }
        /* A frame's own code, the trampoline of a nested routine passed as
         * an argument (codegen-patterns 1.6): only in a live frame. */
        int in_frame = pc >= reg(M68K_REG_A7) && pc < STACK_TOP;
        if ((pc < bin_base || pc >= bin_end) && !in_frame) {
            fail("pc 0x%06x outside the binary (from 0x%06x)", pc, last_pc);
            return -1;
        }
        if (trace) {
            char buf[128];
            in_setup = 1;
            m68k_disassemble(buf, pc, cpu_type);
            in_setup = 0;
            fprintf(stderr, "%06x  %-34s D0=%08x D1=%08x A0=%08x A1=%08x SP=%06x\n",
                    pc, buf, reg(M68K_REG_D0), reg(M68K_REG_D1), reg(M68K_REG_A0),
                    reg(M68K_REG_A1), reg(M68K_REG_A7));
        }
        last_pc = pc;
        if (cpu_type == M68K_CPU_TYPE_68010 || !run_fpu(pc))
            m68k_execute(1);
        if (failed) return -1;
        /* an exception first: its vector fetch is a "wild" low read */
        pc = reg(M68K_REG_PC);
        if (pc >= VEC_HANDLERS && pc < VEC_HANDLERS + 0x200) continue;
        if (wild_addr != 0xffffffffu) {
            fail("wild %s at 0x%06x (pc 0x%06x)", wild_kind, wild_addr, last_pc);
            return -1;
        }
        if (reg(M68K_REG_A7) < STACK_BASE + 0x100) {
            fail("stack overflow: SP 0x%06x (pc 0x%06x)", reg(M68K_REG_A7), last_pc);
            return -1;
        }
        if (++steps > max_steps) {
            fail("no return after %ld instructions (pc 0x%06x)", max_steps, reg(M68K_REG_PC));
            return -1;
        }
    }

    in_setup = 1;
    int ok = 0;
    for (int r = 2; r < 16; r++) {
        if (r == 8 || r == 9 || r == 15) continue;
        uint32_t v = reg((m68k_register_t)(M68K_REG_D0 + r));
        if (v != canary[r]) {
            fail("%c%d not preserved: 0x%08x, was 0x%08x", r < 8 ? 'D' : 'A', r & 7, v, canary[r]);
            ok = -1;
        }
    }
    if (!fp_check()) ok = -1;
    if (reg(M68K_REG_A7) != sp_args) {
        fail("SP 0x%06x after return, expected 0x%06x", reg(M68K_REG_A7), sp_args);
        ok = -1;
    }
    for (uint32_t a = STACK_TOP; a < GUARD_TOP; a += 4)
        if (rd32(a) != (0x6a6a0000u | (a & 0xffff))) {
            fail("caller's stack above the arguments written at 0x%06x", a);
            ok = -1;
            break;
        }
    if (reg(M68K_REG_SR) & 0x0700) {
        fail("returned with interrupt mask %u", (reg(M68K_REG_SR) >> 8) & 7);
        ok = -1;
    }

    for (int i = 0; i < na; i++) {
        struct arg *a = &args[i];
        if (!a->out) continue;
        if (a->size == 'l') printf("out %d\n", (int32_t)rd32(a->cell));
        else if (a->size == 'w') printf("out %d\n", (int16_t)rd16(a->cell));
        else printf("out %u\n", rd8(a->cell));
    }
    if (rkind) {
        uint32_t d0 = reg(M68K_REG_D0);
        if (!strcmp(rkind, "l")) printf("=> %d\n", (int32_t)d0);
        else if (!strcmp(rkind, "w")) printf("=> %d\n", (int16_t)d0);
        else if (!strcmp(rkind, "uw")) printf("=> %u\n", d0 & 0xffff);
        else if (!strcmp(rkind, "c")) printf("=> %u\n", d0 & 0xff);
        else if (!strcmp(rkind, "b")) { printf("=> "); print_bool(d0 & 0xff); }
        else if (!strcmp(rkind, "a0")) printf("=> 0x%08x\n", reg(M68K_REG_A0));
        else { fail("bad result kind %s", rkind); ok = -1; }
    }
    in_setup = 0;
    return ok;
}

/* ------------------------------------------------------------------ */

static void usage(void)
{
    fprintf(stderr, "usage: runner [--trace] [--max-steps N] --bin FILE --base ADDR [--end ADDR] "
                    "[--text-end ADDR] [--stub NAME=ADDR]... --call 'ADDR [ARG]... [-> KIND]'...\n");
    exit(2);
}

int main(int argc, char **argv)
{
    const char *bin = NULL;
    char *calls[64];
    int ncalls = 0;
    int have_base = 0;
    uint32_t end_addr = 0;

    mem = calloc(1, MEM_SIZE);
    if (!mem) { perror("calloc"); return 2; }
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--trace")) trace = 1;
        else if (!strcmp(argv[i], "--mathchip")) cpu_type = M68K_CPU_TYPE_68020;
        else if (!strcmp(argv[i], "--max-steps") && i + 1 < argc) max_steps = atol(argv[++i]);
        else if (!strcmp(argv[i], "--bin") && i + 1 < argc) bin = argv[++i];
        else if (!strcmp(argv[i], "--text-end") && i + 1 < argc) text_end = (uint32_t)strtoul(argv[++i], NULL, 0);
        else if (!strcmp(argv[i], "--end") && i + 1 < argc) end_addr = (uint32_t)strtoul(argv[++i], NULL, 0);
        else if (!strcmp(argv[i], "--base") && i + 1 < argc) {
            bin_base = (uint32_t)strtoul(argv[++i], NULL, 0);
            have_base = 1;
        }
        else if (!strcmp(argv[i], "--stub") && i + 1 < argc) {
            char *s = argv[++i], *eq = strchr(s, '=');
            if (!eq) usage();
            *eq = 0;
            struct stub *st;
            for (st = stubs; st->name; st++)
                if (!strcmp(st->name, s)) break;
            if (!st->name) { fprintf(stderr, "runner: unknown stub %s\n", s); return 2; }
            st->addr = (uint32_t)strtoul(eq + 1, NULL, 0);
            st->defined = 1;
            if (!strcmp(st->name, "EXEC_$COUNTER")) counter_addr = st->addr;
            if (!strcmp(st->name, "PAS_$OUTPUT")) output_addr = st->addr;
        }
        else if (!strcmp(argv[i], "--call") && i + 1 < argc && ncalls < 64) calls[ncalls++] = argv[++i];
        else usage();
    }
    if (!bin || !have_base || bin_base < 0x1000 || bin_base >= ARG_BASE) usage();

    FILE *f = fopen(bin, "rb");
    if (!f) { perror(bin); return 2; }
    size_t n = fread(mem + bin_base, 1, ARG_BASE - bin_base, f);
    fclose(f);
    bin_end = bin_base + (uint32_t)n;
    /* bss past the end of the flat image */
    if (end_addr > bin_end) bin_end = end_addr;
    if (bin_end > ARG_BASE) { fprintf(stderr, "runner: image too large\n"); return 2; }

    /* vectors */
    wr32(0, STACK_TOP);
    wr32(4, RET_SENTINEL);
    for (unsigned v = 2; v < 256; v++) {
        wr32(v * 4, VEC_HANDLERS + 2 * v);
        wr16(VEC_HANDLERS + 2 * v, 0x60fe);     /* bra.s * */
    }

    m68k_init();
    m68k_set_cpu_type(cpu_type);
    m68k_pulse_reset();
    /* supervisor mode, IPL 0 */
    setreg(M68K_REG_SR, 0x2000);

    for (int i = 0; i < ncalls && !failed; i++)
        do_call(calls[i]);
    fflush(stdout);
    return failed ? 1 : 0;
}
