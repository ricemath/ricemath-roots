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
static const mxArray *rm_float_input(const mxArray *value, mxClassID kind) {
    rm_require(mxIsClass(value, kind == mxSINGLE_CLASS ? "single" : "double") &&
               !mxIsComplex(value) && !mxIsSparse(value), "Expected real full float input of one class");
    return value;
}
/* Polynomial commands. In: command, then real numbers of one float class. Out: status, two
 * vectors, sweeps, detail. No MATLAB call happens inside the library, so nothing unwinds through it. */
#define RM_POLY(S, T, K) \
static void poly##S(const char *name, int count, const mxArray **in, mxArray **out) { \
    rm_roots_error##S detail; int32_t status = 6; uint32_t sweeps = 0; size_t n = 0, m = 0; \
    const T *c = NULL, *re = NULL, *im = NULL; T *r1 = NULL, *r2 = NULL; \
    memset(&detail, 0, sizeof detail); \
    for (int k = 1; k < count; ++k) { \
        if (k == 2 && strcmp(name, "poly_roots") == 0) { (void)rm_scalar(in[k]); } \
        else { (void)rm_float_input(in[k], (K)); } \
    } \
    if (strcmp(name, "poly_quadratic") == 0 || strcmp(name, "poly_cubic") == 0) { \
        int cubic = strcmp(name, "poly_cubic") == 0; \
        rm_require(count == (cubic ? 5 : 4), "Wrong polynomial argument count"); \
        for (int k = 1; k < count; ++k) { rm_require(mxGetNumberOfElements(in[k]) == 1, "Expected scalar"); } \
        m = cubic ? 3 : 2; \
        out[1] = mxCreateNumericMatrix(1, (mwSize)m, (K), mxREAL); out[2] = mxCreateNumericMatrix(1, (mwSize)m, (K), mxREAL); \
        r1 = (T *)mxGetData(out[1]); r2 = (T *)mxGetData(out[2]); \
        c = (const T *)mxGetData(in[1]); \
        status = cubic ? rm_roots_cubic##S(c[0], *(const T *)mxGetData(in[2]), *(const T *)mxGetData(in[3]), \
                                          *(const T *)mxGetData(in[4]), r1, r2, &detail) \
                       : rm_roots_quadratic##S(c[0], *(const T *)mxGetData(in[2]), *(const T *)mxGetData(in[3]), r1, r2, &detail); \
    } else { \
        rm_require(count >= 2 && mxGetNumberOfElements(in[1]) >= 1, "Expected coefficient vector"); \
        n = mxGetNumberOfElements(in[1]) - 1; m = n; c = (const T *)mxGetData(in[1]); \
        if (strcmp(name, "poly_errors") == 0) { \
            rm_require(count == 4 && mxGetNumberOfElements(in[2]) == n && mxGetNumberOfElements(in[3]) == n, \
                       "Expected one real and one imaginary part for each root"); \
            re = (const T *)mxGetData(in[2]); im = (const T *)mxGetData(in[3]); \
            out[1] = mxCreateNumericMatrix(1, (mwSize)n, (K), mxREAL); out[2] = mxCreateNumericMatrix(1, 0, (K), mxREAL); \
            status = rm_roots_polynomial_errors##S(c, n + 1, re, im, (T *)mxGetData(out[1]), &detail); \
        } else { \
            size_t wl = rm_roots_polynomial_work_len(n); T *work; \
            rm_require(count == 3, "Wrong polynomial argument count"); \
            out[1] = mxCreateNumericMatrix(1, (mwSize)n, (K), mxREAL); out[2] = mxCreateNumericMatrix(1, (mwSize)n, (K), mxREAL); \
            work = (T *)mxCalloc(wl + 1, sizeof(T)); \
            status = rm_roots_polynomial##S(c, n + 1, (T *)mxGetData(out[1]), (T *)mxGetData(out[2]), work, wl, \
                                            rm_integer(in[2]), &sweeps, &detail); \
            mxFree(work); \
        } \
    } \
    out[0] = mxCreateString(rm_roots_status_name(status)); \
    out[3] = rm_number((double)sweeps, mxDOUBLE_CLASS); \
    out[4] = copy_rm_roots_error##S(&detail); \
}
RM_POLY(, double, mxDOUBLE_CLASS)
RM_POLY(_f32, float, mxSINGLE_CLASS)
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
    if (strcmp(name, "poly_work_len") == 0) {
        rm_require(nrhs == 2 && nlhs == 1, "poly_work_len takes the degree");
        plhs[0] = rm_number((double)rm_roots_polynomial_work_len(rm_integer(prhs[1])), mxDOUBLE_CLASS); return;
    }
    if (strncmp(name, "poly_", 5) == 0) {
        rm_require(nrhs >= 2 && nlhs == 5, "Polynomial commands return five outputs");
        if (mxIsSingle(prhs[1])) { poly_f32(name, nrhs, prhs, plhs); } else { poly(name, nrhs, prhs, plhs); }
        return;
    }
    rm_require(nrhs >= 4 && nlhs == 3, "Solvers return status, result, detail");
    rm_require((mxIsSingle(prhs[2]) || mxIsDouble(prhs[2])) &&
               mxGetClassID(prhs[2]) == mxGetClassID(prhs[3]), "Ends must have the same float type");
    entry = mxIsSingle(prhs[2]) ? rm_table_f32 : rm_table;
    for (; entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) { entry->invoke(nrhs, prhs, plhs); return; }
    }
    rm_require(0, "Unknown solver");
}
