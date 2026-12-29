/* Console harness for the XLL. It exports its own MdCallBack12 (the callback Excel
 * offers), loads the XLL, runs xlAutoOpen and calls the UDFs. 64-bit Windows only.
 * Usage: harness <xll> <fixture_results.tsv> <fixtures dir>  (the last two are for later parts). */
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

/* Stores the export `name` in the function pointer that dst points to. */
static int find(HMODULE xll, const char *name, void *dst)
{
    FARPROC p = GetProcAddress(xll, name);
    check(p != NULL, "export found", name);
    if (p != NULL) {
        memcpy(dst, (const void *)&p, sizeof p);
    }
    return p != NULL;
}

typedef struct udf_set {
    fn_a has_multiple;
    fn_a count;
    fn_ab rational;
    fn_in in_range;
} udf_set;

static void test_has_multiple(fn_a fn)
{
    const double good[3] = {6.0, -5.0, 1.0};
    const double dbl[3] = {1.0, 2.0, 1.0};
    const double bad[3] = {6.0, 1.5, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    int64_t c[3];
    int32_t flag = 0;
    const XLOPER12 *r;
    to_ints(dbl, 3, c);
    check(rm_roots_has_multiple_root(c, 3, &flag, NULL) == 0, "C has_multiple_root", "status");
    make_array(&arr, cells, dbl, 3);
    r = fn(&arr);
    check(r->xltype == xltypeBool && r->val.xbool == (flag != 0 ? 1 : 0), "has_multiple_root valid", "bits");
    make_array(&arr, cells, good, 3);
    r = fn(&arr);
    check(r->xltype == xltypeBool && r->val.xbool == 0, "has_multiple_root simple roots", "bits");
    make_array(&arr, cells, bad, 3);
    check(is_err(fn(&arr), xlerrNum), "has_multiple_root invalid", "expect #NUM!");
}

static void test_count(fn_a fn)
{
    const double good[3] = {6.0, -5.0, 1.0};
    const double huge[2] = {9007199254740994.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    XLOPER12 ref;
    int64_t c[3];
    uint32_t count = 0;
    make_array(&arr, cells, good, 3);
    to_ints(good, 3, c);
    check(rm_roots_count_real_roots(c, 3, &count, NULL) == 0, "C count_real_roots", "status");
    check(same_num(fn(&arr), count), "count_real_roots valid", "bits");
    make_array(&arr, cells, huge, 2);
    check(is_err(fn(&arr), xlerrNum), "count_real_roots above 2^53", "expect #NUM!");
    make_array(&arr, cells, good, 3);
    arr.val.array.lparray[1].xltype = xltypeStr;
    check(is_err(fn(&arr), xlerrValue), "count_real_roots text cell", "expect #VALUE!");
    memset(&ref, 0, sizeof ref);
    ref.xltype = xltypeSRef;
    check(same_num(fn(&ref), count), "count_real_roots through xlCoerce", "bits");
}

static void test_rational(fn_ab fn)
{
    const double good[3] = {6.0, -5.0, 1.0};
    const double den[3] = {1.0, 1.0, 1.0};
    int64_t c[3];
    int64_t d[3];
    XLOPER12 ncells[3];
    XLOPER12 narr;
    XLOPER12 qcells[3];
    XLOPER12 qarr;
    uint32_t count = 0;
    make_array(&narr, ncells, good, 3);
    make_array(&qarr, qcells, den, 3);
    to_ints(good, 3, c);
    to_ints(den, 3, d);
    check(rm_roots_count_real_roots_rational(c, 3, d, 3, &count, NULL) == 0, "C rational", "status");
    check(same_num(fn(&narr, &qarr), count), "count_real_roots_rational valid", "bits");
    for (size_t i = 0; i < 3U; i++) {
        qcells[i].val.num = 0.0;
    }
    check(is_err(fn(&narr, &qarr), xlerrNum), "count_real_roots_rational zero denominators", "expect #NUM!");
}

static void test_in(fn_in fn)
{
    const double good[3] = {6.0, -5.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    int64_t c[3];
    uint32_t count = 0;
    make_array(&arr, cells, good, 3);
    to_ints(good, 3, c);
    check(rm_roots_count_real_roots_in(c, 3, 0, 1, 5, 2, &count, NULL) == 0, "C in", "status");
    check(same_num(fn(&arr, 0.0, 1.0, 5.0, 2.0), count), "count_real_roots_in valid", "bits");
    check(is_err(fn(&arr, 0.0, 0.0, 5.0, 2.0), xlerrNum), "count_real_roots_in zero denominator", "expect #NUM!");
    check(is_err(fn(&arr, 0.5, 1.0, 5.0, 2.0), xlerrNum), "count_real_roots_in fractional bound", "expect #NUM!");
}

/* ---- the other UDFs: each gives the C bits for one valid input ---- */

typedef XLOPER12 *(*fn_inr)(XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_quad)(double, double, double);
typedef XLOPER12 *(*fn_cubic)(double, double, double, double);
typedef XLOPER12 *(*fn_slice_b)(XLOPER12 *, double);
typedef XLOPER12 *(*fn_poly_err)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*fn_refine)(XLOPER12 *, XLOPER12 *, double, double);

static uint64_t bits_of(double x)
{
    uint64_t bits;
    (void)memcpy(&bits, &x, sizeof bits);
    return bits;
}

/* The result is a one-row array with the same bits as want. */
static int row_matches(const XLOPER12 *r, const double *want, size_t n)
{
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 ||
        (size_t)r->val.array.columns != n) {
        return 0;
    }
    for (size_t i = 0; i < n; i++) {
        const XLOPER12 *cell = &r->val.array.lparray[i];
        if (cell->xltype != xltypeNum || bits_of(cell->val.num) != bits_of(want[i])) {
            return 0;
        }
    }
    return 1;
}

static int num_bits(const XLOPER12 *r, double want)
{
    return r != NULL && r->xltype == xltypeNum && bits_of(r->val.num) == bits_of(want);
}

static void test_counts(HMODULE xll)
{
    const double good[3] = {6.0, -5.0, 1.0};
    const double den[3] = {1.0, 1.0, 1.0};
    const double mixed[3] = {-1.0, 0.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    XLOPER12 dcells[3];
    XLOPER12 darr;
    int64_t c[3];
    int64_t d[3];
    uint32_t want = 0;
    fn_a pos = NULL;
    fn_a neg = NULL;
    fn_a changes = NULL;
    fn_a bound = NULL;
    fn_inr inr = NULL;
    if (!(find(xll, "xll_count_positive_roots", (void *)&pos) &
          find(xll, "xll_count_negative_roots", (void *)&neg) &
          find(xll, "xll_sign_changes", (void *)&changes) &
          find(xll, "xll_root_bound", (void *)&bound) &
          find(xll, "xll_count_real_roots_in_rational", (void *)&inr))) {
        return;
    }
    make_array(&arr, cells, mixed, 3);
    to_ints(mixed, 3, c);
    check(rm_roots_count_positive_roots(c, 3, &want, NULL) == 0, "C positive", "status");
    check(same_num(pos(&arr), want), "count_positive_roots valid", "bits");
    check(rm_roots_count_negative_roots(c, 3, &want, NULL) == 0, "C negative", "status");
    check(same_num(neg(&arr), want), "count_negative_roots valid", "bits");
    check(rm_roots_sign_changes(c, 3, &want, NULL) == 0, "C sign_changes", "status");
    check(same_num(changes(&arr), want), "sign_changes valid", "bits");
    {
        double b = 0.0;
        check(rm_roots_root_bound(c, 3, &b, NULL) == 0, "C root_bound", "status");
        check(num_bits(bound(&arr), b), "root_bound valid", "bits");
    }
    make_array(&arr, cells, good, 3);
    make_array(&darr, dcells, den, 3);
    to_ints(good, 3, c);
    to_ints(den, 3, d);
    check(rm_roots_count_real_roots_in_rational(c, 3, d, 3, 0, 1, 5, 2, &want, NULL) == 0,
          "C in_rational", "status");
    {
        const fn_inr fn = inr;
        check(same_num(fn(&arr, &darr, 0.0, 1.0, 5.0, 2.0), want),
              "count_real_roots_in_rational valid", "bits");
        check(is_err(fn(&arr, &darr, 0.0, 0.0, 5.0, 2.0), xlerrNum),
              "count_real_roots_in_rational zero denominator", "expect #NUM!");
    }
}

static void test_closed_form(HMODULE xll)
{
    fn_quad quad = NULL;
    fn_cubic cubic = NULL;
    double re[3] = {0.0, 0.0, 0.0};
    double im[3] = {0.0, 0.0, 0.0};
    double row[6] = {0.0};
    if (!(find(xll, "xll_quadratic", (void *)&quad) & find(xll, "xll_cubic", (void *)&cubic))) {
        return;
    }
    check(rm_roots_quadratic(1.0, -3.0, 2.0, re, im, NULL) == 0, "C quadratic", "status");
    row[0] = re[0];
    row[1] = re[1];
    row[2] = im[0];
    row[3] = im[1];
    check(row_matches(quad(1.0, -3.0, 2.0), row, 4), "quadratic valid", "bits");
    check(is_err(quad(0.0, 0.0, 0.0), xlerrNum), "quadratic all zero", "expect #NUM!");
    check(rm_roots_cubic(1.0, -6.0, 11.0, -6.0, re, im, NULL) == 0, "C cubic", "status");
    for (size_t i = 0; i < 3U; i++) {
        row[i] = re[i];
        row[3U + i] = im[i];
    }
    check(row_matches(cubic(1.0, -6.0, 11.0, -6.0), row, 6), "cubic valid", "bits");
    check(is_err(cubic(0.0, 0.0, 0.0, 0.0), xlerrNum), "cubic all zero", "expect #NUM!");
}

static void test_polynomial(HMODULE xll)
{
    const double coef[3] = {6.0, -5.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    XLOPER12 rcells[2];
    XLOPER12 rarr;
    XLOPER12 icells[2];
    XLOPER12 iarr;
    fn_slice_b poly = NULL;
    fn_poly_err poly_err = NULL;
    double re[2] = {0.0, 0.0};
    double im[2] = {0.0, 0.0};
    double work[64];
    double errors[2] = {0.0, 0.0};
    double row[4] = {0.0};
    if (!(find(xll, "xll_polynomial", (void *)&poly) &
          find(xll, "xll_polynomial_errors", (void *)&poly_err))) {
        return;
    }
    check(rm_roots_polynomial_work_len(2) <= 64U, "work length", "fits");
    check(rm_roots_polynomial(coef, 3, re, im, work, rm_roots_polynomial_work_len(2), 100, NULL,
                              NULL) == 0, "C polynomial", "status");
    make_array(&arr, cells, coef, 3);
    row[0] = re[0];
    row[1] = re[1];
    row[2] = im[0];
    row[3] = im[1];
    check(row_matches(poly(&arr, 100.0), row, 4), "polynomial valid", "bits");
    check(is_err(poly(&arr, 0.0), xlerrNum), "polynomial max_iter 0", "expect #NUM!");
    check(rm_roots_polynomial_errors(coef, 3, re, im, errors, NULL) == 0, "C errors", "status");
    make_array(&rarr, rcells, re, 2);
    make_array(&iarr, icells, im, 2);
    check(row_matches(poly_err(&arr, &rarr, &iarr), errors, 2), "polynomial_errors valid", "bits");
    check(is_err(poly_err(&arr, &rarr, &arr), xlerrNum), "polynomial_errors wrong length", "expect #NUM!");
}

static void test_real_roots(HMODULE xll)
{
    const double coef[3] = {6.0, -5.0, 1.0};
    XLOPER12 cells[3];
    XLOPER12 arr;
    XLOPER12 pcells[8];
    XLOPER12 parr;
    fn_slice_b isolate = NULL;
    fn_slice_b roots = NULL;
    fn_refine refine = NULL;
    int64_t c[3];
    double pairs[8];
    rm_roots_refined out[4];
    double row[8] = {0.0};
    size_t count = 0;
    if (!(find(xll, "xll_isolate_real_roots", (void *)&isolate) &
          find(xll, "xll_refine_real_roots", (void *)&refine) &
          find(xll, "xll_real_roots", (void *)&roots))) {
        return;
    }
    make_array(&arr, cells, coef, 3);
    to_ints(coef, 3, c);
    check(rm_roots_isolate_real_roots(c, 3, pairs, 4, &count, NULL) == 0, "C isolate", "status");
    check(count > 0U && count <= 4U, "C isolate count", "range");
    check(row_matches(isolate(&arr, 4.0), pairs, 2U * count), "isolate_real_roots valid", "bits");
    check(is_err(isolate(&arr, 0.0), xlerrNum), "isolate_real_roots capacity 0", "expect #NUM!");
    make_array(&parr, pcells, pairs, (int)(2U * count));
    check(rm_roots_refine_real_roots(c, 3, pairs, count, 1e-12, out, 4, &count, NULL) == 0,
          "C refine", "status");
    for (size_t i = 0; i < count && i < 4U; i++) {
        row[2U * i] = out[i].root;
        row[(2U * i) + 1U] = out[i].width;
    }
    check(row_matches(refine(&arr, &parr, 1e-12, 4.0), row, 2U * count), "refine_real_roots valid", "bits");
    check(rm_roots_real_roots(c, 3, out, 4, &count, NULL) == 0, "C real_roots", "status");
    for (size_t i = 0; i < count && i < 4U; i++) {
        row[2U * i] = out[i].root;
        row[(2U * i) + 1U] = out[i].width;
    }
    check(row_matches(roots(&arr, 4.0), row, 2U * count), "real_roots valid", "bits");
    check(is_err(roots(&arr, 100.0), xlerrNum), "real_roots capacity too large", "expect #NUM!");
}

static void run_udfs(HMODULE xll)
{
    udf_set set = {NULL, NULL, NULL, NULL};
    const int found = find(xll, "xll_has_multiple_root", (void *)&set.has_multiple) &
                      find(xll, "xll_count_real_roots", (void *)&set.count) &
                      find(xll, "xll_count_real_roots_rational", (void *)&set.rational) &
                      find(xll, "xll_count_real_roots_in", (void *)&set.in_range);
    if (found == 0) {
        return;
    }
    test_has_multiple(set.has_multiple);
    test_count(set.count);
    test_rational(set.rational);
    test_in(set.in_range);
    test_counts(xll);
    test_closed_form(xll);
    test_polynomial(xll);
    test_real_roots(xll);
}

static void check_row(const char *proc, const char *type, const char *name, int nargs)
{
    int found = 0;
    for (int i = 0; i < g_nrows; i++) {
        if (strcmp(g_rows[i].proc, proc) == 0) {
            found++;
            check(strcmp(g_rows[i].type, type) == 0, "type text", proc);
            check(strcmp(g_rows[i].name, name) == 0, "Excel name", proc);
            check(g_rows[i].count == 10 + nargs, "argument count", proc);
        }
    }
    check(found == 1, "row registered once", proc);
}

/* Every C export of the header that is in scope (no callback, no f32 form, no system
 * solver). A name here without a UDF row fails and is named. */
static const char *const g_in_scope[] = {
    "has_multiple_root", "count_real_roots", "count_real_roots_rational",
    "count_real_roots_in", "count_real_roots_in_rational", "count_positive_roots",
    "count_negative_roots", "sign_changes", "root_bound", "quadratic", "cubic", "polynomial",
    "polynomial_errors", "isolate_real_roots", "refine_real_roots", "real_roots"};

static void check_in_scope(void)
{
    for (size_t i = 0; i < sizeof g_in_scope / sizeof g_in_scope[0]; i++) {
        char proc[MAX_TEXT];
        int found = 0;
        (void)snprintf(proc, sizeof proc, "xll_%s", g_in_scope[i]);
        for (int r = 0; r < g_nrows; r++) {
            found |= strcmp(g_rows[r].proc, proc) == 0;
        }
        check(found != 0, "C export has a UDF row", g_in_scope[i]);
    }
}

static void run_registration(HMODULE xll)
{
    int (*open_fn)(void) = NULL;
    int expected = 0;
    if (!find(xll, "xlAutoOpen", (void *)&open_fn)) {
        return;
    }
    check(open_fn() == 1, "xlAutoOpen returns 1", "result");
#define X(cfn, id, shape, help) \
    check_row("xll_" #cfn, XLL_TYPE_##shape, "ROOTS." #id, XLL_NARGS_##shape); \
    expected++;
    XLL_UDF_LIST(X)
#undef X
    check(g_nrows == expected, "no extra registration", "count");
    check_in_scope();
}

#include "replay.c" /* NOLINT(bugprone-suspicious-include) */

int xll_check_docs(HMODULE xll, const char *const *names, size_t count);

static void run_docs(HMODULE xll)
{
    const char *names[MAX_ROWS] = {NULL};
    for (int i = 0; i < g_nrows; i++) {
        names[i] = g_rows[i].name;
    }
    check(xll_check_docs(xll, names, (size_t)g_nrows), "XLL document", "registered names and example");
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
    run_docs(xll);
    if (argc < 3) {
        check(0, "results file given", "the second argument is the results file");
    } else {
        run_replay(xll, argv[2]);
    }
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
