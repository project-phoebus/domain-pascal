/* runtime/aarch64/dpcrt.c - dpc's run-time library for aarch64 (macOS,
   user mode; docs/aarch64.md, runtime/README.md).

   The routines compiled Pascal calls on this target, in C under Apple's
   arm64 calling convention, which dpc's aarch64 output follows: argument
   k in xk, a value of less than 32 bits extended to 32 by the caller.
   Names keep Apollo's `$` (clang accepts it in identifiers) and are upper
   case, as dpc's external symbols are.

   Data is little-endian (owner, 2026-11-12): a varying string's length
   word and an enumeration name table's count are native words.

   - PAS_$WRITE / PAS_$WRITELN / PAS_$OUTPUT: `write`/`writeln` to the
     standard output (ref "Write, Writeln", pp. 4-215..4-220), with the
     headings of ../source lib/ftnlib/pasio.pas (`pas_$write(fmt; var f;
     in v; width; digits; in names); options(val_param)`), and the format
     word of dpc-ir's lower/write.rs: high byte the default width, bits
     7..6 the width's form, 5..4 the size, 3..0 the kind (kind 11, a
     64-bit integer, is dpc's own).
   - PAS_$READ / PAS_$READLN / PAS_$INPUT: `read`/`readln` from the
     standard input (ref "Read, Readln", p. 4-155); PAS_$EOF / PAS_$EOLN
     of it (pp. 4-73, 4-75).
   - PAS_$OPEN / PAS_$REWRITE / PAS_$CLOSE: text files written (below).
   - PAS_$NLG2: a non-local `goto` (p. 4-97).
   - PAS_$NEW / PAS_$DISPOSE: `new` and `dispose` (pp. 4-117, 4-64), the
     headings of ../source lib/ftnlib/new_dispose.pas: `pas_$new(out p:
     univ_ptr; size: linteger); options(val_param)`, `pas_$dispose(in out
     p: univ_ptr; size: linteger)`.  Dispose sets p to nil (p. 4-64).
   - PAS_$CTOV / PAS_$SUBSTR / PAS_$APPEND / PAS_$STR_COMPARE: `substr`,
     `append` and the comparisons of varying strings (pp.
     4-189, 4-21, 4-207), the headings of ../source lib/ftnlib/strings.pas:
     `pas_$ctov(in c; len): vstring`, `pas_$substr(in s; start, len):
     vstring` (the result's address first), `pas_$append(nargs, maxlen;
     in out dst; in s1 .. s9)`.  PAS_$PTOC / PAS_$CTOP: `ptoc` and `ctop`
     (pp. 4-149, 4-61), `(in out s)`. */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The standard output and input files: dpc passes their addresses; their
   contents are not used. */
char PAS_$OUTPUT[16];
char PAS_$INPUT[16];

/* Text files ("Open" p. 4-130, "Rewrite" p. 4-168, "Close" p. 4-41;
   owner 2026-12-11, bead domain-pascal-6t2v), the headings of
   ../source lib/ftnlib/pasio.pas: `pas_$open(nargs; var f; size; in name;
   namelen; in history; histlen; out st; bufsize); options(val_param)`,
   `pas_$rewrite(var f; size)`, `pas_$close(var f)`.  dpc passes nargs 7
   (no buffer size) and size -1 (a text file).  A file is known by its
   variable's address.  The names -STDOUT and -ERROUT are the standard
   output and error streams (p. 4-130; Table 8-1); another name a file,
   created or emptied by REWRITE ('NEW' refused when it exists, 'OLD' when
   it does not, p. 4-131).  REWRITE of a file never opened writes a
   temporary file (p. 4-168).  The status is 0, or 1 on an error.  Reading
   from these files is not supported. */
static struct text_file {
    const void *f;
    FILE *fp;
    int standard;
    char *path;
} text_files[16];

static FILE *out;

static void putc_out(int c) { putc(c, out); }

static struct text_file *text_file_of(const void *f)
{
    for (int i = 0; i < 16; i++)
        if (text_files[i].f == f) return &text_files[i];
    return NULL;
}

/* The stream WRITE and WRITELN to `f' go to: the standard output for
   PAS_$OUTPUT, else the open file's. */
static FILE *file_out(const void *f)
{
    struct text_file *t = f == (const void *)PAS_$OUTPUT ? NULL : text_file_of(f);
    if (t == NULL) return stdout;
    if (t->fp == NULL) {
        fprintf(stderr, "PAS_$WRITE: a file not open for writing\n");
        abort();
    }
    return t->fp;
}

