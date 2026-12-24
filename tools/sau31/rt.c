/*
 * tools/sau31/rt.c - the C side of a test program the SAU 31 PROM runs
 * (tools/exectest_be.py): its start routine, printf over the PROM's puts,
 * and the memset/memcpy clang may call.
 *
 * The PROM starts the program at EL1, big-endian, MMU off (every access
 * Device memory, so no unaligned access: built with -mstrict-align), x0
 * the handoff block and x30 a return into the PROM (sau31-prom
 * docs/interface.md, section 4).  dpc_start clears the bss, runs the
 * generated driver (dpc_driver_main) and returns; the PROM then prints
 * "PROGRAM RETURNED" and its prompt.
 */
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>

#include "prom_if.h"

int dpc_driver_main(void);
int printf(const char *fmt, ...);

extern char __bss_start[], __bss_end[];

static const struct prom_table *T;

void *memset(void *d, int c, size_t n)
{
    uint8_t *p = d;

    while (n--)
        *p++ = (uint8_t)c;
    return d;
}

void *memcpy(void *d, const void *s, size_t n)
{
    uint8_t *p = d;
    const uint8_t *q = s;

    while (n--)
        *p++ = *q++;
    return d;
}

void *memmove(void *d, const void *s, size_t n)
{
    uint8_t *p = d;
    const uint8_t *q = s;

    if (p < q) {
        while (n--)
            *p++ = *q++;
    } else {
        while (n--)
            p[n] = q[n];
    }
    return d;
}

static void prom_puts(const char *s)
{
    ((void (*)(const char *))(uintptr_t)T->entry[PROM_PUTS])(s);
}

#ifdef MMU
/* User code (dpc --native-user) loads and stores whole at any address,
 * which only Normal memory allows: an identity map of the low 4 GB in
 * 1 GB blocks, the first three Normal non-cacheable, the last (the
 * registers the PROM uses) Device.  The PROM turns the MMU off again when
 * the program has returned (sau31-prom docs/interface.md).
 *
 * But for the page at 0x3C3FF000, the kernel's user page, which is ours
 * here: the entries for a call through a cell (020) and through a routine
 * pointer (040) of ../source's docs/sau31-native-format.md, 8, for native
 * routines only; and the counters (100 to 3BF): add, and (clears), or,
 * exclusive or, for a longword, a word and a byte.  They leave nonsense in
 * the registers they may change but for w3 and w4. */
#define COUNTER(at, sz, op) \
    "\t.org user_page + " #at "\n\tldr" sz " w3, [x0]\n\t" op " w4, w3, w1\n" \
    "\tmov w16, #-1\n\tmov w17, w16\n\tcmp w16, #1\n\tstr" sz " w4, [x0]\n\tret\n"
#define COUNTERS(a, b, c, d, sz) \
    COUNTER(a, sz, "add") COUNTER(b, sz, "bic") COUNTER(c, sz, "orr") COUNTER(d, sz, "eor")
static uint64_t map[4] __attribute__((aligned(64)));
static uint64_t map2[512] __attribute__((aligned(4096)));
static uint64_t map3[512] __attribute__((aligned(4096)));

__asm__("\t.section .text.page,\"ax\"\n\t.p2align 12\nuser_page:\n\t.space 0x20\n"
        "\tldr w17, [x16, #4]\n\tldrh w12, [x17]\n\tmov w11, #0xa31f\n\tcmp w12, w11\n"
        "\tb.ne 1f\n\tldr w12, [x17, #4]\n\tbr x12\n1:\tbrk #1\n"
        "\tmov x11, x16\n\tmov x16, x17\n\tmov x17, x11\n\tldrh w12, [x16]\n\tb 2f\n\t.space 12\n"
        "2:\tmov w11, #0xa31f\n\tcmp w12, w11\n\tb.ne 3f\n\tldr w12, [x16, #4]\n\tbr x12\n3:\tbrk #2\n"
        COUNTERS(0x100, 0x120, 0x140, 0x160, "") COUNTERS(0x200, 0x220, 0x240, 0x260, "h")
        COUNTERS(0x300, 0x320, 0x340, 0x360, "b")
        "\t.p2align 12\n\t.text\n");
extern char user_page[];

static void mmu_on(void)
{
    uint64_t sctlr;

    for (uint64_t i = 0; i < 4; i++)
        map[i] = i << 30 | 1 << 10 /* AF */ | 2 << 8 /* SH */ | 1 /* a block */ |
                 (i < 3 ? 1 << 2 /* MAIR 1 */ : 3ull << 53 /* no execution */);
    /* The first GB in 2 MB blocks, the last of them below 0x3C400000 in
     * pages. */
    for (uint64_t i = 0; i < 512; i++) {
        map2[i] = i << 21 | 1 << 10 | 2 << 8 | 1 << 2 | 1;
        map3[i] = 0x3C200000 | i << 12 | 1 << 10 | 2 << 8 | 1 << 2 | 3;
    }
    map3[511] = (uint64_t)user_page | 1 << 10 | 2 << 8 | 1 << 2 | 3;
    map2[0x3C200000 >> 21] = (uint64_t)map3 | 3;
    map[0] = (uint64_t)map2 | 3;
    __asm__ volatile("dsb sy\n\tmsr mair_el1, %0\n\tmsr tcr_el1, %1\n\tmsr ttbr0_el1, %2\n\tisb\n\t"
                     "tlbi vmalle1\n\tdsb sy\n\tisb"
                     : : "r"(0x4400ull), "r"(1ull << 23 | 2ull << 12 | 32), "r"((uint64_t)map));
    __asm__ volatile("mrs %0, sctlr_el1" : "=r"(sctlr));
    __asm__ volatile("msr sctlr_el1, %0\n\tisb" : : "r"(sctlr | 1));
}
#endif

