/*
 * tools/exectest/fpu881.h - the MC68881 instructions dpc generates
 * (`-cpu mathchip'), for runner.c: Musashi's core as used here has none.
 *
 * Values are kept with the chip's 64-bit mantissa and rounded to nearest
 * even, computed in integers (the host's long double may be a double).  No
 * traps, no NaN and no denormal extended values: such a result fails the
 * run.  Included by runner.c after its memory and register helpers.
 */

typedef unsigned __int128 u128;
typedef struct { int neg, exp, inf; uint64_t m; } fx;  /* m * 2^(exp-63), m normalised; 0: m = 0 */

static fx fpr[8];
static int fp_n, fp_z;

static fx fx_norm(int neg, int exp, u128 m, int sticky)     /* m * 2^(exp-127) */
{
    fx r = { neg, 0, 0, 0 };
    if (!m) return r;
    while (!(m >> 127)) { m <<= 1; exp--; }
    uint64_t hi = (uint64_t)(m >> 64), lo = (uint64_t)m;
    const uint64_t half = 1ull << 63;
    if (lo > half || (lo == half && (sticky || (hi & 1))))
        if (++hi == 0) { hi = half; exp++; }
    r.m = hi; r.exp = exp;
    return r;
}
static fx fx_int(int64_t v)
{
    uint64_t u = v < 0 ? 0 - (uint64_t)v : (uint64_t)v;
    return fx_norm(v < 0, 127, u, 0);
}
static fx fx_double(double d)
{
    uint64_t b; memcpy(&b, &d, 8);
    int e = (int)(b >> 52 & 0x7ff); uint64_t f = b & 0xfffffffffffffull;
    fx r = { (int)(b >> 63), 0, 0, 0 };
    if (e == 0x7ff) { if (f) fail("MC68881: a NaN operand"); r.inf = 1; return r; }
    if (e) f |= 1ull << 52; else e = 1;
    return fx_norm(r.neg, e - 1023 - 52 + 127, f, 0);
}
/* Rounded to `bits' of mantissa with exponents from `emin' up. */
static double fx_round(fx a, int bits, int emin, int emax)
{
    if (a.inf) return a.neg ? -INFINITY : INFINITY;
    if (!a.m) return a.neg ? -0.0 : 0.0;
    int drop = 64 - bits;
    if (a.exp < emin) drop += emin - a.exp;
    uint64_t q, rem, half;
    if (drop > 64) return a.neg ? -0.0 : 0.0;
    if (drop == 64) { q = 0; rem = a.m; half = 1ull << 63; }
    else { q = a.m >> drop; rem = a.m & ((1ull << drop) - 1); half = 1ull << (drop - 1); }
    if (rem > half || (rem == half && (q & 1))) q++;
    double r = ldexp((double)q, a.exp - 63 + drop);
    if (fabs(r) >= ldexp(1.0, emax + 1)) r = INFINITY;
    return a.neg ? -r : r;
}
static double fx_to_double(fx a) { return fx_round(a, 53, -1022, 1023); }
static float fx_to_float(fx a) { return (float)fx_round(a, 24, -126, 127); }

