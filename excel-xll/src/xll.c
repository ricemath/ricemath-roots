/* Excel add-in (XLL) over the static C library of capi/. 64-bit Windows only. */
#include <math.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

#include <windows.h>

#include "ricemath_roots.h"
#include "udf_list.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_MAX_COEF 64U
#define XLL_STR_MAX 255U
#define XLL_MAX_OPERS 24U
#define XLL_MAX_ROOTS 64U
#define XLL_MAX_CELLS 128U
#define XLL_MAX_PAIR_CELLS 128U
#define XLL_MAX_ITER 1000000.0
#define XLL_TWO_53 9007199254740992.0

static xll_callback12 g_callback = NULL;
static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 g_cells[XLL_MAX_CELLS];

/* ---- calls into Excel ---- */

static int excel12v(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers)
{
    if (g_callback == NULL) {
        return -1;
    }
    return g_callback(xlfn, count, opers, res);
}

static int load_callback(void)
{
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC proc = NULL;
    if (host != NULL) {
        proc = GetProcAddress(host, "MdCallBack12");
    }
    if (proc == NULL) {
        return 0;
    }
    memcpy((void *)&g_callback, (const void *)&proc, sizeof g_callback);
    return 1;
}

/* A Pascal string: the first code unit is the length. Text of 255 or more units is cut. */
static void set_string(XLOPER12 *op, XCHAR *buf, const char *text)
{
    size_t len = strlen(text);
    if (len > XLL_STR_MAX) {
        len = XLL_STR_MAX;
    }
    buf[0] = (XCHAR)len;
    for (size_t i = 0; i < len; i++) {
        buf[i + 1U] = (XCHAR)(unsigned char)text[i];
    }
    memset(op, 0, sizeof *op);
    op->xltype = xltypeStr;
    op->val.str = buf;
}

/* ---- registration ---- */

typedef struct string_slot {
    XCHAR text[XLL_STR_MAX + 2U];
} string_slot;

static void register_row(XLOPER12 *module, const char *proc, const char *type,
                         const char *name, const char *argtext, const char *help,
                         const char *arghelp, int nargs)
{
    static string_slot slots[XLL_MAX_OPERS];
    XLOPER12 ops[XLL_MAX_OPERS];
    XLOPER12 *ptrs[XLL_MAX_OPERS];
    XLOPER12 res;
    size_t count = 0;
    const char *texts[] = {proc, type, name, argtext};
    const size_t total = 10U + (size_t)nargs;
    if (total > XLL_MAX_OPERS) {
        return;
    }
    memset(ops, 0, sizeof ops);
    ptrs[count++] = module;
    for (size_t i = 0; i < 4U; i++) {
        set_string(&ops[count], slots[count].text, texts[i]);
        ptrs[count] = &ops[count];
        count++;
    }
    ops[count].xltype = xltypeNum;
    ops[count].val.num = 1.0;
    ptrs[count] = &ops[count];
    count++;
    set_string(&ops[count], slots[count].text, "ricemath roots");
    ptrs[count] = &ops[count];
    count++;
    for (size_t i = 0; i < 2U; i++) {
        ops[count].xltype = xltypeMissing;
        ptrs[count] = &ops[count];
        count++;
    }
    set_string(&ops[count], slots[count].text, help);
    ptrs[count] = &ops[count];
    count++;
    for (int i = 0; i < nargs; i++) {
        set_string(&ops[count], slots[count].text, arghelp);
        ptrs[count] = &ops[count];
        count++;
    }
    memset(&res, 0, sizeof res);
    (void)excel12v(xlfRegister, &res, (int)count, ptrs);
    XLOPER12 *free_ptr = &res;
    (void)excel12v(xlFree, NULL, 1, &free_ptr);
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT void xlAutoFree12(XLOPER12 *op);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);

XLL_EXPORT int xlAutoOpen(void)
{
    XLOPER12 module;
    XLOPER12 *module_ptr = &module;
    if (!load_callback()) {
        return 0;
    }
    memset(&module, 0, sizeof module);
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) {
        return 0;
    }