uint64_t dpc_start(uint32_t handoff)
{
    (void)handoff;
    for (char *p = __bss_start; p < __bss_end; p++)
        *p = 0;
#ifdef MMU
    mmu_on();
#endif
    T = (const struct prom_table *)(uintptr_t)PROM_TABLE_ADDR;
    dpc_driver_main();
    return 0;
}

/* `exp' for tests/exec/real_exp.pas, by the kernel's name (libm's) and by
 * the one native elements have (`native_$exp', ../source): the series. */
double exp(double x)
{
    double t = 1, r = 1, y = x / 64;

    for (int i = 1; i < 20; i++)
        r += t = t * y / i;
    for (int i = 0; i < 6; i++)
        r *= r;
    return r;
}
float expf(float x) { return (float)exp(x); }
double native_exp(double x) __asm__("native_$exp");
double native_exp(double x) { return exp(x); }

/* ---- printf: %d %i %u %x %X %c %s %f %%, with l/ll, width, 0, -, .prec */

struct buf {
    char b[512];
    size_t n;
};

static void put(struct buf *o, char c)
{
    if (o->n == sizeof o->b - 1) {
        o->b[o->n] = 0;
        prom_puts(o->b);
        o->n = 0;
    }
    o->b[o->n++] = c;
}

static void field(struct buf *o, const char *s, size_t len, int width, int left, char pad)
{
    int fill = width > (int)len ? width - (int)len : 0;

    if (!left && pad == '0' && len && (s[0] == '-')) {
        put(o, '-');
        s++;
        len--;
    }
    if (!left)
        while (fill-- > 0)
            put(o, pad);
    while (len--)
        put(o, *s++);
    if (left)
        while (fill-- > 0)
            put(o, ' ');
}

static size_t utoa(char *t, unsigned long long v, unsigned base, int upper)
{
    char r[24];
    size_t n = 0, k = 0;
    const char *dig = upper ? "0123456789ABCDEF" : "0123456789abcdef";

    do {
        r[n++] = dig[v % base];
        v /= base;
    } while (v);
    while (n)
        t[k++] = r[--n];
    return k;
}

int printf(const char *fmt, ...)
{
    struct buf o = { .n = 0 };
    va_list ap;

    va_start(ap, fmt);
    for (const char *f = fmt; *f; f++) {
        if (*f != '%') {
            put(&o, *f);
            continue;
        }
        f++;
        int left = 0, width = 0, prec = -1, lng = 0;
        char pad = ' ';
        for (;; f++) {
            if (*f == '-')
                left = 1;
            else if (*f == '0')
                pad = '0';
            else
                break;
        }
        while (*f >= '0' && *f <= '9')
            width = width * 10 + (*f++ - '0');
        if (*f == '.') {
            prec = 0;
            f++;
            while (*f >= '0' && *f <= '9')
                prec = prec * 10 + (*f++ - '0');
        }
        while (*f == 'l') {
            lng++;
            f++;
        }
        char t[64];
        size_t n = 0;
        switch (*f) {
        case 'd':
        case 'i': {
            long long v = lng ? va_arg(ap, long long) : va_arg(ap, int);
            unsigned long long u = v < 0 ? -(unsigned long long)v : (unsigned long long)v;
            if (v < 0)
                t[n++] = '-';
            n += utoa(t + n, u, 10, 0);
            field(&o, t, n, width, left, pad);
            break;
        }
        case 'u':
        case 'x':
        case 'X': {
            unsigned long long v = lng ? va_arg(ap, unsigned long long) : va_arg(ap, unsigned);
            n = utoa(t, v, *f == 'u' ? 10 : 16, *f == 'X');
            field(&o, t, n, width, left, pad);
            break;
        }
        case 'c':
            t[0] = (char)va_arg(ap, int);
            field(&o, t, 1, width, left, ' ');
            break;
        case 's': {
            const char *s = va_arg(ap, const char *);
            size_t len = 0;
            while (s[len])
                len++;
            field(&o, s, len, width, left, ' ');
            break;
        }
        case 'f': {
            double v = va_arg(ap, double);
            if (prec < 0)
                prec = 6;
            if (v < 0) {
                t[n++] = '-';
                v = -v;
            }
            unsigned long long scale = 1;
            for (int i = 0; i < prec; i++)
                scale *= 10;
            unsigned long long all = (unsigned long long)(v * (double)scale + 0.5);
            n += utoa(t + n, all / scale, 10, 0);
            if (prec) {
                t[n++] = '.';
                unsigned long long frac = all % scale;
                for (unsigned long long d = scale / 10; d; d /= 10) {
                    t[n++] = (char)('0' + frac / d);
                    frac %= d;
                }
            }
            field(&o, t, n, width, left, pad);
            break;
        }
        case '%':
            put(&o, '%');
            break;
        default:
            put(&o, '%');
            put(&o, *f);
            break;
        }
    }
    va_end(ap);
    o.b[o.n] = 0;
    if (o.n)
        prom_puts(o.b);
    return (int)o.n;
}
