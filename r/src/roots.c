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
    SEXP res = PROTECT(Rf_eval(call, R_GlobalEnv));
    SEXP num = PROTECT(Rf_coerceVector(res, REALSXP));
    if (XLENGTH(num) >= a->n) {
        for (int i = 0; i < a->n; i++) a->out[i] = REAL(num)[i];
        a->ok = 1;
    }
    UNPROTECT(4);
}

static void run_cb(cb_ctx *c, double x, int n, double *out)
{
    call_args a;
    a.c = c; a.x = x; a.n = n; a.ok = 0;
    for (int i = 0; i < 3; i++) a.out[i] = NAN;
    if (c->failed || !R_ToplevelExec(do_call, &a) || !a.ok) {
        c->failed = 1;
        for (int i = 0; i < n; i++) out[i] = NAN;
        return;
    }
    for (int i = 0; i < n; i++) out[i] = a.out[i];
}

static double cb_f64(double x, void *ctx)
{
    double v[1];
    run_cb((cb_ctx *)ctx, x, 1, v);
    return v[0];
}
static float cb_f32(float x, void *ctx)
{
    double v[1];
    run_cb((cb_ctx *)ctx, (double)x, 1, v);
    return (float)v[0];
}
static void cb_d1_f64(double x, void *ctx, double *v, double *d1)
{
    double o[2];
    run_cb((cb_ctx *)ctx, x, 2, o);
    *v = o[0]; *d1 = o[1];
}
static void cb_d1_f32(float x, void *ctx, float *v, float *d1)
{
    double o[2];
    run_cb((cb_ctx *)ctx, (double)x, 2, o);
    *v = (float)o[0]; *d1 = (float)o[1];
}
static void cb_d2_f64(double x, void *ctx, double *v, double *d1, double *d2)
{
    double o[3];
    run_cb((cb_ctx *)ctx, x, 3, o);
    *v = o[0]; *d1 = o[1]; *d2 = o[2];
}
static void cb_d2_f32(float x, void *ctx, float *v, float *d1, float *d2)
{
    double o[3];
    run_cb((cb_ctx *)ctx, (double)x, 3, o);
    *v = (float)o[0]; *d1 = (float)o[1]; *d2 = (float)o[2];
}

typedef int32_t (*b64)(rm_roots_fn, void *, double, double, const rm_roots_options *,
                       rm_roots_result *, rm_roots_error *);
typedef int32_t (*b32)(rm_roots_fn_f32, void *, float, float, const rm_roots_options_f32 *,
                       rm_roots_result_f32 *, rm_roots_error_f32 *);
static const struct { const char *name; b64 f64; b32 f32; } bracketed[] = {
    {"bisect", rm_roots_bisect_detail, rm_roots_bisect_detail_f32},
    {"brent", rm_roots_brent_detail, rm_roots_brent_detail_f32},
    {"toms748", rm_roots_toms748_detail, rm_roots_toms748_detail_f32},
    {"chandrupatla", rm_roots_chandrupatla_detail, rm_roots_chandrupatla_detail_f32},
    {"itp", rm_roots_itp_detail, rm_roots_itp_detail_f32},
    {"ridders", rm_roots_ridders_detail, rm_roots_ridders_detail_f32},
};

/* Result: list(status, result = c(root, value, lo, hi, iterations, evaluations, stop),
 * detail = c(x, value, lo, hi, f_lo, f_hi), reason, callback_failed). */
static SEXP pack(int status, const double *res, const double *det, const char *reason, int failed)
{
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 5));
    const char *names[] = {"status", "result", "detail", "reason", "callback_failed"};
    for (int i = 0; i < 5; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    Rf_setAttrib(out, R_NamesSymbol, nm);
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(status));
    SEXP r = PROTECT(Rf_allocVector(REALSXP, 7));
    for (int i = 0; i < 7; i++) REAL(r)[i] = res[i];
    SET_VECTOR_ELT(out, 1, r);
    SEXP d = PROTECT(Rf_allocVector(REALSXP, 6));
    for (int i = 0; i < 6; i++) REAL(d)[i] = det[i];
    SET_VECTOR_ELT(out, 2, d);
    SET_VECTOR_ELT(out, 3, Rf_mkString(reason));
    SET_VECTOR_ELT(out, 4, Rf_ScalarLogical(failed));
    UNPROTECT(4);
    return out;
}

