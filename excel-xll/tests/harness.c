/* Console harness for the XLL. It exports its own MdCallBack12 (the callback Excel
 * offers), loads the XLL, runs xlAutoOpen and calls the UDFs. 64-bit Windows only.
 * Usage: harness <xll> <fixture_results.tsv> <fixtures dir>  (the last two are for later parts). */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <windows.h>

#include "ricemath_roots.h"
#include "udf_list.h"
#include "xll_abi.h"

#define MAX_ROWS 32
#define MAX_TEXT 256

typedef struct reg_row {
    char proc[MAX_TEXT];
    char type[MAX_TEXT];
    char name[MAX_TEXT];
    int count;
} reg_row;

static reg_row g_rows[MAX_ROWS];
static int g_nrows = 0;
static int g_failures = 0;
static int g_checks = 0;

static void check(int ok, const char *what, const char *detail)
{
    g_checks++;
    if (!ok) {
        g_failures++;
        (void)printf("FAIL: %s (%s)\n", what, detail);
    }
}

static void pascal_to_text(const XLOPER12 *op, char *dst)
{
    size_t len = 0;
    if (op->xltype == xltypeStr && op->val.str != NULL) {
        len = (size_t)op->val.str[0];
        if (len >= MAX_TEXT) {
            len = MAX_TEXT - 1U;
        }
        for (size_t i = 0; i < len; i++) {
            dst[i] = (char)op->val.str[i + 1U];
        }
    }
    dst[len] = '\0';
}

/* Cells that xlCoerce answers for a reference argument. */
static const double g_ref_cells[3] = {6.0, -5.0, 1.0};

__declspec(dllexport) int MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res);

__declspec(dllexport) int MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res)
{
    if (xlfn == xlfRegister) {
        if (coper >= 10 && g_nrows < MAX_ROWS) {
            reg_row *row = &g_rows[g_nrows++];
            pascal_to_text(opers[1], row->proc);
            pascal_to_text(opers[2], row->type);
            pascal_to_text(opers[3], row->name);
            row->count = coper;
        }
        if (res != NULL) {
            memset(res, 0, sizeof *res);
            res->xltype = xltypeNum;
            res->val.num = (double)g_nrows;
        }
        return xlretSuccess;
    }
    if (xlfn == xlGetName && res != NULL) {
        static XCHAR name[] = {10, 'r', 'i', 'c', 'e', '.', 'x', 'l', 'l', '.', 'x'};
        memset(res, 0, sizeof *res);
        res->xltype = xltypeStr;
        res->val.str = name;
        return xlretSuccess;
    }
    if (xlfn == xlCoerce && res != NULL) {
        XLOPER12 *cells = calloc(3, sizeof *cells);
        if (cells == NULL) {
            return 1;
        }
        for (size_t i = 0; i < 3U; i++) {
            cells[i].xltype = xltypeNum;
            cells[i].val.num = g_ref_cells[i];
        }
        memset(res, 0, sizeof *res);
        res->xltype = xltypeMulti | xlbitXLFree;
        res->val.array.lparray = cells;
        res->val.array.rows = 1;
        res->val.array.columns = 3;
        return xlretSuccess;
    }
    if (xlfn == xlFree) {
        if (opers != NULL && coper == 1 && opers[0] != NULL &&
            (opers[0]->xltype & xlbitXLFree) != 0U &&
            (opers[0]->xltype & 0xFFFU) == xltypeMulti) {
            free(opers[0]->val.array.lparray);
            opers[0]->val.array.lparray = NULL;
        }
        return xlretSuccess;
    }
    return 1;
}

static void make_array(XLOPER12 *arr, XLOPER12 *cells, const double *values, int n)
{
    for (int i = 0; i < n; i++) {
        memset(&cells[i], 0, sizeof cells[i]);
        cells[i].xltype = xltypeNum;
        cells[i].val.num = values[i];
    }
    memset(arr, 0, sizeof *arr);
    arr->xltype = xltypeMulti;
    arr->val.array.lparray = cells;
    arr->val.array.rows = 1;
    arr->val.array.columns = n;
}

static void to_ints(const double *v, int n, int64_t *out)
{
    for (int i = 0; i < n; i++) {
        out[i] = (int64_t)v[i];
    }
}

typedef XLOPER12 *(*fn_a)(XLOPER12 *);
typedef XLOPER12 *(*fn_ab)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*fn_in)(XLOPER12 *, double, double, double, double);

static int is_err(const XLOPER12 *r, int32_t code)
{
    return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}

static int same_num(const XLOPER12 *r, uint32_t expect)
{
    return r != NULL && r->xltype == xltypeNum && r->val.num == (double)expect;
}

static FARPROC find(HMODULE xll, const char *name)
{
    FARPROC p = GetProcAddress(xll, name);
    check(p != NULL, "export found", name);
    return p;
}

