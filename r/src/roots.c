/* R bindings for the C library of capi/ (header capi/include/ricemath_roots.h).
 * Every call into R from a solver callback runs under R_ToplevelExec, so an R error never
 * unwinds through the library; the callback then returns NaN and the call reports it. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include "ricemath_roots.h"
typedef struct { SEXP fn; int failed; } cb_ctx;
typedef struct { cb_ctx *c; double x; int n; double out[3]; int ok; } call_args;
static void do_call(void *p)
{
    call_args *a = (call_args *)p;
    SEXP arg = PROTECT(Rf_ScalarReal(a->x));
    SEXP call = PROTECT(Rf_lang2(a->c->fn, arg));
    SEXP num = PROTECT(Rf_coerceVector(Rf_eval(call, R_GlobalEnv), REALSXP));
    if (XLENGTH(num) >= a->n) {
        for (int i = 0; i < a->n; i++) a->out[i] = REAL(num)[i];
        a->ok = 1;
    }
    UNPROTECT(3);
}
static void run_cb(void *ctx, double x, int n, double *out)
{
    cb_ctx *c = (cb_ctx *)ctx;
    call_args a = {c, x, n, {NAN, NAN, NAN}, 0};
    if (c->failed || !R_ToplevelExec(do_call, &a) || !a.ok) {
        c->failed = 1;
        a.out[0] = a.out[1] = a.out[2] = NAN;
    }
    for (int i = 0; i < n; i++) out[i] = a.out[i];
}
typedef int32_t (*b64)(rm_roots_fn, void *, double, double, const rm_roots_options *,
                       rm_roots_result *, rm_roots_error *);
typedef int32_t (*b32)(rm_roots_fn_f32, void *, float, float, const rm_roots_options_f32 *,
                       rm_roots_result_f32 *, rm_roots_error_f32 *);
#define ROW(n) {#n, rm_roots_##n##_detail, rm_roots_##n##_detail_f32}
static const struct { const char *name; b64 f64; b32 f32; } bracketed[] = {
    ROW(bisect), ROW(brent), ROW(toms748), ROW(chandrupatla), ROW(itp), ROW(ridders),
};
/* One solver body per precision. p = a, b, x0 (factor for kind 3); op = xtol, rtol, max_iter
 * (steps for kind 3). o gets 7 result numbers then 6 detail numbers. kind: 0 bracketed
 * (method k), 1 Newton, 2 Halley, 3 expand bracket. */
#define GEN(T, S, M) \
static T cb0##S(T x, void *c) { double v[1]; run_cb(c, x, 1, v); return (T)v[0]; } \
static void cb1##S(T x, void *c, T *v, T *d) \
{ double q[2]; run_cb(c, x, 2, q); *v = (T)q[0]; *d = (T)q[1]; } \
static void cb2##S(T x, void *c, T *v, T *d, T *w) \
{ double q[3]; run_cb(c, x, 3, q); *v = (T)q[0]; *d = (T)q[1]; *w = (T)q[2]; } \
static int solve##S(int kind, int k, cb_ctx *c, const double *p, const double *op, double *o, \
                    const char **why) \
{ \
    rm_roots_options##S opt = {(T)op[0], (T)op[1], (uint32_t)op[2]}; \
    rm_roots_result##S r; rm_roots_bracket##S br; rm_roots_error##S e; int st; \
    memset(&r, 0, sizeof r); memset(&br, 0, sizeof br); memset(&e, 0, sizeof e); \
    T a = (T)p[0], b = (T)p[1], x0 = (T)p[2]; \
    if (kind == 0) st = bracketed[k].M(cb0##S, c, a, b, &opt, &r, &e); \
    else if (kind == 1) st = rm_roots_newton_detail##S(cb1##S, c, a, b, x0, &opt, &r, &e); \
    else if (kind == 2) st = rm_roots_halley_detail##S(cb2##S, c, a, b, x0, &opt, &r, &e); \
    else st = rm_roots_expand_bracket_detail##S(cb0##S, c, a, b, x0, (uint32_t)op[0], &br, &e); \
    if (kind < 3 && (st == 0 || st == 4)) { \
        o[0] = r.root; o[1] = r.value; o[2] = r.lo; o[3] = r.hi; \
        o[4] = r.iterations; o[5] = r.evaluations; o[6] = r.stop; \
    } else if (kind == 3 && st == 0) { \
        o[0] = br.lo; o[1] = br.hi; o[2] = br.f_lo; o[3] = br.f_hi; o[4] = br.evaluations; \
    } \
    o[7] = e.x; o[8] = e.value; o[9] = e.lo; o[10] = e.hi; o[11] = e.f_lo; o[12] = e.f_hi; \
    *why = e.reason; \
    return st; \
}
GEN(double, , f64)
GEN(float, _f32, f32)
/* Returns list(status, numbers (13), reason, callback_failed). */
SEXP rm_r_solve(SEXP kind, SEXP k, SEXP f, SEXP p, SEXP opts, SEXP single)
{
    cb_ctx c = {f, 0};
    double o[13];
    const char *why = "";
    for (int i = 0; i < 13; i++) o[i] = NAN;
    int kd = Rf_asInteger(kind), m = Rf_asInteger(k);
    int st = Rf_asLogical(single) == 1 ? solve_f32(kd, m, &c, REAL(p), REAL(opts), o, &why)
                                       : solve(kd, m, &c, REAL(p), REAL(opts), o, &why);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
    SEXP num = PROTECT(Rf_allocVector(REALSXP, 13));
    memcpy(REAL(num), o, sizeof o);
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(st));
    SET_VECTOR_ELT(out, 1, num);
    SET_VECTOR_ELT(out, 2, Rf_mkString(why));
    SET_VECTOR_ELT(out, 3, Rf_ScalarLogical(c.failed));
    UNPROTECT(2);
    return out;
}
/* Polynomial functions. op: 0 quadratic, 1 cubic, 2 polynomial, 3 root errors. Buffers are
 * doubles in R and converted for the float library. No R call runs inside the library. */