#define X(cfn, id, shape, help) \
    register_row(&module, "xll_" #cfn, XLL_TYPE_##shape, "ROOTS." #id, XLL_ARGTEXT_##shape, \
                 help, XLL_ARGHELP_##shape, XLL_NARGS_##shape);
    XLL_UDF_LIST(X)
#undef X
    (void)excel12v(xlFree, NULL, 1, &module_ptr);
    return 1;
}

XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}

/* No result of this XLL has xlbitDLLFree, so there is nothing to free. */
XLL_EXPORT void xlAutoFree12(XLOPER12 *op)
{
    (void)op;
}

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action)
{
    static _Thread_local XCHAR name_buf[XLL_STR_MAX + 2U];
    static _Thread_local XLOPER12 info;
    memset(&info, 0, sizeof info);
    info.xltype = xltypeErr;
    info.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1.0) {
        set_string(&info, name_buf, "ricemath roots");
    }
    return &info;
}

/* ---- results ---- */

static XLOPER12 *result_error(int32_t code)
{
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeErr;
    g_result.val.err = code;
    return &g_result;
}

static XLOPER12 *result_num(double value)
{
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeNum;
    g_result.val.num = value;
    return &g_result;
}

static XLOPER12 *result_bool(int32_t value)
{
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeBool;
    g_result.val.xbool = value;
    return &g_result;
}

/* A one-row array of numbers. No value (n is 0): #NUM!. No xlbitDLLFree: the cells are
 * thread local and stay valid until the next call of the same thread. */
static XLOPER12 *result_row(const double *values, size_t n)
{
    if (n == 0U || n > XLL_MAX_CELLS) {
        return result_error(xlerrNum);
    }
    memset(g_cells, 0, sizeof g_cells);
    for (size_t i = 0; i < n; i++) {
        g_cells[i].xltype = xltypeNum;
        g_cells[i].val.num = values[i];
    }
    memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = 1;
    g_result.val.array.columns = (int32_t)n;
    return &g_result;
}

/* Invalid input and no value: #NUM!; every other status: #VALUE!. */
static XLOPER12 *result_status(int32_t status)
{
    return result_error((status == 3 || status == 8) ? xlerrNum : xlerrValue);
}

/* ---- arguments ---- */

/* A cell value that holds a whole number of at most 2^53 in absolute value. */
static int cell_to_i64(const XLOPER12 *cell, int64_t *out, int32_t *err)
{
    double x;
    if ((cell->xltype & 0xFFFU) == xltypeNum) {
        x = cell->val.num;
    } else if ((cell->xltype & 0xFFFU) == xltypeInt) {
        x = (double)cell->val.w;
    } else {
        *err = xlerrValue;
        return 0;
    }
    if (!(fabs(x) <= XLL_TWO_53)) {
        *err = xlerrNum;
        return 0;
    }
    const int64_t whole = (int64_t)x;
    if ((double)whole != x) {
        *err = xlerrNum;
        return 0;
    }
    *out = whole;
    return 1;
}

/* A cell value as a double. */
static int cell_to_f64(const XLOPER12 *cell, double *out, int32_t *err)
{
    if ((cell->xltype & 0xFFFU) == xltypeNum) {
        *out = cell->val.num;
    } else if ((cell->xltype & 0xFFFU) == xltypeInt) {
        *out = (double)cell->val.w;
    } else {
        *err = xlerrValue;
        return 0;
    }
    return 1;
}

/* Reads an array into whole numbers (ints) or doubles (reals); at most max cells. */
static int array_read(const XLOPER12 *arr, int64_t *ints, double *reals, size_t max,
                      size_t *n, int32_t *err)
{
    if (arr->val.array.rows <= 0 || arr->val.array.columns <= 0 ||
        arr->val.array.lparray == NULL) {
        *err = xlerrValue;
        return 0;
    }
    const size_t count = (size_t)arr->val.array.rows * (size_t)arr->val.array.columns;
    if (count > max) {
        *err = xlerrNum;
        return 0;
    }
    for (size_t i = 0; i < count; i++) {
        const XLOPER12 *cell = &arr->val.array.lparray[i];
        const int ok = ints != NULL ? cell_to_i64(cell, &ints[i], err)
                                    : cell_to_f64(cell, &reals[i], err);
        if (!ok) {
            return 0;
        }
    }
    *n = count;
    return 1;
}

