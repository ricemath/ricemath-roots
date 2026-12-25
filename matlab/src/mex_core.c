#include "mex_core.h"
#include <math.h>
#include <string.h>
void rm_require(int condition, const char *message) {
    if (!condition) { mexErrMsgIdAndTxt("ricemath:roots:invalid_input", "%s", message); }
}
double rm_scalar(const mxArray *value) {
    rm_require(mxIsNumeric(value) && !mxIsComplex(value) && !mxIsSparse(value) &&
               mxGetNumberOfElements(value) == 1, "Expected real numeric scalar");
    return mxGetScalar(value);
}
uint32_t rm_integer(const mxArray *value) {
    double number = rm_scalar(value);
    rm_require(isfinite(number) && number >= 0 && number <= UINT32_MAX &&
               floor(number) == number, "Expected uint32 count");
    return (uint32_t)number;
}
int64_t rm_int64_scalar(const mxArray *value) {
    double number = rm_scalar(value);
    rm_require(isfinite(number) && floor(number) == number && fabs(number) < 9.2e18,
               "Expected an integer");
    return (int64_t)number;
}
int64_t *rm_int64_array(const mxArray *value, size_t *length) {
    size_t n = mxGetNumberOfElements(value);
    int64_t *result;
    rm_require((mxIsDouble(value) || mxIsInt64(value)) && !mxIsComplex(value) &&
               !mxIsSparse(value) && (n == 0 || mxGetM(value) == 1 || mxGetN(value) == 1),
               "Expected a real double or int64 vector");
    result = (int64_t *)mxMalloc((n + 1) * sizeof(int64_t));
    for (size_t index = 0; index < n; ++index) {
        if (mxIsInt64(value)) {
            result[index] = ((const int64_t *)mxGetData(value))[index];
        } else {
            double number = mxGetPr(value)[index];
            rm_require(isfinite(number) && floor(number) == number && fabs(number) < 9.2e18,
                       "Coefficients must be integers");
            result[index] = (int64_t)number;
        }
    }
    *length = n;
    return result;
}
mxArray *rm_pairs(const double *first, const double *second, size_t rows) {
    mxArray *result = mxCreateDoubleMatrix((mwSize)rows, 2, mxREAL);
    double *data = mxGetPr(result);
    for (size_t index = 0; index < rows; ++index) {
        data[index] = first[index];
        data[index + rows] = second[index];
    }
    return result;
}
static void evaluate(rm_context *ctx, mxArray *x, int count, double *values) {
    mxArray *outputs[3] = {NULL, NULL, NULL};
    for (int index = 0; index < count; ++index) { values[index] = NAN; }
    if (!ctx->failed) {
        mxArray *inputs[] = {ctx->handle, x};
        ctx->failed = mexCallMATLAB(count, outputs, 2, inputs, "feval");
    }
    for (int index = 0; index < count; ++index) {
        if (outputs[index] != NULL) {
            if (mxIsNumeric(outputs[index]) && !mxIsComplex(outputs[index]) &&
                mxGetNumberOfElements(outputs[index]) == 1) {
                values[index] = mxGetScalar(outputs[index]);
            } else { ctx->failed = 1; }
            mxDestroyArray(outputs[index]);
        }
    }
    mxDestroyArray(x);
}
#define RM_CALLBACKS(S, T, K) \
T rm_callback##S(T x, void *ctx) { \
    double v[3]; evaluate(ctx, rm_number((double)(x), (K)), 1, v); return (T)v[0]; } \
void rm_callback_d1##S(T x, void *ctx, T (*value), T (*d1)) { \
    double v[3]; evaluate(ctx, rm_number((double)(x), (K)), 2, v); \
    *(value) = (T)v[0]; *(d1) = (T)v[1]; } \
void rm_callback_d2##S(T x, void *ctx, T (*value), T (*d1), T (*d2)) { \
    double v[3]; evaluate(ctx, rm_number((double)(x), (K)), 3, v); \
    *(value) = (T)v[0]; *(d1) = (T)v[1]; *(d2) = (T)v[2]; }