#define POLY(T, S) \
static int poly##S(int op, const double *x, size_t cnt, double *re, double *im, double *out, \
                   uint32_t it, uint32_t *sw, char *why) \
{ \
    size_t n = cnt > 0 ? cnt - 1 : 0, m = op == 0 ? 2 : op == 1 ? 3 : n, wl = rm_roots_polynomial_work_len(n); \
    T *c = (T *)R_alloc(cnt + 1, sizeof(T)), *r = (T *)R_alloc(m + 1, sizeof(T)); \
    T *i = (T *)R_alloc(m + 1, sizeof(T)), *w = (T *)R_alloc(wl + 1, sizeof(T)); \
    T *e = (T *)R_alloc(m + 1, sizeof(T)); \
    rm_roots_error##S d; int st = 6; \
    memset(&d, 0, sizeof d); \
    for (size_t k = 0; k < cnt; k++) c[k] = (T)x[k]; \
    if (op == 3) for (size_t k = 0; k < n; k++) { r[k] = (T)re[k]; i[k] = (T)im[k]; } \
    if (op == 0) st = rm_roots_quadratic##S(c[2], c[1], c[0], r, i, &d); \
    else if (op == 1) st = rm_roots_cubic##S(c[3], c[2], c[1], c[0], r, i, &d); \
    else if (op == 2) st = rm_roots_polynomial##S(c, cnt, r, i, w, wl, it, sw, &d); \
    else st = rm_roots_polynomial_errors##S(c, cnt, r, i, e, &d); \
    if (st == 0 || st == 4) \
        for (size_t k = 0; k < m; k++) { \
            if (op == 3) out[k] = e[k]; else { re[k] = r[k]; im[k] = i[k]; } \
        } \
    strncpy(why, d.reason, 63); why[63] = 0; \
    return st; \
}
POLY(double, )
POLY(float, _f32)
/* Returns list(status, re, im or errors, reason, sweeps). The coefficient count is checked in R. */
SEXP rm_r_poly(SEXP op, SEXP coef, SEXP re, SEXP im, SEXP single, SEXP max_iter)
{
    int o = Rf_asInteger(op);
    size_t cnt = (size_t)XLENGTH(coef), n = cnt > 0 ? cnt - 1 : 0;
    size_t m = o == 0 ? 2 : o == 1 ? 3 : n;
    SEXP rr = PROTECT(Rf_allocVector(REALSXP, m)), ii = PROTECT(Rf_allocVector(REALSXP, m));
    SEXP out = PROTECT(Rf_allocVector(REALSXP, m)), res = PROTECT(Rf_allocVector(VECSXP, 5));
    char why[64];
    uint32_t sweeps = 0;
    for (size_t k = 0; k < m; k++) {
        REAL(rr)[k] = o == 3 ? REAL(re)[k] : NAN;
        REAL(ii)[k] = o == 3 ? REAL(im)[k] : NAN;
        REAL(out)[k] = NAN;
    }
    uint32_t it = (uint32_t)Rf_asInteger(max_iter);
    int st = Rf_asLogical(single) == 1
        ? poly_f32(o, REAL(coef), cnt, REAL(rr), REAL(ii), REAL(out), it, &sweeps, why)
        : poly(o, REAL(coef), cnt, REAL(rr), REAL(ii), REAL(out), it, &sweeps, why);
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(st));
    SET_VECTOR_ELT(res, 1, rr);
    SET_VECTOR_ELT(res, 2, o == 3 ? out : ii);
    SET_VECTOR_ELT(res, 3, Rf_mkString(why));
    SET_VECTOR_ELT(res, 4, Rf_ScalarInteger((int)sweeps));
    UNPROTECT(4);
    return res;
}
SEXP rm_r_poly_work_len(SEXP degree) { return Rf_ScalarReal((double)rm_roots_polynomial_work_len((size_t)Rf_asInteger(degree))); }
/* Options vector: c(xtol, rtol, max_iter). */
SEXP rm_r_options_default(SEXP single)
{
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 3));
    rm_roots_options o;
    rm_roots_options_f32 s;
    int one = Rf_asLogical(single) == 1;
    if ((one ? rm_roots_options_default_f32(&s) : rm_roots_options_default(&o)) != 0)
        Rf_error("options_default failed");
    REAL(out)[0] = one ? s.xtol : o.xtol;
    REAL(out)[1] = one ? s.rtol : o.rtol;
    REAL(out)[2] = one ? s.max_iter : o.max_iter;
    UNPROTECT(1);
    return out;
}
/* Systems of equations. The callback gets the n numbers of x and returns n numbers (or n*n for the
 * Jacobian). An R error, a wrong length or a non-finite refusal (NULL) returns 0, which the library
 * reports as a refused point; the R error never unwinds through the library. */
