/* Callback trampolines: a COBOL program takes all arguments by reference, the C callbacks of
 * ricemath_roots.h take x by value. Each context is RM-TRAMP-CTX (PROCEDURE-POINTER, user pointer). */
typedef struct { int (*entry)(); void *user; } rmc_ctx;

double rmc_fn(double x, void *c) {
    const rmc_ctx *k = c; double v = 0.0; k->entry(&x, k->user, &v); return v;
}
float rmc_fn_f32(float x, void *c) {
    const rmc_ctx *k = c; float v = 0.0f; k->entry(&x, k->user, &v); return v;
}
void rmc_fn_d1(double x, void *c, double *v, double *d1) {
    const rmc_ctx *k = c; k->entry(&x, k->user, v, d1);
}
void rmc_fn_d1_f32(float x, void *c, float *v, float *d1) {
    const rmc_ctx *k = c; k->entry(&x, k->user, v, d1);
}
void rmc_fn_d2(double x, void *c, double *v, double *d1, double *d2) {
    const rmc_ctx *k = c; k->entry(&x, k->user, v, d1, d2);
}
void rmc_fn_d2_f32(float x, void *c, float *v, float *d1, float *d2) {
    const rmc_ctx *k = c; k->entry(&x, k->user, v, d1, d2);
}
/* COBOL gets each trampoline address with CALL ... RETURNING a POINTER. */
#define ADDR(N) void *rmc_addr_##N(void) { return (void *)N; }
ADDR(rmc_fn) ADDR(rmc_fn_f32) ADDR(rmc_fn_d1) ADDR(rmc_fn_d1_f32) ADDR(rmc_fn_d2) ADDR(rmc_fn_d2_f32)
/* GnuCOBOL names have 31 characters at most: two long names are reached by address. */
extern void rm_roots_chandrupatla_detail_f32(void), rm_roots_expand_bracket_detail_f32(void);
void *rmc_addr_chandr_det_f32(void) { return (void *)rm_roots_chandrupatla_detail_f32; }
void *rmc_addr_expand_det_f32(void) { return (void *)rm_roots_expand_bracket_detail_f32; }