static int name_is(const char *s, int n, const char *want)
{
    return (int)strlen(want) == n && strncasecmp(s, want, n) == 0;
}

void PAS_$OPEN(int16_t nargs, void *f, int32_t size, const char *name, int16_t namelen,
               const char *history, int16_t histlen, int32_t *st, int16_t bufsize)
{
    (void)size; (void)bufsize;
    struct text_file *t = text_file_of(f);
    if (t == NULL) t = text_file_of(NULL);
    if (t == NULL) { fprintf(stderr, "PAS_$OPEN: too many files\n"); abort(); }
    int status = 0;
    memset(t, 0, sizeof *t);
    if (name_is(name, namelen, "-STDOUT")) { t->fp = stdout; t->standard = 1; }
    else if (name_is(name, namelen, "-ERROUT")) { t->fp = stderr; t->standard = 1; }
    else {
        t->path = strndup(name, namelen);
        FILE *probe = fopen(t->path, "r");
        if (probe) fclose(probe);
        if ((probe && name_is(history, histlen, "NEW"))
            || (!probe && name_is(history, histlen, "OLD")))
            status = 1;
    }
    if (status) { free(t->path); t->path = NULL; }
    else t->f = f;
    if (nargs >= 7) *st = status;
}

void PAS_$REWRITE(void *f, int32_t size)
{
    (void)size;
    struct text_file *t = text_file_of(f);
    if (t == NULL) {
        t = text_file_of(NULL);
        if (t == NULL) { fprintf(stderr, "PAS_$REWRITE: too many files\n"); abort(); }
        memset(t, 0, sizeof *t);
        t->f = f;
        t->fp = tmpfile();
    } else if (!t->standard) {
        if (t->fp) fclose(t->fp);
        t->fp = fopen(t->path, "w");
    }
    if (t->fp == NULL) { fprintf(stderr, "PAS_$REWRITE: cannot write the file\n"); abort(); }
}

void PAS_$CLOSE(void *f)
{
    struct text_file *t = text_file_of(f);
    if (t == NULL) return;
    if (t->standard) fflush(t->fp);
    else if (t->fp) fclose(t->fp);
    free(t->path);
    memset(t, 0, sizeof *t);
}

static void pad_out(int n)
{
    while (n-- > 0)
        putc_out(' ');
}

static int16_t rd16(const void *p) { int16_t v; memcpy(&v, p, 2); return v; }
static int32_t rd32(const void *p) { int32_t v; memcpy(&v, p, 4); return v; }

void PAS_$WRITE(int16_t fmt16, void *f, const void *v, int16_t width,
                int16_t digits, const void *names)
{
    unsigned fmt = (uint16_t)fmt16;
    int form = (fmt >> 6) & 3, size = (fmt >> 4) & 3, kind = fmt & 15;
    int w = form > 0 ? width : (int)(fmt >> 8);
    const uint8_t *b = v;
    char buf[128];
    out = file_out(f);
    switch (kind) {
    case 0: case 1: case 8: case 9: case 11: {
        long x;
        if (kind == 11) memcpy(&x, b, 8);   /* dpc's integer64 */
        else if (kind == 1) x = rd32(b);
        else if (kind == 9) x = (uint32_t)rd32(b);
        else if (size == 1) x = kind == 0 ? (long)(int8_t)b[0] : (long)b[0];
        else x = kind == 0 ? (long)rd16(b) : (long)(uint16_t)rd16(b);
        int n = snprintf(buf, sizeof buf, "%ld", x);
        pad_out(w - n);
        fputs(buf, out);
        break;
    }
    case 2:
        pad_out(w - 1);
        putc_out(b[0]);
        break;
    case 3: case 10: {
        int n = kind == 3 ? width : (uint16_t)rd16(b);
        const uint8_t *c = kind == 3 ? b : b + 2;
        int field = kind == 3 ? digits : width;
        if (form > 0) {
            if (field < 0) { while (n > 0 && c[n - 1] == ' ') n--; }
            else if (field > n) pad_out(field - n);
            else n = field;
        }
        fwrite(c, 1, n, out);
        break;
    }
    case 4: {
        const char *t = (int8_t)b[0] ? "TRUE" : "FALSE";
        pad_out(w - (int)strlen(t));
        fputs(t, out);
        break;
    }
    case 5: {
        uint32_t u = size == 3 ? (uint32_t)rd32(b) : size == 1 ? b[0] : (uint16_t)rd16(b);
        const uint8_t *p = (const uint8_t *)names + 2;
        for (uint32_t i = 0; i < u; i++) p += p[0] + 1;
        int n = p[0];
        pad_out(w - n);
        fwrite(p + 1, 1, n, out);
        break;
    }
    case 6: case 7: {
        /* A single or a double, with `:width:digits' (form 2); without
           digits, the m68k test runner's form is not modelled either. */
        double d;
        if (kind == 6) { float x; memcpy(&x, b, 4); d = x; }
        else memcpy(&d, b, 8);
        if (form != 2) {
            fprintf(stderr, "PAS_$WRITE: a real without digits is not supported\n");
            abort();
        }
        fprintf(out, "%*.*f", width, digits, d);
        break;
    }
    default:
        fprintf(stderr, "PAS_$WRITE: kind %d not supported\n", kind);
        abort();
    }
}