typedef struct { SEXP fn; SEXP jac; int n; int failed; int single; } sys_ctx;
typedef struct { sys_ctx *c; SEXP fn; const double *x; double *out; int len; int ok; } sys_call;
static void do_sys(void *p)
{
    sys_call *a = (sys_call *)p;
    SEXP arg = PROTECT(Rf_allocVector(REALSXP, a->c->n));
    memcpy(REAL(arg), a->x, sizeof(double) * (size_t)a->c->n);
    SEXP call = PROTECT(Rf_lang2(a->fn, arg));
    SEXP res = PROTECT(Rf_eval(call, R_GlobalEnv));
    if (res != R_NilValue) {
        SEXP num = PROTECT(Rf_coerceVector(res, REALSXP));
        if (XLENGTH(num) == a->len) {
            memcpy(a->out, REAL(num), sizeof(double) * (size_t)a->len);
            a->ok = 1;
        } else a->c->failed = 1;
        UNPROTECT(1);
    }
    UNPROTECT(3);
}
static int sys_run(sys_ctx *c, SEXP fn, const double *x, double *out, int len)
{
    sys_call a = {c, fn, x, out, len, 0};
    if (c->failed) return 0;
    if (!R_ToplevelExec(do_sys, &a)) { c->failed = 1; return 0; }
    return a.ok;
}
#define SYSGEN(T, S) \
static int sf##S(const T *x, T *out, void *v) \
{ sys_ctx *c = (sys_ctx *)v; double xs[50], os[50]; int ok; \
  for (int i = 0; i < c->n; i++) xs[i] = x[i]; \
  ok = sys_run(c, c->fn, xs, os, c->n); \
  if (ok) for (int i = 0; i < c->n; i++) out[i] = (T)os[i]; \
  return ok; } \
static int sj##S(const T *x, T *out, void *v) \
{ sys_ctx *c = (sys_ctx *)v; double xs[50], os[2500]; int ok; \
  for (int i = 0; i < c->n; i++) xs[i] = x[i]; \
  ok = sys_run(c, c->jac, xs, os, c->n * c->n); \
  if (ok) for (int i = 0; i < c->n * c->n; i++) out[i] = (T)os[i]; \
  return ok; } \