static void run_udfs(HMODULE xll)
{
    const double good[3] = {6.0, -5.0, 1.0};
    const double dbl[3] = {1.0, 2.0, 1.0};
    const double bad[3] = {6.0, 1.5, 1.0};
    const double huge[2] = {9007199254740994.0, 1.0};
    const double den[3] = {1.0, 1.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    XLOPER12 dcells[3];
    XLOPER12 darr;
    XLOPER12 *r;
    int64_t c[3];
    int32_t flag = 0;
    uint32_t count = 0;
    fn_a f_hm = NULL;
    fn_a f_cr = NULL;
    fn_ab f_rat = NULL;
    fn_in f_in = NULL;
    FARPROC p;

    p = find(xll, "xll_has_multiple_root");
    if (p != NULL) { memcpy(&f_hm, &p, sizeof p); }
    p = find(xll, "xll_count_real_roots");
    if (p != NULL) { memcpy(&f_cr, &p, sizeof p); }
    p = find(xll, "xll_count_real_roots_rational");
    if (p != NULL) { memcpy(&f_rat, &p, sizeof p); }
    p = find(xll, "xll_count_real_roots_in");
    if (p != NULL) { memcpy(&f_in, &p, sizeof p); }
    if (f_hm == NULL || f_cr == NULL || f_rat == NULL || f_in == NULL) {
        return;
    }

    make_array(&arr, cells, good, 3);
    make_array(&darr, dcells, dbl, 3);

    to_ints(dbl, 3, c);
    check(rm_roots_has_multiple_root(c, 3, &flag, NULL) == 0, "C has_multiple_root", "status");
    r = f_hm(&darr);
    check(r->xltype == xltypeBool && r->val.xbool == (flag != 0 ? 1 : 0), "has_multiple_root valid", "bits");
    r = f_hm(&arr);
    check(r->xltype == xltypeBool && r->val.xbool == 0, "has_multiple_root simple roots", "bits");
    make_array(&arr, cells, bad, 3);
    check(is_err(f_hm(&arr), xlerrNum), "has_multiple_root invalid", "expect #NUM!");

    make_array(&arr, cells, good, 3);
    to_ints(good, 3, c);
    check(rm_roots_count_real_roots(c, 3, &count, NULL) == 0, "C count_real_roots", "status");
    check(same_num(f_cr(&arr), count), "count_real_roots valid", "bits");
    make_array(&arr, cells, huge, 2);
    check(is_err(f_cr(&arr), xlerrNum), "count_real_roots above 2^53", "expect #NUM!");
    cells[0].xltype = xltypeStr;
    make_array(&arr, cells, good, 3);
    cells[1].xltype = xltypeStr;
    check(is_err(f_cr(&arr), xlerrValue), "count_real_roots text cell", "expect #VALUE!");

    {
        XLOPER12 ref;
        memset(&ref, 0, sizeof ref);
        ref.xltype = xltypeSRef;
        check(same_num(f_cr(&ref), count), "count_real_roots through xlCoerce", "bits");
    }

    {
        int64_t d[3];
        XLOPER12 ncells[3];
        XLOPER12 narr;
        XLOPER12 qcells[3];
        XLOPER12 qarr;
        make_array(&narr, ncells, good, 3);
        make_array(&qarr, qcells, den, 3);
        to_ints(den, 3, d);
        check(rm_roots_count_real_roots_rational(c, 3, d, 3, &count, NULL) == 0, "C rational", "status");
        check(same_num(f_rat(&narr, &qarr), count), "count_real_roots_rational valid", "bits");
        qcells[0].val.num = 0.0;
        qcells[1].val.num = 0.0;
        qcells[2].val.num = 0.0;
        check(is_err(f_rat(&narr, &qarr), xlerrNum), "count_real_roots_rational zero denominators", "expect #NUM!");
    }

    make_array(&arr, cells, good, 3);
    check(rm_roots_count_real_roots_in(c, 3, 0, 1, 5, 2, &count, NULL) == 0, "C in", "status");
    check(same_num(f_in(&arr, 0.0, 1.0, 5.0, 2.0), count), "count_real_roots_in valid", "bits");
    check(is_err(f_in(&arr, 0.0, 0.0, 5.0, 2.0), xlerrNum), "count_real_roots_in zero denominator", "expect #NUM!");
    check(is_err(f_in(&arr, 0.5, 1.0, 5.0, 2.0), xlerrNum), "count_real_roots_in fractional bound", "expect #NUM!");
}

static void run_registration(HMODULE xll)
{
    int (*open_fn)(void) = NULL;
    FARPROC p = find(xll, "xlAutoOpen");
    int expected = 0;
    if (p == NULL) {
        return;
    }
    memcpy(&open_fn, &p, sizeof p);
    check(open_fn() == 1, "xlAutoOpen returns 1", "result");
#define X(cfn, id, shape, help) \
    do { \
        int found = 0; \
        for (int i = 0; i < g_nrows; i++) { \
            if (strcmp(g_rows[i].proc, "xll_" #cfn) == 0) { \
                found++; \
                check(strcmp(g_rows[i].type, XLL_TYPE_##shape) == 0, "type text", #cfn); \
                check(strcmp(g_rows[i].name, "ROOTS." #id) == 0, "Excel name", #cfn); \
                check(g_rows[i].count == 10 + XLL_NARGS_##shape, "argument count", #cfn); \
            } \
        } \
        check(found == 1, "row registered once", #cfn); \
        expected++; \
    } while (0);
    XLL_UDF_LIST(X)
#undef X
    check(g_nrows == expected, "no extra registration", "count");
}

int main(int argc, char **argv)
{
    wchar_t wide[MAX_PATH];
    HMODULE xll;
    if (argc < 2) {
        (void)fprintf(stderr, "usage: harness <xll> [fixture_results.tsv] [fixtures dir]\n");
        return 2;
    }
    if (MultiByteToWideChar(CP_ACP, 0, argv[1], -1, wide, MAX_PATH) == 0) {
        (void)fprintf(stderr, "bad path\n");
        return 2;
    }
    xll = LoadLibraryW(wide);
    if (xll == NULL) {
        (void)fprintf(stderr, "cannot load %s (error %lu)\n", argv[1], GetLastError());
        return 2;
    }
    run_registration(xll);
    run_udfs(xll);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
