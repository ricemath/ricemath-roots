/* Callback trampolines: a COBOL program takes all arguments by reference, the C callbacks of
 * ricemath_roots.h take x by value. Each context is RM-TRAMP-CTX (PROCEDURE-POINTER, user pointer). */
#include <string.h>

typedef void (*rmc_any_fn)(void);
typedef struct { rmc_any_fn entry; void *user; } rmc_ctx;

double rmc_fn(double x, void *c);
float rmc_fn_f32(float x, void *c);
void rmc_fn_d1(double x, void *c, double *v, double *d1);
void rmc_fn_d1_f32(float x, void *c, float *v, float *d1);
void rmc_fn_d2(double x, void *c, double *v, double *d1, double *d2);
void rmc_fn_d2_f32(float x, void *c, float *v, float *d1, float *d2);
void *rmc_addr_fn(void);
void *rmc_addr_fn_f32(void);
void *rmc_addr_fn_d1(void);
void *rmc_addr_fn_d1_f32(void);
void *rmc_addr_fn_d2(void);
void *rmc_addr_fn_d2_f32(void);
void *rmc_addr_chandr_det_f32(void);
void *rmc_addr_expand_det_f32(void);

double rmc_fn(double x, void *c) {
    const rmc_ctx *k = c; double v = 0.0;
    ((void (*)(double *, void *, double *))k->entry)(&x, k->user, &v); return v;
}
float rmc_fn_f32(float x, void *c) {
    const rmc_ctx *k = c; float v = 0.0f;
    ((void (*)(float *, void *, float *))k->entry)(&x, k->user, &v); return v;
}
void rmc_fn_d1(double x, void *c, double *v, double *d1) {
    const rmc_ctx *k = c;
    ((void (*)(double *, void *, double *, double *))k->entry)(&x, k->user, v, d1);
}
void rmc_fn_d1_f32(float x, void *c, float *v, float *d1) {
    const rmc_ctx *k = c;
    ((void (*)(float *, void *, float *, float *))k->entry)(&x, k->user, v, d1);
}
void rmc_fn_d2(double x, void *c, double *v, double *d1, double *d2) {
    const rmc_ctx *k = c;
    ((void (*)(double *, void *, double *, double *, double *))k->entry)(&x, k->user, v, d1, d2);
}
void rmc_fn_d2_f32(float x, void *c, float *v, float *d1, float *d2) {
    const rmc_ctx *k = c;
    ((void (*)(float *, void *, float *, float *, float *))k->entry)(&x, k->user, v, d1, d2);
}
/* COBOL gets each trampoline address with CALL ... RETURNING a POINTER. The copy through memcpy
 * avoids a function-pointer to object-pointer cast, which ISO C does not define. */
static void *rmc_addr_of(rmc_any_fn f) {
    void *p; memcpy(&p, &f, sizeof p); return p;
}
#define ADDR(N) void *rmc_addr_##N(void) { return rmc_addr_of((rmc_any_fn)rmc_##N); }
ADDR(fn) ADDR(fn_f32) ADDR(fn_d1) ADDR(fn_d1_f32) ADDR(fn_d2) ADDR(fn_d2_f32)
/* GnuCOBOL names have 31 characters at most: two long names are reached by address. */
extern void rm_roots_chandrupatla_detail_f32(void), rm_roots_expand_bracket_detail_f32(void);
void *rmc_addr_chandr_det_f32(void) { return rmc_addr_of(rm_roots_chandrupatla_detail_f32); }
void *rmc_addr_expand_det_f32(void) { return rmc_addr_of(rm_roots_expand_bracket_detail_f32); }