static int ssolve##S(sys_ctx *c, int n, const double *x0, const double *op, SEXP scale, SEXP step, \
                     double *o, const char **why) \
{ \
    T x[50], fx[50], sc[50], st[50]; T *work; \
    rm_roots_system_options##S opt; rm_roots_system_result##S r; rm_roots_error##S e; int status; \
    uint32_t wl = rm_roots_system_work_len((uint32_t)n); \
    work = (T *)R_alloc(wl ? wl : 1, sizeof(T)); \
    memset(&r, 0, sizeof r); memset(&e, 0, sizeof e); memset(fx, 0, sizeof fx); \
    for (int i = 0; i < n; i++) x[i] = (T)x0[i]; \
    opt.f_tol = (T)op[0]; opt.x_tol = (T)op[1]; opt.max_evals = (uint32_t)op[2]; \
    opt.scale = NULL; opt.step = NULL; \
    if (scale != R_NilValue && XLENGTH(scale) == n) { \
        for (int i = 0; i < n; i++) sc[i] = (T)REAL(scale)[i]; opt.scale = sc; } \
    if (step != R_NilValue && XLENGTH(step) == n) { \
        for (int i = 0; i < n; i++) st[i] = (T)REAL(step)[i]; opt.step = st; } \
    if (c->jac != R_NilValue) \
        status = rm_roots_solve_system_with_jacobian##S(sf##S, sj##S, c, (uint32_t)n, x, fx, &opt, \
                                                        work, wl, &r, &e); \
    else status = rm_roots_solve_system##S(sf##S, c, (uint32_t)n, x, fx, &opt, work, wl, &r, &e); \
    for (int i = 0; i < n; i++) { o[i] = x[i]; o[n + i] = fx[i]; } \
    o[2 * n] = r.residual; o[2 * n + 1] = r.condition; o[2 * n + 2] = r.iterations; \
    o[2 * n + 3] = r.evaluations; o[2 * n + 4] = r.jacobian_evaluations; o[2 * n + 5] = r.stop; \
    *why = e.reason; \
    return status; \
}
SYSGEN(double, )
SYSGEN(float, _f32)
/* Returns list(status, numbers (2n + 6), reason, callback_failed). */
SEXP rm_r_solve_system(SEXP f, SEXP jac, SEXP x0, SEXP opts, SEXP scale, SEXP step, SEXP single)
{
    int n = (int)XLENGTH(x0);
    sys_ctx c = {f, jac, n, 0, Rf_asLogical(single) == 1};
    const char *why = "";
    SEXP num = PROTECT(Rf_allocVector(REALSXP, 2 * (R_xlen_t)n + 6));
    int st;
    for (R_xlen_t i = 0; i < XLENGTH(num); i++) REAL(num)[i] = NAN;
    if (n < 1 || n > RM_ROOTS_MAX_UNKNOWNS) st = 3;
    else st = c.single ? ssolve_f32(&c, n, REAL(x0), REAL(opts), scale, step, REAL(num), &why)
                       : ssolve(&c, n, REAL(x0), REAL(opts), scale, step, REAL(num), &why);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(st));
    SET_VECTOR_ELT(out, 1, num);
    SET_VECTOR_ELT(out, 2, Rf_mkString(why));
    SET_VECTOR_ELT(out, 3, Rf_ScalarLogical(c.failed));
    UNPROTECT(2);
    return out;
}
/* Options vector: c(f_tol, x_tol, max_evals). */
SEXP rm_r_system_options_default(SEXP single)
{
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 3));
    rm_roots_system_options o;
    rm_roots_system_options_f32 s;
    int one = Rf_asLogical(single) == 1;
    if ((one ? rm_roots_system_options_default_f32(&s) : rm_roots_system_options_default(&o)) != 0)
        Rf_error("system_options_default failed");
    REAL(out)[0] = one ? s.f_tol : o.f_tol;
    REAL(out)[1] = one ? s.x_tol : o.x_tol;
    REAL(out)[2] = one ? s.max_evals : o.max_evals;
    UNPROTECT(1);
    return out;
}
SEXP rm_r_system_work_len(SEXP n) { return Rf_ScalarInteger((int)rm_roots_system_work_len((uint32_t)Rf_asInteger(n))); }
SEXP rm_r_status_name(SEXP status) { return Rf_mkString(rm_roots_status_name(Rf_asInteger(status))); }
SEXP rm_r_version(void) { return Rf_mkString(rm_roots_version()); }
static const R_CallMethodDef call_methods[] = {
    {"rm_r_options_default", (DL_FUNC)&rm_r_options_default, 1},
    {"rm_r_poly", (DL_FUNC)&rm_r_poly, 6},
    {"rm_r_poly_work_len", (DL_FUNC)&rm_r_poly_work_len, 1},
    {"rm_r_solve", (DL_FUNC)&rm_r_solve, 6},
    {"rm_r_solve_system", (DL_FUNC)&rm_r_solve_system, 7},
    {"rm_r_system_options_default", (DL_FUNC)&rm_r_system_options_default, 1},
    {"rm_r_system_work_len", (DL_FUNC)&rm_r_system_work_len, 1},
    {"rm_r_status_name", (DL_FUNC)&rm_r_status_name, 1},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0}
};
void R_init_ricemathroots(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
