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
    for (entry = rm_table_sturm; entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) {
            rm_require(nlhs == 3, "Counts return status, value, detail");
            entry->invoke(nrhs, prhs, plhs); return;
        }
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