static void result_f64(const rm_roots_result *r, double *o)
{
    o[0] = r->root; o[1] = r->value; o[2] = r->lo; o[3] = r->hi;
    o[4] = r->iterations; o[5] = r->evaluations; o[6] = r->stop;
}
static void result_f32(const rm_roots_result_f32 *r, double *o)
{
    o[0] = r->root; o[1] = r->value; o[2] = r->lo; o[3] = r->hi;
    o[4] = r->iterations; o[5] = r->evaluations; o[6] = r->stop;
}
static void detail_f64(const rm_roots_error *e, double *o)
{
    o[0] = e->x; o[1] = e->value; o[2] = e->lo; o[3] = e->hi; o[4] = e->f_lo; o[5] = e->f_hi;
}
static void detail_f32(const rm_roots_error_f32 *e, double *o)
{
    o[0] = e->x; o[1] = e->value; o[2] = e->lo; o[3] = e->hi; o[4] = e->f_lo; o[5] = e->f_hi;
}

/* Options vector: c(xtol, rtol, max_iter). */
SEXP rm_r_options_default(SEXP single)
{
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 3));
    if (Rf_asLogical(single) == 1) {
        rm_roots_options_f32 o;
        if (rm_roots_options_default_f32(&o) != 0) Rf_error("options_default_f32 failed");
        REAL(out)[0] = o.xtol; REAL(out)[1] = o.rtol; REAL(out)[2] = o.max_iter;
    } else {
        rm_roots_options o;
        if (rm_roots_options_default(&o) != 0) Rf_error("options_default failed");
        REAL(out)[0] = o.xtol; REAL(out)[1] = o.rtol; REAL(out)[2] = o.max_iter;
    }
    UNPROTECT(1);
    return out;
}

static int method_index(SEXP method)
{
    const char *m = CHAR(STRING_ELT(method, 0));
    for (size_t i = 0; i < sizeof bracketed / sizeof bracketed[0]; i++)
        if (strcmp(m, bracketed[i].name) == 0) return (int)i;
    Rf_error("unknown method");
    return -1;
}

