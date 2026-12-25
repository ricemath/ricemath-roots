/* Status table:
 * RM_ROOTS_OK (0): successful result.
 * RM_ROOTS_NO_SIGN_CHANGE (1): bracket has no sign change.
 * RM_ROOTS_NON_FINITE_VALUE (2): callback returned NaN or infinity.
 * RM_ROOTS_INVALID_INPUT (3): invalid input or options.
 * RM_ROOTS_ITERATION_LIMIT (4): iteration limit; partial result written.
 * RM_ROOTS_NULL_POINTER (5): null required pointer or callback.
 * RM_ROOTS_PANIC (6): caught Rust panic.
 * RM_ROOTS_UNKNOWN_ERROR (7): unrecognized core error.
 * RM_ROOTS_OVERFLOW (8): exact integer arithmetic overflowed (real root count functions).
 * Output: status 0 writes *out. Solver status 4 writes the best estimate,
 * with value NaN and stop 0. Every other status leaves *out unchanged.
 * A non-null detail is written once for every status, including 5: status is set,
 * all six floats start as NaN and reason[64] as zero. Status 1 fills lo, hi,
 * f_lo, f_hi; 2 fills x, value; 3 copies at most 63 reason bytes then zero;
 * 4 fills x = best and lo, hi = bracket. Statuses 0, 5, 6, 7 fill only status.
 * A null f, options or out returns 5 where that argument exists; ctx may be null.
 * Other pointers must be aligned, valid for their types, and free of data races.
 * Callbacks must not unwind or longjmp out of the library, invalidate caller
 * arguments, or retain derivative output pointers. Derivative callbacks write
 * value and derivatives to the provided outputs; missing value returns status 2,
 * and nonfinite derivatives cause bisection.
 * There is no global state; calls on separate data may run at the same time.
 * Returned strings are static, nul-terminated, and must not be freed.
 */
#ifndef RICEMATH_ROOTS_H
#define RICEMATH_ROOTS_H
#include <stddef.h>
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif

#define RM_ROOTS_OK 0
#define RM_ROOTS_NO_SIGN_CHANGE 1
#define RM_ROOTS_NON_FINITE_VALUE 2
#define RM_ROOTS_INVALID_INPUT 3
#define RM_ROOTS_ITERATION_LIMIT 4
#define RM_ROOTS_NULL_POINTER 5
#define RM_ROOTS_PANIC 6
#define RM_ROOTS_UNKNOWN_ERROR 7
#define RM_ROOTS_OVERFLOW 8
#define RM_ROOTS_STOP_NONE 0
#define RM_ROOTS_STOP_EXACT_ZERO 1
#define RM_ROOTS_STOP_TOLERANCE 2
#define RM_ROOTS_STOP_NO_PROGRESS 3

typedef double (*rm_roots_fn)(double x, void *ctx);
typedef float (*rm_roots_fn_f32)(float x, void *ctx);
typedef void (*rm_roots_fn_d1)(double x, void *ctx, double *value, double *d1);
typedef void (*rm_roots_fn_d1_f32)(float x, void *ctx, float *value, float *d1);
typedef void (*rm_roots_fn_d2)(double x, void *ctx, double *value, double *d1, double *d2);
typedef void (*rm_roots_fn_d2_f32)(float x, void *ctx, float *value, float *d1, float *d2);

typedef struct rm_roots_options {
    double xtol; double rtol; uint32_t max_iter;
} rm_roots_options;
typedef struct rm_roots_options_f32 {
    float xtol; float rtol; uint32_t max_iter;
} rm_roots_options_f32;
typedef struct rm_roots_result {
    double root; double value; double lo; double hi;
    uint32_t iterations; uint32_t evaluations; int32_t stop;
} rm_roots_result;
typedef struct rm_roots_result_f32 {
    float root; float value; float lo; float hi;
    uint32_t iterations; uint32_t evaluations; int32_t stop;
} rm_roots_result_f32;
typedef struct rm_roots_bracket {
    double lo; double hi; double f_lo; double f_hi; uint32_t evaluations;
} rm_roots_bracket;
typedef struct rm_roots_bracket_f32 {
    float lo; float hi; float f_lo; float f_hi; uint32_t evaluations;
} rm_roots_bracket_f32;