static fx fx_intrz(fx a)
{
    if (a.inf || !a.m || a.exp >= 63) return a;
    if (a.exp < 0) a.m = 0;
    else a.m &= ~0ull << (63 - a.exp);
    return a;
}
static int64_t fx_to_int(fx a, int bits)                    /* round to nearest even */
{
    int64_t max = (1ll << (bits - 1)) - 1;
    if (a.inf || a.exp >= 62) return a.m || a.inf ? (a.neg ? -max - 1 : max) : 0;
    if (!a.m || a.exp < -1) return 0;
    uint64_t q = a.exp < 0 ? 0 : a.m >> (63 - a.exp);
    uint64_t rem = a.exp < 0 ? a.m : a.m << a.exp << 1;
    if (rem > 1ull << 63 || (rem == 1ull << 63 && (q & 1))) q++;
    int64_t v = a.neg ? -(int64_t)q : (int64_t)q;
    return v > max ? max : v < -max - 1 ? -max - 1 : v;
}
static int fx_mag(fx a, fx b)
{
    if (a.inf || b.inf) return a.inf - b.inf;
    if (!a.m || !b.m) return (a.m != 0) - (b.m != 0);
    if (a.exp != b.exp) return a.exp < b.exp ? -1 : 1;
    return a.m < b.m ? -1 : a.m > b.m;
}
static fx fx_add(fx a, fx b)
{
    if (a.inf && b.inf && a.neg != b.neg) fail("MC68881: infinity less infinity");
    if (a.inf) return a;
    if (b.inf) return b;
    if (!b.m) { if (!a.m) a.neg &= b.neg; return a; }
    if (!a.m) return b;
    if (fx_mag(a, b) < 0) { fx t = a; a = b; b = t; }
    int d = a.exp - b.exp, sticky = 0;
    u128 x = (u128)a.m << 63, y = (u128)b.m << 63;          /* one bit for the carry */
    if (d > 126) { y = 0; sticky = 1; }
    else if (d) { sticky = (y & (((u128)1 << d) - 1)) != 0; y >>= d; }
    if (a.neg == b.neg) x += y;
    else { x -= y; if (sticky) x--; }                       /* below: x - 1 and a rest */
    fx r = fx_norm(a.neg, a.exp + 1, x, sticky);
    if (!r.m) r.neg = 0;
    return r;
}
static fx fx_mul(fx a, fx b)
{
    fx r = { a.neg ^ b.neg, 0, 0, 0 };
    if (a.inf || b.inf) {
        if (!(a.inf || a.m) || !(b.inf || b.m)) fail("MC68881: infinity times 0");
        r.inf = 1; return r;
    }
    if (!a.m || !b.m) return r;
    return fx_norm(r.neg, a.exp + b.exp + 1, (u128)a.m * b.m, 0);
}
static fx fx_div(fx a, fx b)
{
    fx r = { a.neg ^ b.neg, 0, 0, 0 };
    if ((a.inf && b.inf) || (!a.inf && !a.m && !b.inf && !b.m)) fail("MC68881: 0/0");
    if (a.inf || (!b.inf && !b.m)) { r.inf = 1; return r; }
    if (b.inf || !a.m) return r;
    u128 n = (u128)a.m << 63;                               /* the quotient has 63 or 64 bits */
    u128 q = n / b.m, rem = n % b.m;
    q = q << 63 | (rem << 63) / b.m;
    int sticky = (rem << 63) % b.m != 0;
    return fx_norm(r.neg, a.exp - b.exp + 1, q, sticky);    /* q = a/b * 2^126 */
}
static fx fx_sqrt(fx a)
{
    if (a.neg && a.m) fail("MC68881: the square root of a negative number");
    if (a.inf || !a.m) return a;
    int odd = a.exp & 1, e = (a.exp - odd) / 2;
    u128 n = (u128)a.m << (62 + odd);                       /* a * 2^-2e * 2^125 */
    /* The root of n * 2^k, a bit at a time, 80 bits with a rest. */
    u128 root = 0, rem = 0;
    n <<= 1;                                                /* ... * 2^126: even */
    for (int i = 0; i < 90; i++) {
        rem = rem << 2 | (n >> 126 & 3); n <<= 2;
        u128 t = root << 2 | 1;
        root <<= 1;
        if (rem >= t) { rem -= t; root |= 1; }
    }
    return fx_norm(0, e + 127 - 89 + 0, root, rem != 0);
}

/* The address of operand mode `ea' of `n' bytes; *pc past its words. */
static uint32_t fp_ea(unsigned ea, int n, uint32_t *pc)
{
    unsigned m = ea >> 3 & 7, r = ea & 7;
    m68k_register_t an = (m68k_register_t)(M68K_REG_A0 + r);
    uint32_t base = *pc, w;
#define EXT() (*pc += 2, (int16_t)rd16(*pc - 2))
    switch (m) {
    case 2: return reg(an);
    case 3: base = reg(an); setreg(an, base + n); return base;
    case 4: setreg(an, reg(an) - n); return reg(an);
    case 5: return reg(an) + EXT();
    case 6: base = reg(an); break;
    case 7:
        if (r == 0) return (uint32_t)EXT();
        if (r == 1) { *pc += 4; return rd32(*pc - 4); }
        if (r == 2) return base + EXT();
        if (r == 4) { *pc += n; return base; }
        if (r == 3) break;
        /* fall through */
    default: fail("MC68881: operand mode %u,%u at 0x%06x", m, r, *pc); return 0;
    }
    w = (uint16_t)EXT();
    uint32_t x = reg((m68k_register_t)(M68K_REG_D0 + (w >> 12)));
    if (!(w & 0x800)) x = (uint32_t)(int16_t)x;
    x <<= w >> 9 & 3;
    if (!(w & 0x100)) return base + x + (int8_t)w;
    /* The full format: a base displacement, no memory indirection. */
    if (w & 0x80) base = 0;
    if (w & 0x40) x = 0;
    if (w & 7) fail("MC68881: a memory indirect operand at 0x%06x", *pc - 2);
    if ((w >> 4 & 3) == 2) base += EXT();
    else if ((w >> 4 & 3) == 3) { *pc += 4; base += rd32(*pc - 4); }
    return base + x;
#undef EXT
}

