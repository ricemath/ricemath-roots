#ifndef RICEMATH_MEX_CORE_H
#define RICEMATH_MEX_CORE_H
#include <mex.h>
#include <string.h>
#include <math.h>
#include "ricemath_roots.h"
typedef struct { mxArray *handle; int failed; } rm_context;
typedef struct {
    const char *name; const char *shape;
    void (*invoke)(int count, const mxArray **in, mxArray **out);
} rm_entry;
extern const rm_entry rm_table[], rm_table_f32[], rm_system_table[], rm_table_sturm[];
/* System callbacks: the vector x goes to the handle; the value vector comes back in out. */
typedef struct { mxArray *handle; mxArray *jacobian; int failed; uint32_t size; } rm_system_context;
int32_t rm_system_callback(const double *x, double *out, void *ctx);
int32_t rm_system_jacobian_callback(const double *x, double *out, void *ctx);
void rm_require(int condition, const char *message);
double rm_scalar(const mxArray *value);
uint32_t rm_integer(const mxArray *value);
mxArray *rm_number(double value, mxClassID kind);
int64_t rm_int64_scalar(const mxArray *value);
int64_t *rm_int64_array(const mxArray *value, size_t *length);
mxArray *rm_pairs(const double *first, const double *second, size_t rows);
mxArray *copy_rm_roots_options(const rm_roots_options *value);
mxArray *copy_rm_roots_options_f32(const rm_roots_options_f32 *value);
mxArray *copy_rm_roots_error(const rm_roots_error *value);
mxArray *copy_rm_roots_error_f32(const rm_roots_error_f32 *value);
mxArray *copy_rm_roots_system_options(const rm_roots_system_options *value);
mxArray *copy_rm_roots_system_options_f32(const rm_roots_system_options_f32 *value);
mxArray *copy_rm_roots_system_result(const rm_roots_system_result *value);
mxArray *copy_rm_roots_system_result_f32(const rm_roots_system_result_f32 *value);
#define RM_DECLARE(S, T) \
T rm_callback##S(T x, void *ctx); \
void rm_callback_d1##S(T x, void *ctx, T *value, T *d1); \
void rm_callback_d2##S(T x, void *ctx, T *value, T *d1, T *d2);
RM_DECLARE(, double)
RM_DECLARE(_f32, float)
#endif