typedef struct rm_roots_error {
    int32_t status; double x; double value; double lo; double hi;
    double f_lo; double f_hi; char reason[64];
} rm_roots_error;
typedef struct rm_roots_error_f32 {
    int32_t status; float x; float value; float lo; float hi;
    float f_lo; float f_hi; char reason[64];
} rm_roots_error_f32;

/* Solver statuses: 0 success, 1 no sign change, 2 nonfinite value, 3 invalid
 * input, 4 iteration limit, 5 null pointer, 6 panic, 7 unknown error.
 * The status lists below refer to the RM_ROOTS_* codes above.
 */
/* Writes default f64 options. Statuses: 0, 5. */
int32_t rm_roots_options_default(rm_roots_options *out);
/* Writes default f32 options. Statuses: 0, 5. */
int32_t rm_roots_options_default_f32(rm_roots_options_f32 *out);
/* Bisection: 2 endpoint evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_bisect(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* Bisection, f32: 2 endpoint evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_bisect_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Brent: endpoint evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_brent(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* Brent, f32: endpoint evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_brent_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* TOMS 748: first iteration 1 evaluation, later at most 4, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_toms748(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* TOMS 748, f32: first iteration 1 evaluation, later at most 4, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_toms748_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Chandrupatla: 1 evaluation per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_chandrupatla(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* Chandrupatla, f32: 1 evaluation per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_chandrupatla_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* ITP: up to 2 initial evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_itp(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* ITP, f32: up to 2 initial evaluations plus 1 per iteration. Statuses: 0-7. */
int32_t rm_roots_itp_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Ridders: 2 initial evaluations plus at most 2 per iteration. Statuses: 0-7. */
int32_t rm_roots_ridders(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
/* Ridders, f32: 2 initial evaluations plus at most 2 per iteration. Statuses: 0-7. */
int32_t rm_roots_ridders_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Safeguarded Newton: 1 callback per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_newton(rm_roots_fn_d1 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out);
/* Safeguarded Newton, f32: 1 callback per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_newton_f32(rm_roots_fn_d1_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Safeguarded Halley: 1 callback per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_halley(rm_roots_fn_d2 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out);
/* Safeguarded Halley, f32: 1 callback per iteration, plus endpoints. Statuses: 0-7. */
int32_t rm_roots_halley_f32(rm_roots_fn_d2_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
/* Centre expansion: at most 2 + 2*max_steps evaluations. Statuses: 0-3, 5-7. */
int32_t rm_roots_expand_bracket(rm_roots_fn f, void *ctx, double a, double b,
    double factor, uint32_t max_steps, rm_roots_bracket *out);
/* Centre expansion, f32: at most 2 + 2*max_steps evaluations. Statuses: 0-3, 5-7. */
int32_t rm_roots_expand_bracket_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    float factor, uint32_t max_steps, rm_roots_bracket_f32 *out);
/* Same as the function without _detail; a non-null detail receives the error data (see rm_roots_error). */
int32_t rm_roots_bisect_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_bisect_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_brent_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_brent_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_toms748_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_toms748_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_chandrupatla_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_chandrupatla_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_itp_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_itp_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_ridders_detail(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_ridders_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_newton_detail(rm_roots_fn_d1 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_newton_detail_f32(rm_roots_fn_d1_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_halley_detail(rm_roots_fn_d2 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out, rm_roots_error *detail);
int32_t rm_roots_halley_detail_f32(rm_roots_fn_d2_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out, rm_roots_error_f32 *detail);
int32_t rm_roots_expand_bracket_detail(rm_roots_fn f, void *ctx, double a, double b,
    double factor, uint32_t max_steps, rm_roots_bracket *out, rm_roots_error *detail);
int32_t rm_roots_expand_bracket_detail_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    float factor, uint32_t max_steps, rm_roots_bracket_f32 *out, rm_roots_error_f32 *detail);
<<<<<<< HEAD

/* Real root count and isolation. Coefficients are an int64_t array with its length n,
 * constant term first, degree at most 30. Every function takes a nullable detail (see
 * rm_roots_error) as its last argument. Statuses: 0, 3 (invalid input, or a buffer too
 * small), 5, 6, 7, 8 (overflow of the exact arithmetic). An out value is written only
 * for status 0. Intervals are (lo, hi]; a root at the end is the point interval (x, x). */
typedef struct rm_roots_refined { double root; double width; } rm_roots_refined;
int32_t rm_roots_count_real_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_positive_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_negative_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_has_multiple_root(const int64_t *c, size_t n, int32_t *out, rm_roots_error *detail);
int32_t rm_roots_sign_changes(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_root_bound(const int64_t *c, size_t n, double *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_rational(const int64_t *num, size_t num_n,
    const int64_t *den, size_t den_n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_in(const int64_t *c, size_t n, int64_t a_num, int64_t a_den,
    int64_t b_num, int64_t b_den, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_in_rational(const int64_t *num, size_t num_n,
    const int64_t *den, size_t den_n, int64_t a_num, int64_t a_den, int64_t b_num, int64_t b_den,
    uint32_t *out, rm_roots_error *detail);
/* pairs: 2*cap doubles (lo, hi); *count receives the number of intervals. */
int32_t rm_roots_isolate_real_roots(const int64_t *c, size_t n, double *pairs, size_t cap,
    size_t *count, rm_roots_error *detail);
/* pairs: 2*m doubles from isolate; out: cap (at least m) refined roots. */
int32_t rm_roots_refine_real_roots(const int64_t *c, size_t n, const double *pairs, size_t m,
    double tolerance, rm_roots_refined *out, size_t cap, size_t *count, rm_roots_error *detail);
int32_t rm_roots_real_roots(const int64_t *c, size_t n, rm_roots_refined *out, size_t cap,
    size_t *count, rm_roots_error *detail);
/* Not exported: sturm_sequence and square_free_part (results are 128-bit integers, which the
 * C ABI does not carry). */
=======
/* Roots of a x^2 + b x + c. re, im: 2 elements each. Statuses: 0, 3, 5-7. detail may be null. */
int32_t rm_roots_quadratic(double a, double b, double c, double *re, double *im, rm_roots_error *detail);
/* Roots of a x^3 + b x^2 + c x + d. re, im: 3 elements each. Statuses: 0, 3, 5-7. */
int32_t rm_roots_cubic(double a, double b, double c, double d, double *re, double *im, rm_roots_error *detail);
/* All roots of the polynomial of count coefficients, constant term first. re, im: count-1
 * elements. work: work_len >= rm_roots_polynomial_work_len(count-1). max_iter >= 1 (100 is the default).
 * sweeps may be null. Status 4 writes the partial roots. Statuses: 0, 3-7. */
int32_t rm_roots_polynomial(const double *coefficients, size_t count, double *re, double *im,
    double *work, size_t work_len, uint32_t max_iter, uint32_t *sweeps, rm_roots_error *detail);
/* Distance bound of each given root (re, im: count-1 elements) into errors. Statuses: 0, 3, 5-7. */
int32_t rm_roots_polynomial_errors(const double *coefficients, size_t count, const double *re,
    const double *im, double *errors, rm_roots_error *detail);
/* Roots of a x^2 + b x + c. re, im: 2 elements each. Statuses: 0, 3, 5-7. detail may be null. */
int32_t rm_roots_quadratic_f32(float a, float b, float c, float *re, float *im, rm_roots_error_f32 *detail);
/* Roots of a x^3 + b x^2 + c x + d. re, im: 3 elements each. Statuses: 0, 3, 5-7. */
int32_t rm_roots_cubic_f32(float a, float b, float c, float d, float *re, float *im, rm_roots_error_f32 *detail);
/* All roots of the polynomial of count coefficients, constant term first. re, im: count-1
 * elements. work: work_len >= rm_roots_polynomial_work_len(count-1). max_iter >= 1 (100 is the default).
 * sweeps may be null. Status 4 writes the partial roots. Statuses: 0, 3-7. */
int32_t rm_roots_polynomial_f32(const float *coefficients, size_t count, float *re, float *im,
    float *work, size_t work_len, uint32_t max_iter, uint32_t *sweeps, rm_roots_error_f32 *detail);
/* Distance bound of each given root (re, im: count-1 elements) into errors. Statuses: 0, 3, 5-7. */
int32_t rm_roots_polynomial_errors_f32(const float *coefficients, size_t count, const float *re,
    const float *im, float *errors, rm_roots_error_f32 *detail);
/* Work buffer length in elements for a polynomial of the given degree. */
size_t rm_roots_polynomial_work_len(size_t degree);
/* Systems of n equations in n unknowns (n from 1 to 50).
 * A system callback reads n values at x, writes n residuals (or the row-major
 * n*n Jacobian, out[i*n+j] = dF_i/dx_j) at out, and returns nonzero; it returns 0
 * when the point is not allowed (status 3). The solver writes the root into the
 * caller's x buffer and the residuals into fx (may be null). work holds
 * rm_roots_system_work_len(n) values. scale and step in the options are null or
 * hold n values above 0. Status 0 writes *out; stop is 1 residual, 2 step,
 * 3 no progress, 4 evaluation limit. A non-null detail is written for every status.
 * The callback must not unwind or longjmp out of the library. */
#define RM_ROOTS_MAX_UNKNOWNS 50
typedef int32_t (*rm_roots_system_fn)(const double *x, double *out, void *ctx);
typedef int32_t (*rm_roots_system_fn_f32)(const float *x, float *out, void *ctx);
typedef struct rm_roots_system_options {
    double f_tol; double x_tol; uint32_t max_evals; const double *scale; const double *step;
} rm_roots_system_options;
typedef struct rm_roots_system_options_f32 {
    float f_tol; float x_tol; uint32_t max_evals; const float *scale; const float *step;
} rm_roots_system_options_f32;
typedef struct rm_roots_system_result {
    double residual; double condition;
    uint32_t iterations; uint32_t evaluations; uint32_t jacobian_evaluations; int32_t stop;
} rm_roots_system_result;
typedef struct rm_roots_system_result_f32 {
    float residual; float condition;
    uint32_t iterations; uint32_t evaluations; uint32_t jacobian_evaluations; int32_t stop;
} rm_roots_system_result_f32;
/* Work buffer length 2 n^2 + 11 n, or 0 for n outside 1 to 50. */
uint32_t rm_roots_system_work_len(uint32_t n);
/* Writes default system options. Statuses: 0, 5. */
int32_t rm_roots_system_options_default(rm_roots_system_options *out);
int32_t rm_roots_system_options_default_f32(rm_roots_system_options_f32 *out);
/* Solves F(x) = 0 with a difference Jacobian. Statuses: 0, 2, 3, 5, 6, 7. */
int32_t rm_roots_solve_system(rm_roots_system_fn f, void *ctx, uint32_t n, double *x,
    double *fx, const rm_roots_system_options *options, double *work, uint32_t work_len,
    rm_roots_system_result *out, rm_roots_error *detail);
int32_t rm_roots_solve_system_f32(rm_roots_system_fn_f32 f, void *ctx, uint32_t n, float *x,
    float *fx, const rm_roots_system_options_f32 *options, float *work, uint32_t work_len,
    rm_roots_system_result_f32 *out, rm_roots_error_f32 *detail);
/* Solves F(x) = 0 with the Jacobian of the caller. Statuses: 0, 2, 3, 5, 6, 7. */
int32_t rm_roots_solve_system_with_jacobian(rm_roots_system_fn f, rm_roots_system_fn jac,
    void *ctx, uint32_t n, double *x, double *fx, const rm_roots_system_options *options,
    double *work, uint32_t work_len, rm_roots_system_result *out, rm_roots_error *detail);
int32_t rm_roots_solve_system_with_jacobian_f32(rm_roots_system_fn_f32 f,
    rm_roots_system_fn_f32 jac, void *ctx, uint32_t n, float *x, float *fx,
    const rm_roots_system_options_f32 *options, float *work, uint32_t work_len,
    rm_roots_system_result_f32 *out, rm_roots_error_f32 *detail);
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
/* Returns the static status name, or "unknown" for an unrecognized code. */
const char *rm_roots_status_name(int32_t status);
/* Returns the static, nonempty core version string. */
const char *rm_roots_version(void);

#ifdef __cplusplus
}
#endif
#endif