static fx rd_x(uint32_t a)
{
    uint32_t w = rd16(a);
    fx r = { (int)(w >> 15), (int)(w & 0x7fff) - 16383, (w & 0x7fff) == 0x7fff, (uint64_t)rd32(a + 4) << 32 | rd32(a + 8) };
    return r;
}
static void wr_x(uint32_t a, fx v)
{
    wr32(a, (uint32_t)(v.neg << 15 | (v.inf ? 0x7fff : v.m ? v.exp + 16383 : 0)) << 16);
    wr32(a + 4, (uint32_t)(v.m >> 32));
    wr32(a + 8, (uint32_t)v.m);
}

static int fp_true(unsigned c)
{
    switch (c & 0xf) {
    case 0x0: return 0;
    case 0x1: return fp_z;
    case 0x2: return !fp_z && !fp_n;
    case 0x3: return fp_z || !fp_n;
    case 0x4: return fp_n && !fp_z;
    case 0x5: return fp_z || fp_n;
    case 0xe: return !fp_z;
    case 0xf: return 1;
    default: fail("MC68881: condition 0x%x", c); return 0;
    }
}

/* Run the MC68881 instruction at pc, if one is there. */
static int run_fpu(uint32_t pc)
{
    unsigned op = rd16(pc), ea = op & 0x3f, type = op >> 6 & 7;
    if ((op & 0xfe00) != 0xf200) return 0;
    static const int bytes[8] = { 4, 4, 12, 0, 2, 8, 1, 0 };
    pc += 2;
    if (type == 2 || type == 3) {                           /* fbcc */
        int32_t d = type == 2 ? (int16_t)rd16(pc) : (int32_t)rd32(pc);
        setreg(M68K_REG_PC, fp_true(ea) ? pc + d : pc + (type == 2 ? 2 : 4));
        return 1;
    }
    unsigned w = rd16(pc);
    pc += 2;
    if (type == 1) {                                        /* fscc */
        uint32_t v = fp_true(w) ? 0xff : 0;
        if (ea < 8) setreg((m68k_register_t)ea, (reg((m68k_register_t)ea) & ~0xffu) | v);
        else { uint32_t a = fp_ea(ea, 1, &pc); m68k_write_memory_8(a, v); }
        setreg(M68K_REG_PC, pc);
        return 1;
    }
    if (type) { fail("MC68881: instruction 0x%04x at 0x%06x", op, pc - 4); return 1; }
    unsigned fmt = w >> 10 & 7, dst = w >> 7 & 7;
    fx s = { 0, 0, 0, 0 }, *d = &fpr[dst];
    switch (w >> 13) {
    case 6: case 7: {                                       /* fmovem */
        int n = 0;
        if ((w & 0x1f00) != ((w >> 13) == 7 && (ea >> 3) == 4 ? 0x0000 : 0x1000))
            fail("MC68881: fmovem 0x%04x", w);
        for (int i = 0; i < 8; i++) n += w >> i & 1;
        uint32_t a = fp_ea(ea, 12 * n, &pc);
        for (int i = 0; i < 8; i++) {
            /* bit 7 is FP0, but FP7 for -(An) */
            int bit = (ea >> 3) == 4 ? i : 7 - i;
            if (!(w >> bit & 1)) continue;
            if ((w >> 13) == 7) wr_x(a, fpr[i]); else fpr[i] = rd_x(a);
            a += 12;
        }
        setreg(M68K_REG_PC, pc);
        return 1;
    }
    case 3: {                                               /* fmove to ea */
        fx v = fpr[dst];
        uint32_t x = 0;
        if (fmt == 0) x = (uint32_t)fx_to_int(v, 32);
        else if (fmt == 4) x = (uint32_t)fx_to_int(v, 16);
        else if (fmt == 1) x = f_bits(fx_to_float(v));
        else if (fmt != 5 && fmt != 2) fail("MC68881: format %u stored", fmt);
        if (ea < 8) {
            uint32_t old = reg((m68k_register_t)ea);
            setreg((m68k_register_t)ea, fmt == 4 ? (old & 0xffff0000u) | (x & 0xffff) : x);
        } else {
            uint32_t a = fp_ea(ea, bytes[fmt], &pc);
            if (fmt == 5) wr_d(a, fx_to_double(v));
            else if (fmt == 2) wr_x(a, v);
            else if (fmt == 4) m68k_write_memory_16(a, x & 0xffff);
            else wr32(a, x);
        }
        setreg(M68K_REG_PC, pc);
        return 1;
    }
    case 0: s = fpr[fmt]; break;
    case 2:
        if (fmt == 7) {                                     /* fmovecr */
            static const double rom[] = { 1, 10, 1e2, 1e4, 1e8, 1e16 };
            unsigned k = w & 0x7f;
            if (k >= 0x32 && k < 0x38) s = fx_double(rom[k - 0x32]);
            else if (k != 0x0f) fail("MC68881: constant 0x%02x", k);
            w &= ~0x7fu;
        } else if (ea < 8) {
            uint32_t x = reg((m68k_register_t)ea);
            s = fmt == 0 ? fx_int((int32_t)x) : fmt == 4 ? fx_int((int16_t)x) : fx_double(bits_f(x));
        } else {
            uint32_t a = fp_ea(ea, bytes[fmt], &pc);
            if (fmt == 0) s = fx_int((int32_t)rd32(a));
            else if (fmt == 4) s = fx_int((int16_t)rd16(a));
            else if (fmt == 1) s = fx_double(bits_f(rd32(a)));
            else if (fmt == 5) s = fx_double(rd_d(a));
            else if (fmt == 2) s = rd_x(a);
            else fail("MC68881: format %u read", fmt);
        }
        break;
    default: fail("MC68881: command 0x%04x at 0x%06x", w, pc - 2); return 1;
    }
    fx r, t;
    int store = 1;
    switch (w & 0x7f) {
    case 0x00: r = s; break;
    case 0x03: r = fx_intrz(s); break;
    case 0x04: r = fx_sqrt(s); break;
    case 0x18: r = s; r.neg = 0; break;
    case 0x1a: r = s; r.neg = !r.neg; break;
    case 0x20: r = fx_div(*d, s); break;
    case 0x22: r = fx_add(*d, s); break;
    case 0x23: r = fx_mul(*d, s); break;
    case 0x28: t = s; t.neg = !t.neg; r = fx_add(*d, t); break;
    case 0x38: t = s; t.neg = !t.neg; store = 0;
        r = d->inf && s.inf && d->neg == s.neg ? (fx){ 0, 0, 0, 0 } : fx_add(*d, t); break;
    case 0x3a: r = s; store = 0; break;
    default: fail("MC68881: operation 0x%02x at 0x%06x", w & 0x7f, pc); return 1;
    }
    if (store) *d = r;
    fp_z = !r.m && !r.inf;
    fp_n = r.neg;
    setreg(M68K_REG_PC, pc);
    return 1;
}

/* FP2-FP7 are a routine's to keep, as D2-D7. */
static fx fp_canary(int k) { return fx_int(-7777770 - k); }
static void fp_setup(void)
{
    for (int k = 0; k < 8; k++) fpr[k] = fp_canary(k);
}
static int fp_check(void)
{
    int ok = 1;
    for (int k = 2; k < 8; k++) {
        fx c = fp_canary(k);
        if (fpr[k].m != c.m || fpr[k].exp != c.exp || fpr[k].neg != c.neg) {
            fail("FP%d not preserved: %g", k, fx_to_double(fpr[k]));
            ok = 0;
        }
    }
    return ok;
}