SEXP rm_r_bracketed(SEXP method, SEXP f, SEXP a, SEXP b, SEXP opts, SEXP single)
{
    cb_ctx c = {f, 0};
    int k = method_index(method), st;
    double res[7], det[6];
    for (int i = 0; i < 7; i++) res[i] = NAN;
    for (int i = 0; i < 6; i++) det[i] = NAN;
    const double *op = REAL(opts);
    if (Rf_asLogical(single) == 1) {
        rm_roots_options_f32 o = {(float)op[0], (float)op[1], (uint32_t)op[2]};
        rm_roots_result_f32 r; rm_roots_error_f32 e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        st = bracketed[k].f32(cb_f32, &c, (float)Rf_asReal(a), (float)Rf_asReal(b), &o, &r, &e);
        if (st == 0 || st == 4) result_f32(&r, res);
        detail_f32(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    } else {
        rm_roots_options o = {op[0], op[1], (uint32_t)op[2]};
        rm_roots_result r; rm_roots_error e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        st = bracketed[k].f64(cb_f64, &c, Rf_asReal(a), Rf_asReal(b), &o, &r, &e);
        if (st == 0 || st == 4) result_f64(&r, res);
        detail_f64(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    }
}

SEXP rm_r_derivative(SEXP order, SEXP f, SEXP a, SEXP b, SEXP x0, SEXP opts, SEXP single)
{
    cb_ctx c = {f, 0};
    int st, halley = Rf_asInteger(order) == 2;
    double res[7], det[6];
    for (int i = 0; i < 7; i++) res[i] = NAN;
    for (int i = 0; i < 6; i++) det[i] = NAN;
    const double *op = REAL(opts);
    if (Rf_asLogical(single) == 1) {
        rm_roots_options_f32 o = {(float)op[0], (float)op[1], (uint32_t)op[2]};
        rm_roots_result_f32 r; rm_roots_error_f32 e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        float fa = (float)Rf_asReal(a), fb = (float)Rf_asReal(b), fx = (float)Rf_asReal(x0);
        st = halley ? rm_roots_halley_detail_f32(cb_d2_f32, &c, fa, fb, fx, &o, &r, &e)
                    : rm_roots_newton_detail_f32(cb_d1_f32, &c, fa, fb, fx, &o, &r, &e);
        if (st == 0 || st == 4) result_f32(&r, res);
        detail_f32(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    } else {
        rm_roots_options o = {op[0], op[1], (uint32_t)op[2]};
        rm_roots_result r; rm_roots_error e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        double da = Rf_asReal(a), db = Rf_asReal(b), dx = Rf_asReal(x0);
        st = halley ? rm_roots_halley_detail(cb_d2_f64, &c, da, db, dx, &o, &r, &e)
                    : rm_roots_newton_detail(cb_d1_f64, &c, da, db, dx, &o, &r, &e);
        if (st == 0 || st == 4) result_f64(&r, res);
        detail_f64(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    }
}

/* The result vector holds lo, hi, f_lo, f_hi, evaluations in the first five places. */
SEXP rm_r_expand(SEXP f, SEXP a, SEXP b, SEXP factor, SEXP steps, SEXP single)
{
    cb_ctx c = {f, 0};
    int st;
    double res[7], det[6];
    for (int i = 0; i < 7; i++) res[i] = NAN;
    for (int i = 0; i < 6; i++) det[i] = NAN;
    uint32_t n = (uint32_t)Rf_asInteger(steps);
    if (Rf_asLogical(single) == 1) {
        rm_roots_bracket_f32 r; rm_roots_error_f32 e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        st = rm_roots_expand_bracket_detail_f32(cb_f32, &c, (float)Rf_asReal(a),
                 (float)Rf_asReal(b), (float)Rf_asReal(factor), n, &r, &e);
        if (st == 0) {
            res[0] = r.lo; res[1] = r.hi; res[2] = r.f_lo; res[3] = r.f_hi; res[4] = r.evaluations;
        }
        detail_f32(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    } else {
        rm_roots_bracket r; rm_roots_error e;
        memset(&r, 0, sizeof r); memset(&e, 0, sizeof e);
        st = rm_roots_expand_bracket_detail(cb_f64, &c, Rf_asReal(a), Rf_asReal(b),
                 Rf_asReal(factor), n, &r, &e);
        if (st == 0) {
            res[0] = r.lo; res[1] = r.hi; res[2] = r.f_lo; res[3] = r.f_hi; res[4] = r.evaluations;
        }
        detail_f64(&e, det);
        return pack(st, res, det, e.reason, c.failed);
    }
}

SEXP rm_r_status_name(SEXP status)
{
    return Rf_mkString(rm_roots_status_name(Rf_asInteger(status)));
}
SEXP rm_r_version(void) { return Rf_mkString(rm_roots_version()); }

static const R_CallMethodDef call_methods[] = {
    {"rm_r_options_default", (DL_FUNC)&rm_r_options_default, 1},
    {"rm_r_bracketed", (DL_FUNC)&rm_r_bracketed, 6},
    {"rm_r_derivative", (DL_FUNC)&rm_r_derivative, 7},
    {"rm_r_expand", (DL_FUNC)&rm_r_expand, 6},
    {"rm_r_status_name", (DL_FUNC)&rm_r_status_name, 1},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0}
};

void R_init_ricemathroots(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