/* Reads a slice argument; a reference or a lone number is coerced to an array first. */
static int slice_read(XLOPER12 *arg, int64_t *ints, double *reals, size_t max, size_t *n,
                      int32_t *err)
{
    if (arg == NULL) {
        *err = xlerrValue;
        return 0;
    }
    if ((arg->xltype & 0xFFFU) == xltypeMulti) {
        return array_read(arg, ints, reals, max, n, err);
    }
    XLOPER12 want;
    XLOPER12 got;
    XLOPER12 *args[2] = {arg, &want};
    XLOPER12 *got_ptr = &got;
    memset(&want, 0, sizeof want);
    memset(&got, 0, sizeof got);
    want.xltype = xltypeInt;
    want.val.w = xltypeMulti;
    if (excel12v(xlCoerce, &got, 2, args) != xlretSuccess ||
        (got.xltype & 0xFFFU) != xltypeMulti) {
        (void)excel12v(xlFree, NULL, 1, &got_ptr);
        *err = xlerrValue;
        return 0;
    }
    const int ok = array_read(&got, ints, reals, max, n, err);
    (void)excel12v(xlFree, NULL, 1, &got_ptr);
    return ok;
}

static int slice_to_i64(XLOPER12 *arg, int64_t *dst, size_t *n, int32_t *err)
{
    return slice_read(arg, dst, NULL, XLL_MAX_COEF, n, err);
}

static int slice_to_f64(XLOPER12 *arg, double *dst, size_t max, size_t *n, int32_t *err)
{
    return slice_read(arg, NULL, dst, max, n, err);
}

/* A number argument of type B that must be a whole number of at most 2^53. */
static int number_to_i64(double x, int64_t *out, int32_t *err)
{
    XLOPER12 cell;
    memset(&cell, 0, sizeof cell);
    cell.xltype = xltypeNum;
    cell.val.num = x;
    return cell_to_i64(&cell, out, err);
}

/* ---- one helper for each shape ---- */

typedef int32_t (*fn_coef_i32)(const int64_t *, size_t, int32_t *, rm_roots_error *);
typedef int32_t (*fn_coef_u32)(const int64_t *, size_t, uint32_t *, rm_roots_error *);
typedef int32_t (*fn_rat_u32)(const int64_t *, size_t, const int64_t *, size_t, uint32_t *,
                              rm_roots_error *);
typedef int32_t (*fn_in_u32)(const int64_t *, size_t, int64_t, int64_t, int64_t, int64_t,
                             uint32_t *, rm_roots_error *);