void PAS_$WRITELN(void *f)
{
    out = file_out(f);
    putc_out('\n');
}

/* `read`/`readln` from the standard input (ref "Read, Readln", p. 4-155;
   owner 2026-11-26), the heading of ../source lib/ftnlib/pasio.pas
   (`pas_$read(fmt; var f; var v; max; digits; in names)`): a char (a
   line end reads as a blank), an integer after blanks and line ends, a
   character array or varying string to the line's end (at most max, the
   array padded with blanks).  dpc passes only the arguments an item uses:
   the others are not read. */
void PAS_$READ(int16_t fmt16, void *f, void *v, int16_t max, int16_t digits,
               const void *names)
{
    unsigned fmt = (uint16_t)fmt16;
    int size = (fmt >> 4) & 3, kind = fmt & 15;
    uint8_t *b = v;
    int c;
    (void)f; (void)digits; (void)names;
    switch (kind) {
    case 0: case 1: case 8: case 9: case 11: {
        long x = 0;
        int neg = 0;
        do c = getchar(); while (c == ' ' || c == '\t' || c == '\n');
        if (c == '-' || c == '+') { neg = c == '-'; c = getchar(); }
        while (c >= '0' && c <= '9') { x = x * 10 + (c - '0'); c = getchar(); }
        if (c != EOF) ungetc(c, stdin);
        if (neg) x = -x;
        if (kind == 11) memcpy(b, &x, 8);
        else if (kind == 1 || kind == 9) { int32_t y = (int32_t)x; memcpy(b, &y, 4); }
        else if (size == 1) b[0] = (uint8_t)x;
        else { int16_t y = (int16_t)x; memcpy(b, &y, 2); }
        break;
    }
    case 2:
        c = getchar();
        if (c == '\n') { ungetc(c, stdin); c = ' '; }
        if (c == EOF) c = ' ';
        b[0] = (uint8_t)c;
        break;
    case 3: case 10: {
        int n = 0;
        uint8_t *d = kind == 3 ? b : b + 2;
        while (n < max && (c = getchar()) != EOF) {
            if (c == '\n') { ungetc(c, stdin); break; }
            d[n++] = (uint8_t)c;
        }
        if (kind == 3) memset(d + n, ' ', (size_t)(max - n));
        else { int16_t y = (int16_t)n; memcpy(b, &y, 2); }
        break;
    }
    default:
        fprintf(stderr, "PAS_$READ: kind %d not supported\n", kind);
        abort();
    }
}

void PAS_$READLN(void *f)
{
    int c;
    (void)f;
    while ((c = getchar()) != EOF && c != '\n')
        ;
}

/* `eof` and `eoln` ("Eof", p. 4-73; "Eoln", p. 4-75) of the standard input,
   which a program need not open; a Pascal boolean, 0 or 0xFF.  `eoln` at the
   end of the file is an error (p. 4-75).  Text files are only written here. */
static int next_of(const void *f, const char *name)
{
    int c;
    if (f != PAS_$INPUT) {
        fprintf(stderr, "%s: only of the standard input\n", name);
        abort();
    }
    c = getchar();
    if (c != EOF) ungetc(c, stdin);
    return c;
}

uint8_t PAS_$EOF(void *f)
{
    return next_of(f, "PAS_$EOF") == EOF ? 0xFF : 0;
}

uint8_t PAS_$EOLN(void *f)
{
    int c = next_of(f, "PAS_$EOLN");
    if (c == EOF) {
        fprintf(stderr, "PAS_$EOLN: read past the end of the file\n");
        abort();
    }
    return c == '\n' ? 0xFF : 0;
}

/* A non-local `goto` (ref "Goto", p. 4-97): `frame` the target routine's
   frame pointer, `label` the code address of its label, where the routine
   sets its stack pointer back from x29 (dpc-aarch64's emit.rs).  The
   frames between are left as they are; the target saved every
   callee-saved register at entry and restores them itself. */