RM_CALLBACKS(, double, mxDOUBLE_CLASS)
RM_CALLBACKS(_f32, float, mxSINGLE_CLASS)
/* Polynomial commands. In: command, then real full numbers of one float class. Out: status, two
 * vectors, sweeps, detail. No MATLAB call happens inside the library, so nothing unwinds through it. */
static const void *in_data(const mxArray *value, mxClassID kind, size_t *count) {
    rm_require(mxIsClass(value, kind == mxSINGLE_CLASS ? "single" : "double") &&
               !mxIsComplex(value) && !mxIsSparse(value),
               "Expected real full float input of one class");
    *count = mxGetNumberOfElements(value);
    return mxGetData(value);
}
static const void *in_scalar(const mxArray *value, mxClassID kind) {
    size_t count = 0;
    const void *data = in_data(value, kind, &count);
    rm_require(count == 1, "Expected scalar");
    return data;
}
static void *new_vec(mxArray **slot, size_t count, mxClassID kind) {
    *slot = mxCreateNumericMatrix(1, (mwSize)count, kind, mxREAL);
    return mxGetData(*slot);
}
static void finish(mxArray **out, int32_t status, uint32_t sweeps) {
    out[0] = mxCreateString(rm_roots_status_name(status));
    out[3] = rm_number((double)sweeps, mxDOUBLE_CLASS);
}
#define RM_POLY(S, T, K) \
static void poly_quadratic##S(int count, const mxArray **in, mxArray **out) { \
    rm_roots_error##S detail = {0}; \
    rm_require(count == 4, "Wrong polynomial argument count"); \
    finish(out, rm_roots_quadratic##S(*(const T *)in_scalar(in[1], (K)), \
        *(const T *)in_scalar(in[2], (K)), *(const T *)in_scalar(in[3], (K)), \
        (T *)new_vec(&out[1], 2, (K)), (T *)new_vec(&out[2], 2, (K)), &detail), 0); \
    out[4] = copy_rm_roots_error##S(&detail); \
} \
static void poly_cubic##S(int count, const mxArray **in, mxArray **out) { \
    rm_roots_error##S detail = {0}; \
    rm_require(count == 5, "Wrong polynomial argument count"); \
    finish(out, rm_roots_cubic##S(*(const T *)in_scalar(in[1], (K)), \
        *(const T *)in_scalar(in[2], (K)), *(const T *)in_scalar(in[3], (K)), \
        *(const T *)in_scalar(in[4], (K)), (T *)new_vec(&out[1], 3, (K)), \
        (T *)new_vec(&out[2], 3, (K)), &detail), 0); \
    out[4] = copy_rm_roots_error##S(&detail); \
} \
static void poly_roots##S(int count, const mxArray **in, mxArray **out) { \
    rm_roots_error##S detail = {0}; \
    size_t total = 0; uint32_t sweeps = 0; int32_t status; \
    const void *coefficients = in_data(in[1], (K), &total); \
    rm_require(count == 3 && total >= 1, "Wrong polynomial argument count"); \
    size_t length = rm_roots_polynomial_work_len(total - 1); \
    void *work = mxCalloc(length + 1, sizeof(T)); \
    status = rm_roots_polynomial##S((const T *)coefficients, total, \
        (T *)new_vec(&out[1], total - 1, (K)), (T *)new_vec(&out[2], total - 1, (K)), \
        (T *)work, length, rm_integer(in[2]), &sweeps, &detail); \
    mxFree(work); \
    finish(out, status, sweeps); \
    out[4] = copy_rm_roots_error##S(&detail); \
} \
static void poly_errors##S(int count, const mxArray **in, mxArray **out) { \
    rm_roots_error##S detail = {0}; \
    size_t total = 0; size_t roots = 0; size_t other = 0; \
    const void *coefficients = in_data(in[1], (K), &total); \
    rm_require(count == 4 && total >= 1, "Wrong polynomial argument count"); \
    const void *re = in_data(in[2], (K), &roots); \
    const void *im = in_data(in[3], (K), &other); \
    rm_require(roots == total - 1 && other == roots, "Expected one real and one imaginary part for each root"); \
    finish(out, rm_roots_polynomial_errors##S((const T *)coefficients, total, (const T *)re, \
        (const T *)im, (T *)new_vec(&out[1], roots, (K)), &detail), 0); \
    (void)new_vec(&out[2], 0, (K)); \
    out[4] = copy_rm_roots_error##S(&detail); \
}
RM_POLY(, double, mxDOUBLE_CLASS)
RM_POLY(_f32, float, mxSINGLE_CLASS)
static const rm_entry poly_table[] = {
    {"poly_quadratic", "poly", poly_quadratic}, {"poly_cubic", "poly", poly_cubic},
    {"poly_roots", "poly", poly_roots}, {"poly_errors", "poly", poly_errors},
    {NULL, NULL, NULL}
};
static const rm_entry poly_table_f32[] = {
    {"poly_quadratic", "poly", poly_quadratic_f32}, {"poly_cubic", "poly", poly_cubic_f32},
    {"poly_roots", "poly", poly_roots_f32}, {"poly_errors", "poly", poly_errors_f32},
    {NULL, NULL, NULL}
};
/* Runs a polynomial command; returns 0 when the name is not one. */
static int poly_command(const char *name, int nrhs, int nlhs, const mxArray **in, mxArray **out) {
    if (strcmp(name, "poly_work_len") == 0) {
        rm_require(nrhs == 2 && nlhs == 1, "poly_work_len takes the degree");
        out[0] = rm_number((double)rm_roots_polynomial_work_len(rm_integer(in[1])), mxDOUBLE_CLASS);
        return 1;
    }
    if (strncmp(name, "poly_", 5) != 0) { return 0; }
    rm_require(nrhs >= 2 && nlhs == 5, "Polynomial commands return five outputs");
    for (const rm_entry *entry = mxIsSingle(in[1]) ? poly_table_f32 : poly_table;
         entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) { entry->invoke(nrhs, in, out); return 1; }
    }
    rm_require(0, "Unknown polynomial command");
    return 1;
}
void mexFunction(int nlhs, mxArray **plhs, int nrhs, const mxArray **prhs) {
    char name[64]; const rm_entry *entry;
    rm_require(nrhs >= 1 && mxIsChar(prhs[0]) &&
               mxGetString(prhs[0], name, sizeof(name)) == 0, "Expected command name");
    if (strcmp(name, "version") == 0) {
        rm_require(nrhs == 1 && nlhs == 1, "version takes no arguments");
        plhs[0] = mxCreateString(rm_roots_version()); return;
    }
    if (strcmp(name, "default_options") == 0) {
        rm_roots_options options; rm_roots_options_f32 single; char type[16];
        rm_require(nrhs == 2 && nlhs == 1 && mxIsChar(prhs[1]) &&
                   mxGetString(prhs[1], type, sizeof(type)) == 0, "Expected precision");
        rm_require(strcmp(type, "single") == 0 || strcmp(type, "double") == 0,
                   "Precision must be single or double");
        (void)rm_roots_options_default(&options); (void)rm_roots_options_default_f32(&single);
        plhs[0] = strcmp(type, "single") == 0 ? copy_rm_roots_options_f32(&single) :
                 copy_rm_roots_options(&options); return;
    }
<<<<<<< HEAD
    for (entry = rm_table_sturm; entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) {
            rm_require(nlhs == 3, "Counts return status, value, detail");
            entry->invoke(nrhs, prhs, plhs); return;
        }
    }
=======
    if (poly_command(name, nrhs, nlhs, prhs, plhs)) { return; }
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
    rm_require(nrhs >= 4 && nlhs == 3, "Solvers return status, result, detail");
    rm_require((mxIsSingle(prhs[2]) || mxIsDouble(prhs[2])) &&
               mxGetClassID(prhs[2]) == mxGetClassID(prhs[3]), "Ends must have the same float type");
    entry = mxIsSingle(prhs[2]) ? rm_table_f32 : rm_table;
    for (; entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) { entry->invoke(nrhs, prhs, plhs); return; }
    }
    rm_require(0, "Unknown solver");
}