static XLOPER12 *shape_coef_bool(fn_coef_i32 fn, XLOPER12 *a)
{
    int64_t c[XLL_MAX_COEF];
    size_t n = 0;
    int32_t err = xlerrValue;
    int32_t out = 0;
    if (!slice_to_i64(a, c, &n, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(c, n, &out, NULL);
    return status == 0 ? result_bool(out != 0 ? 1 : 0) : result_status(status);
}

static XLOPER12 *shape_coef_u32(fn_coef_u32 fn, XLOPER12 *a)
{
    int64_t c[XLL_MAX_COEF];
    size_t n = 0;
    int32_t err = xlerrValue;
    uint32_t out = 0;
    if (!slice_to_i64(a, c, &n, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(c, n, &out, NULL);
    return status == 0 ? result_num((double)out) : result_status(status);
}

static XLOPER12 *shape_rat_u32(fn_rat_u32 fn, XLOPER12 *a, XLOPER12 *b)
{
    int64_t num[XLL_MAX_COEF];
    int64_t den[XLL_MAX_COEF];
    size_t num_n = 0;
    size_t den_n = 0;
    int32_t err = xlerrValue;
    uint32_t out = 0;
    if (!slice_to_i64(a, num, &num_n, &err) || !slice_to_i64(b, den, &den_n, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(num, num_n, den, den_n, &out, NULL);
    return status == 0 ? result_num((double)out) : result_status(status);
}

static XLOPER12 *shape_in_u32(fn_in_u32 fn, XLOPER12 *a, const double bounds[4])
{
    int64_t c[XLL_MAX_COEF];
    int64_t v[4];
    size_t n = 0;
    int32_t err = xlerrValue;
    uint32_t out = 0;
    if (!slice_to_i64(a, c, &n, &err)) {
        return result_error(err);
    }
    for (size_t i = 0; i < 4U; i++) {
        if (!number_to_i64(bounds[i], &v[i], &err)) {
            return result_error(err);
        }
    }
    const int32_t status = fn(c, n, v[0], v[1], v[2], v[3], &out, NULL);
    return status == 0 ? result_num((double)out) : result_status(status);
}

/* A count argument of type B: a whole number from 1 to max. */
static int count_arg(double x, double max, size_t *out, int32_t *err)
{
    if (!(x >= 1.0 && x <= max) || x != floor(x)) {
        *err = xlerrNum;
        return 0;
    }
    *out = (size_t)x;
    return 1;
}

typedef int32_t (*fn_coef_f64)(const int64_t *, size_t, double *, rm_roots_error *);
typedef int32_t (*fn_inr_u32)(const int64_t *, size_t, const int64_t *, size_t, int64_t, int64_t,
                              int64_t, int64_t, uint32_t *, rm_roots_error *);
typedef int32_t (*fn_quad)(double, double, double, double *, double *, rm_roots_error *);
typedef int32_t (*fn_cubic)(double, double, double, double, double *, double *,
                            rm_roots_error *);
typedef int32_t (*fn_poly)(const double *, size_t, double *, double *, double *, size_t,
                           uint32_t, uint32_t *, rm_roots_error *);
typedef int32_t (*fn_poly_err)(const double *, size_t, const double *, const double *, double *,
                               rm_roots_error *);
typedef int32_t (*fn_isolate)(const int64_t *, size_t, double *, size_t, size_t *,
                              rm_roots_error *);
typedef int32_t (*fn_refine)(const int64_t *, size_t, const double *, size_t, double,
                             rm_roots_refined *, size_t, size_t *, rm_roots_error *);
typedef int32_t (*fn_roots)(const int64_t *, size_t, rm_roots_refined *, size_t, size_t *,
                            rm_roots_error *);

static XLOPER12 *shape_coef_f64(fn_coef_f64 fn, XLOPER12 *a)
{
    int64_t c[XLL_MAX_COEF];
    size_t n = 0;
    int32_t err = xlerrValue;
    double out = 0.0;
    if (!slice_to_i64(a, c, &n, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(c, n, &out, NULL);
    return status == 0 ? result_num(out) : result_status(status);
}

static XLOPER12 *shape_inr_u32(fn_inr_u32 fn, XLOPER12 *a, XLOPER12 *b, const double bounds[4])
{
    int64_t num[XLL_MAX_COEF];
    int64_t den[XLL_MAX_COEF];
    int64_t v[4];
    size_t num_n = 0;
    size_t den_n = 0;
    int32_t err = xlerrValue;
    uint32_t out = 0;
    if (!slice_to_i64(a, num, &num_n, &err) || !slice_to_i64(b, den, &den_n, &err)) {
        return result_error(err);
    }
    for (size_t i = 0; i < 4U; i++) {
        if (!number_to_i64(bounds[i], &v[i], &err)) {
            return result_error(err);
        }
    }
    const int32_t status = fn(num, num_n, den, den_n, v[0], v[1], v[2], v[3], &out, NULL);
    return status == 0 ? result_num((double)out) : result_status(status);
}

/* Real parts, then imaginary parts, as one row. */
static XLOPER12 *join_parts(const double *re, const double *im, size_t k)
{
    double row[XLL_MAX_CELLS] = {0.0};
    for (size_t i = 0; i < k; i++) {
        row[i] = re[i];
        row[k + i] = im[i];
    }
    return result_row(row, 2U * k);
}

static XLOPER12 *shape_quad(fn_quad fn, double a, double b, double c)
{
    double re[2] = {0.0, 0.0};
    double im[2] = {0.0, 0.0};
    const int32_t status = fn(a, b, c, re, im, NULL);
    return status == 0 ? join_parts(re, im, 2U) : result_status(status);
}

static XLOPER12 *shape_cubic(fn_cubic fn, double a, double b, double c, double d)
{
    double re[3] = {0.0, 0.0, 0.0};
    double im[3] = {0.0, 0.0, 0.0};
    const int32_t status = fn(a, b, c, d, re, im, NULL);
    return status == 0 ? join_parts(re, im, 3U) : result_status(status);
}

static XLOPER12 *shape_poly(fn_poly fn, XLOPER12 *a, double max_iter)
{
    double c[XLL_MAX_COEF];
    double re[XLL_MAX_COEF];
    double im[XLL_MAX_COEF];
    size_t n = 0;
    size_t iter = 0;
    int32_t err = xlerrValue;
    if (!slice_to_f64(a, c, XLL_MAX_COEF, &n, &err) || !count_arg(max_iter, XLL_MAX_ITER, &iter, &err)) {
        return result_error(err);
    }
    if (n < 2U) {
        return result_error(xlerrNum);
    }
    const size_t work_len = rm_roots_polynomial_work_len(n - 1U);
    double *work = calloc(work_len, sizeof *work);
    if (work == NULL) {
        return result_error(xlerrValue);
    }
    const int32_t status = fn(c, n, re, im, work, work_len, (uint32_t)iter, NULL, NULL);
    free(work);
    return status == 0 ? join_parts(re, im, n - 1U) : result_status(status);
}

static XLOPER12 *shape_poly_err(fn_poly_err fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c)
{
    double coef[XLL_MAX_COEF];
    double re[XLL_MAX_COEF];
    double im[XLL_MAX_COEF];
    double errors[XLL_MAX_COEF];
    size_t n = 0;
    size_t re_n = 0;
    size_t im_n = 0;
    int32_t err = xlerrValue;
    if (!slice_to_f64(a, coef, XLL_MAX_COEF, &n, &err) ||
        !slice_to_f64(b, re, XLL_MAX_COEF, &re_n, &err) ||
        !slice_to_f64(c, im, XLL_MAX_COEF, &im_n, &err)) {
        return result_error(err);
    }
    if (n < 2U || re_n != n - 1U || im_n != n - 1U) {
        return result_error(xlerrNum);
    }
    const int32_t status = fn(coef, n, re, im, errors, NULL);
    return status == 0 ? result_row(errors, n - 1U) : result_status(status);
}

static XLOPER12 *shape_isolate(fn_isolate fn, XLOPER12 *a, double cap_arg)
{
    int64_t c[XLL_MAX_COEF];
    double pairs[XLL_MAX_PAIR_CELLS];
    size_t n = 0;
    size_t cap = 0;
    size_t count = 0;
    int32_t err = xlerrValue;
    if (!slice_to_i64(a, c, &n, &err) || !count_arg(cap_arg, (double)XLL_MAX_ROOTS, &cap, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(c, n, pairs, cap, &count, NULL);
    return status == 0 ? result_row(pairs, 2U * count) : result_status(status);
}

/* Roots and widths as one row of pairs. */
static XLOPER12 *refined_row(const rm_roots_refined *r, size_t count)
{
    double row[XLL_MAX_PAIR_CELLS] = {0.0};
    if (count > XLL_MAX_ROOTS) {
        return result_error(xlerrValue);
    }
    for (size_t i = 0; i < count; i++) {
        row[2U * i] = r[i].root;
        row[(2U * i) + 1U] = r[i].width;
    }
    return result_row(row, 2U * count);
}

static XLOPER12 *shape_refine(fn_refine fn, XLOPER12 *a, XLOPER12 *b, double tol, double cap_arg)
{
    int64_t c[XLL_MAX_COEF];
    double pairs[XLL_MAX_PAIR_CELLS];
    rm_roots_refined out[XLL_MAX_ROOTS];
    size_t n = 0;
    size_t pair_n = 0;
    size_t cap = 0;
    size_t count = 0;
    int32_t err = xlerrValue;
    if (!slice_to_i64(a, c, &n, &err) || !slice_to_f64(b, pairs, XLL_MAX_PAIR_CELLS, &pair_n, &err) ||
        !count_arg(cap_arg, (double)XLL_MAX_ROOTS, &cap, &err)) {
        return result_error(err);
    }
    if (pair_n % 2U != 0U || cap < pair_n / 2U) {
        return result_error(xlerrNum);
    }
    const int32_t status = fn(c, n, pairs, pair_n / 2U, tol, out, cap, &count, NULL);
    return status == 0 ? refined_row(out, count) : result_status(status);
}

static XLOPER12 *shape_roots(fn_roots fn, XLOPER12 *a, double cap_arg)
{
    int64_t c[XLL_MAX_COEF];
    rm_roots_refined out[XLL_MAX_ROOTS];
    size_t n = 0;
    size_t cap = 0;
    size_t count = 0;
    int32_t err = xlerrValue;
    if (!slice_to_i64(a, c, &n, &err) || !count_arg(cap_arg, (double)XLL_MAX_ROOTS, &cap, &err)) {
        return result_error(err);
    }
    const int32_t status = fn(c, n, out, cap, &count, NULL);
    return status == 0 ? refined_row(out, count) : result_status(status);
}

/* ---- the UDFs ---- */

#define XLL_PARAMS_COEF_BOOL XLOPER12 *a
#define XLL_PARAMS_COEF_U32 XLOPER12 *a
#define XLL_PARAMS_RAT_U32 XLOPER12 *a, XLOPER12 *b
#define XLL_PARAMS_IN_U32 XLOPER12 *a, double an, double ad, double bn, double bd
#define XLL_PARAMS_COEF_F64 XLOPER12 *a
#define XLL_PARAMS_INR_U32 XLOPER12 *a, XLOPER12 *b, double an, double ad, double bn, double bd
#define XLL_PARAMS_QUAD double a, double b, double c
#define XLL_PARAMS_CUBIC double a, double b, double c, double d
#define XLL_PARAMS_POLY XLOPER12 *a, double m
#define XLL_PARAMS_POLY_ERR XLOPER12 *a, XLOPER12 *b, XLOPER12 *c
#define XLL_PARAMS_ISOLATE XLOPER12 *a, double m
#define XLL_PARAMS_REFINE XLOPER12 *a, XLOPER12 *b, double t, double m
#define XLL_PARAMS_ROOTS XLOPER12 *a, double m
#define XLL_CALL_COEF_F64(fn) shape_coef_f64(fn, a)
#define XLL_CALL_INR_U32(fn) shape_inr_u32(fn, a, b, (const double[4]){an, ad, bn, bd})
#define XLL_CALL_QUAD(fn) shape_quad(fn, a, b, c)
#define XLL_CALL_CUBIC(fn) shape_cubic(fn, a, b, c, d)
#define XLL_CALL_POLY(fn) shape_poly(fn, a, m)
#define XLL_CALL_POLY_ERR(fn) shape_poly_err(fn, a, b, c)
#define XLL_CALL_ISOLATE(fn) shape_isolate(fn, a, m)
#define XLL_CALL_REFINE(fn) shape_refine(fn, a, b, t, m)
#define XLL_CALL_ROOTS(fn) shape_roots(fn, a, m)
#define XLL_CALL_COEF_BOOL(fn) shape_coef_bool(fn, a)
#define XLL_CALL_COEF_U32(fn) shape_coef_u32(fn, a)
#define XLL_CALL_RAT_U32(fn) shape_rat_u32(fn, a, b)
#define XLL_CALL_IN_U32(fn) shape_in_u32(fn, a, (const double[4]){an, ad, bn, bd})

#define X(cfn, id, shape, help) \
    XLL_EXPORT XLOPER12 *xll_##cfn(XLL_PARAMS_##shape); \
    XLL_EXPORT XLOPER12 *xll_##cfn(XLL_PARAMS_##shape) \
    { \
        return XLL_CALL_##shape(rm_roots_##cfn); \
    }
XLL_UDF_LIST(X)
#undef X