__attribute__((naked)) void PAS_$NLG2(void *frame, void *label)
{
    __asm__ volatile("mov x29, x0\n\tbr x1\n");
}

void PAS_$NEW(void **p, int32_t size)
{
    *p = calloc(1, size > 0 ? (size_t)size : 1);
    if (!*p) {
        fprintf(stderr, "PAS_$NEW: out of memory\n");
        abort();
    }
}

void PAS_$DISPOSE(void **p, int32_t size)
{
    (void)size;
    free(*p);
    *p = NULL;
}

/* A varying string: its length (native byte order), then its characters
   (ref 3.11.2). */
struct vstring {
    uint16_t length;
    char body[];
};

void PAS_$CTOV(struct vstring *res, const char *c, uint16_t len)
{
    res->length = len;
    memcpy(res->body, c, len);
    res->body[len] = 0;
}

void PAS_$SUBSTR(struct vstring *res, const struct vstring *s, uint16_t start, uint16_t len)
{
    if (start == 0 || start + len - 1 > s->length) {
        fprintf(stderr, "PAS_$SUBSTR: %u characters from %u of a string of %u\n", len, start,
                s->length);
        abort();
    }
    res->length = len;
    memcpy(res->body, s->body + start - 1, len);
    res->body[len] = 0;
}

/* `ptoc' (ref p. 4-149): a null byte after the characters. */
void PAS_$PTOC(struct vstring *s)
{
    s->body[s->length] = 0;
}

/* `ctop' (ref p. 4-61): the length from the null byte ending them. */
void PAS_$CTOP(struct vstring *s)
{
    s->length = (uint16_t)strlen(s->body);
}

/* s1 rel s2, rel 0..5 for =, <>, <=, >=, <, >: by the lengths the strings
   have, the shorter as if padded with blanks (ref p. 4-207), characters
   unsigned; a Pascal boolean, 0 or 0xFF. */
uint8_t PAS_$STR_COMPARE(const struct vstring *s1, const struct vstring *s2, uint16_t rel)
{
    unsigned n1 = s1->length, n2 = s2->length, c1 = ' ', c2 = ' ';
    for (unsigned i = 0; i < (n1 > n2 ? n1 : n2) && c1 == c2; i++) {
        c1 = i < n1 ? (unsigned char)s1->body[i] : ' ';
        c2 = i < n2 ? (unsigned char)s2->body[i] : ' ';
    }
    int r = 0;
    switch (rel) {
    case 0: r = c1 == c2; break;
    case 1: r = c1 != c2; break;
    case 2: r = c1 <= c2; break;
    case 3: r = c1 >= c2; break;
    case 4: r = c1 < c2; break;
    case 5: r = c1 > c2; break;
    default:
        fprintf(stderr, "PAS_$STR_COMPARE: relation %u\n", rel);
        abort();
    }
    return r ? 0xFF : 0;
}

void PAS_$APPEND(uint16_t nargs, uint16_t maxlen, struct vstring *dst,
                 const struct vstring *s1, const struct vstring *s2, const struct vstring *s3,
                 const struct vstring *s4, const struct vstring *s5, const struct vstring *s6,
                 const struct vstring *s7, const struct vstring *s8, const struct vstring *s9)
{
    const struct vstring *s[9] = { s1, s2, s3, s4, s5, s6, s7, s8, s9 };
    unsigned len = dst->length;
    for (unsigned k = 2; k < nargs && k < 11; k++) {
        unsigned n = s[k - 2]->length;
        if (maxlen != 0 && len + n > maxlen) {
            fprintf(stderr, "PAS_$APPEND: %u characters to %u, more than %u\n", n, len, maxlen);
            abort();
        }
        memcpy(dst->body + len, s[k - 2]->body, n);
        len += n;
    }
    dst->length = (uint16_t)len;
    dst->body[len] = 0;
}

/* x ** y of integers, as Apollo's m$eis$lll (/lib/syslib 0x8540): a zero
 * base gives 0 even for y = 0; a negative y gives 0 unless x is 1 or -1;
 * the product is taken mod 2^32. */
int32_t M$EIS$LLL(int32_t x, int32_t y)
{
    uint32_t r = 1, b = (uint32_t)x, n = (uint32_t)y;
    if (x == 0)
        return 0;
    if (y < 0)
        return x == 1 ? 1 : x == -1 ? ((y & 1) ? -1 : 1) : 0;
    for (; n != 0; n >>= 1, b *= b)
        if (n & 1)
            r *= b;
    return (int32_t)r;
}
