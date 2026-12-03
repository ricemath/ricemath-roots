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
mxArray *rm_number(double value, mxClassID kind) {
    mxArray *result = mxCreateNumericMatrix(1, 1, kind, mxREAL);
    void *data = mxGetData(result);
    switch (kind) {
        case mxSINGLE_CLASS: *(float *)data = (float)value; break;
        case mxUINT32_CLASS: *(uint32_t *)data = (uint32_t)value; break;
        case mxINT32_CLASS: *(int32_t *)data = (int32_t)value; break;
        default: *(double *)data = value; break;
    }
    return result;
}
static void evaluate(rm_context *ctx, mxArray *x, int count, double *values) {
    mxArray *inputs[] = {ctx->handle, x};
    mxArray *outputs[3] = {NULL, NULL, NULL};
    int index;
    for (index = 0; index < count; ++index) { values[index] = NAN; }
    if (!ctx->failed) { ctx->failed = mexCallMATLAB(count, outputs, 2, inputs, "feval"); }
    for (index = 0; index < count; ++index) {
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
typedef T rm_value##S; \
T rm_callback##S(T x, void *ctx) { \
    double v[3]; evaluate(ctx, rm_number((double)x, K), 1, v); return (T)v[0]; } \
void rm_callback_d1##S(T x, void *ctx, rm_value##S *value, rm_value##S *d1) { \
    double v[3]; evaluate(ctx, rm_number((double)x, K), 2, v); \
    *value = (T)v[0]; *d1 = (T)v[1]; } \
void rm_callback_d2##S(T x, void *ctx, rm_value##S *value, rm_value##S *d1, rm_value##S *d2) { \
    double v[3]; evaluate(ctx, rm_number((double)x, K), 3, v); \
    *value = (T)v[0]; *d1 = (T)v[1]; *d2 = (T)v[2]; }
RM_CALLBACKS(, double, mxDOUBLE_CLASS)
RM_CALLBACKS(_f32, float, mxSINGLE_CLASS)
void mexFunction(int outputs, mxArray **out, int count, const mxArray **in) {
    char name[64]; const rm_entry *entry;
    rm_require(count >= 1 && mxIsChar(in[0]) &&
               mxGetString(in[0], name, sizeof(name)) == 0, "Expected command name");
    if (strcmp(name, "version") == 0) {
        rm_require(count == 1 && outputs == 1, "version takes no arguments");
        out[0] = mxCreateString(rm_roots_version()); return;
    }
    if (strcmp(name, "default_options") == 0) {
        rm_roots_options options; rm_roots_options_f32 single;
        char type[16];
        rm_require(count == 2 && outputs == 1 && mxIsChar(in[1]) &&
                   mxGetString(in[1], type, sizeof(type)) == 0, "Expected precision");
        rm_require(strcmp(type, "single") == 0 || strcmp(type, "double") == 0,
                   "Precision must be single or double");
        (void)rm_roots_options_default(&options); (void)rm_roots_options_default_f32(&single);
        out[0] = strcmp(type, "single") == 0 ? copy_rm_roots_options_f32(&single) :
                 copy_rm_roots_options(&options); return;
    }
    rm_require(count >= 4 && outputs == 3, "Solvers return status, result, detail");
    rm_require((mxIsSingle(in[2]) || mxIsDouble(in[2])) &&
               mxGetClassID(in[2]) == mxGetClassID(in[3]), "Ends must have the same float type");
    entry = mxIsSingle(in[2]) ? rm_table_f32 : rm_table;
    for (; entry->name != NULL; ++entry) {
        if (strcmp(name, entry->name) == 0) { entry->invoke(count, in, out); return; }
    }
    rm_require(0, "Unknown solver");
}
