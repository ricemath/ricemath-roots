#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static unsigned failures;
<<<<<<< HEAD
=======

>>>>>>> origin/dev-003
static void check(const char *name, int condition, const char *expression) {
    ++checks;
    if (!condition) {
        printf("FAIL: %s: %s\n", name, expression);
        ++failures;
    }
}
<<<<<<< HEAD
#define CHECK(name, condition) check((name), !!(condition), #condition)
=======
#define CHECK(name, condition) check((name), (condition), #condition)

static int same_bytes(const void *a, const void *b, size_t size) {
    return memcmp(a, b, size) == 0;
}
>>>>>>> origin/dev-003

/* Exercise identical contracts with each public precision. */
#define PRECISION(T, S, ABS, TOL) \
typedef T real##S; \
static T cubic##S(T x, void *ctx) { \
    ++*(unsigned *)ctx; return x*x*x - 2*x - 5; \
} \
static void d1##S(T x, void *ctx, real##S *value, real##S *first) { \
    *value = cubic##S(x, ctx); *first = 3*x*x - 2; \
} \
static void d2##S(T x, void *ctx, real##S *value, real##S *first, real##S *second) { \
    d1##S(x, ctx, value, first); *second = 6*x; \
} \
static T linear##S(T x, void *ctx) { \
    ++*(unsigned *)ctx; return x - 10; \
} \
static T positive##S(T x, void *ctx) { \
    ++*(unsigned *)ctx; return x*x + 1; \
} \
static T nan_value##S(T x, void *ctx) { \
    (void)x; ++*(unsigned *)ctx; return NAN; \
} \
static void result##S(const char *name, int32_t status, \
                     rm_roots_result##S r, unsigned count) { \
    CHECK(name, status == RM_ROOTS_OK); \
    CHECK(name, r.stop != RM_ROOTS_STOP_NONE); \
    CHECK(name, r.lo <= r.root && r.root <= r.hi); \
    CHECK(name, ABS(r.root - (T)2.0945514815423265) <= (TOL)); \
    CHECK(name, count == r.evaluations); \
} \
typedef struct { \
    rm_roots_options##S o; \
    rm_roots_result##S r; \
    rm_roots_result##S marker; \
    rm_roots_bracket##S b; \
    rm_roots_error##S detail; \
    unsigned count; \
} test_state##S; \
static void check_solvers##S(test_state##S *state) { \
    typedef int32_t (*solver)(rm_roots_fn##S, void *, T, T, \
                             const rm_roots_options##S *, rm_roots_result##S *); \
    const solver solvers[] = {rm_roots_bisect##S, rm_roots_brent##S, \
        rm_roots_toms748##S, rm_roots_chandrupatla##S, \
        rm_roots_itp##S, rm_roots_ridders##S}; \
    const char *names[] = {"bisect" #S, "brent" #S, "toms748" #S, \
                          "chandrupatla" #S, "itp" #S, "ridders" #S}; \
<<<<<<< HEAD
    rm_roots_options##S o; \
    rm_roots_result##S r = {0}; \
    unsigned char marker[sizeof r]; \
    rm_roots_bracket##S b; \
    rm_roots_error##S detail; \
    unsigned count = 0; \
=======
>>>>>>> origin/dev-003
    size_t i; \
    CHECK("defaults" #S, rm_roots_options_default##S(&state->o) == RM_ROOTS_OK); \
    CHECK("null defaults" #S, rm_roots_options_default##S(NULL) == RM_ROOTS_NULL_POINTER); \
    for (i = 0; i < sizeof solvers / sizeof solvers[0]; ++i) { \
        int32_t status; \
        state->count = 0; \
        status = solvers[i](cubic##S, &state->count, 2, 3, &state->o, &state->r); \
        result##S(names[i], status, state->r, state->count); \
    } \
<<<<<<< HEAD
    count = 0; \
    { int32_t status = rm_roots_newton##S(d1##S, &count, 2, 3, (T)2.5, &o, &r); \
      result##S("newton" #S, status, r, count); } \
    count = 0; \
    { int32_t status = rm_roots_halley##S(d2##S, &count, 2, 3, (T)2.5, &o, &r); \
      result##S("halley" #S, status, r, count); } \
    count = 0; \
    CHECK("expand" #S, rm_roots_expand_bracket##S(linear##S, &count, 0, 1, 2, 10, &b) == RM_ROOTS_OK); \
    CHECK("expanded bracket" #S, b.lo <= 10 && 10 <= b.hi); \
    CHECK("expansion count" #S, b.evaluations == count); \
    CHECK("detail no sign change" #S, rm_roots_bisect_detail##S(positive##S, &count, -1, 1, &o, &r, &detail) == RM_ROOTS_NO_SIGN_CHANGE); \
    CHECK("detail endpoints" #S, detail.status == 1 && detail.f_lo == 2 && detail.f_hi == 2); \
    o.max_iter = 0; \
    CHECK("detail invalid limit" #S, rm_roots_bisect_detail##S(positive##S, &count, -1, 1, &o, &r, &detail) == RM_ROOTS_INVALID_INPUT); \
    CHECK("detail reason" #S, detail.status == 3 && strcmp(detail.reason, "max_iter must be at least 1") == 0); \
    CHECK("detail restore defaults" #S, rm_roots_options_default##S(&o) == RM_ROOTS_OK); \
    CHECK("detail success" #S, rm_roots_brent_detail##S(cubic##S, &count, 2, 3, &o, &r, &detail) == RM_ROOTS_OK); \
    CHECK("detail success fields" #S, detail.status == 0 && isnan(detail.x)); \
    { int32_t status = rm_roots_bisect##S(positive##S, &count, -1, 1, &o, &r); \
      CHECK("null detail" #S, rm_roots_bisect_detail##S(positive##S, &count, -1, 1, &o, &r, NULL) == status); } \
    memset(&r, 0x5a, sizeof r); \
    memcpy(marker, &r, sizeof r); \
    CHECK("no sign change" #S, rm_roots_bisect##S(positive##S, &count, -1, 1, &o, &r) == RM_ROOTS_NO_SIGN_CHANGE); \
    CHECK("unchanged output" #S, memcmp((const unsigned char *)&r, marker, sizeof r) == 0); \
    o.max_iter = 0; \
    CHECK("invalid limit" #S, rm_roots_bisect##S(cubic##S, &count, 2, 3, &o, &r) == RM_ROOTS_INVALID_INPUT); \
    CHECK("invalid unchanged" #S, memcmp((const unsigned char *)&r, marker, sizeof r) == 0); \
    o.max_iter = 1; count = 0; \
    CHECK("iteration limit" #S, rm_roots_bisect##S(cubic##S, &count, 2, 3, &o, &r) == RM_ROOTS_ITERATION_LIMIT); \
    CHECK("partial iterations" #S, r.iterations == 1); \
    CHECK("partial evaluations" #S, r.evaluations == 3 && count == 3); \
    CHECK("partial stop" #S, r.stop == RM_ROOTS_STOP_NONE); \
    CHECK("partial value" #S, isnan(r.value)); \
    CHECK("restore defaults" #S, rm_roots_options_default##S(&o) == RM_ROOTS_OK); \
    memcpy(&r, marker, sizeof r); \
    CHECK("nonfinite callback" #S, rm_roots_bisect##S(nan_value##S, &count, 2, 3, &o, &r) == RM_ROOTS_NON_FINITE_VALUE); \
    CHECK("nonfinite unchanged" #S, memcmp((const unsigned char *)&r, marker, sizeof r) == 0); \
    CHECK("null output" #S, rm_roots_bisect##S(cubic##S, &count, 2, 3, &o, NULL) == RM_ROOTS_NULL_POINTER); \
    CHECK("null callback" #S, rm_roots_bisect##S(NULL, NULL, 2, 3, &o, &r) == RM_ROOTS_NULL_POINTER); \
    CHECK("null options" #S, rm_roots_bisect##S(cubic##S, &count, 2, 3, NULL, &r) == RM_ROOTS_NULL_POINTER); \
    CHECK("null unchanged" #S, memcmp((const unsigned char *)&r, marker, sizeof r) == 0); \
=======
    state->count = 0; \
    { int32_t status = rm_roots_newton##S(d1##S, &state->count, 2, 3, (T)2.5, &state->o, &state->r); \
      result##S("newton" #S, status, state->r, state->count); } \
    state->count = 0; \
    { int32_t status = rm_roots_halley##S(d2##S, &state->count, 2, 3, (T)2.5, &state->o, &state->r); \
      result##S("halley" #S, status, state->r, state->count); } \
} \
static void details##S(test_state##S *state) { \
    state->count = 0; \
    CHECK("expand" #S, rm_roots_expand_bracket##S(linear##S, &state->count, 0, 1, 2, 10, &state->b) == RM_ROOTS_OK); \
    CHECK("expanded bracket" #S, state->b.lo <= 10 && 10 <= state->b.hi); \
    CHECK("expansion count" #S, state->b.evaluations == state->count); \
    CHECK("detail no sign change" #S, rm_roots_bisect_detail##S(positive##S, &state->count, -1, 1, &state->o, &state->r, &state->detail) == RM_ROOTS_NO_SIGN_CHANGE); \
    CHECK("detail endpoints" #S, state->detail.status == 1 && state->detail.f_lo == 2 && state->detail.f_hi == 2); \
    state->o.max_iter = 0; \
    CHECK("detail invalid limit" #S, rm_roots_bisect_detail##S(positive##S, &state->count, -1, 1, &state->o, &state->r, &state->detail) == RM_ROOTS_INVALID_INPUT); \
    CHECK("detail reason" #S, state->detail.status == 3 && strcmp(state->detail.reason, "max_iter must be at least 1") == 0); \
    CHECK("detail restore defaults" #S, rm_roots_options_default##S(&state->o) == RM_ROOTS_OK); \
    CHECK("detail success" #S, rm_roots_brent_detail##S(cubic##S, &state->count, 2, 3, &state->o, &state->r, &state->detail) == RM_ROOTS_OK); \
    CHECK("detail success fields" #S, state->detail.status == 0 && isnan(state->detail.x)); \
    { int32_t status = rm_roots_bisect##S(positive##S, &state->count, -1, 1, &state->o, &state->r); \
      CHECK("null detail" #S, rm_roots_bisect_detail##S(positive##S, &state->count, -1, 1, &state->o, &state->r, NULL) == status); } \
} \
static void errors##S(test_state##S *state) { \
    memset(&state->r, 0x5a, sizeof state->r); \
    memcpy(&state->marker, &state->r, sizeof state->r); \
    CHECK("no sign change" #S, rm_roots_bisect##S(positive##S, &state->count, -1, 1, &state->o, &state->r) == RM_ROOTS_NO_SIGN_CHANGE); \
    CHECK("unchanged output" #S, same_bytes(&state->r, &state->marker, sizeof state->r)); \
    state->o.max_iter = 0; \
    CHECK("invalid limit" #S, rm_roots_bisect##S(cubic##S, &state->count, 2, 3, &state->o, &state->r) == RM_ROOTS_INVALID_INPUT); \
    CHECK("invalid unchanged" #S, same_bytes(&state->r, &state->marker, sizeof state->r)); \
    state->o.max_iter = 1; state->count = 0; \
    CHECK("iteration limit" #S, rm_roots_bisect##S(cubic##S, &state->count, 2, 3, &state->o, &state->r) == RM_ROOTS_ITERATION_LIMIT); \
    CHECK("partial iterations" #S, state->r.iterations == 1); \
    CHECK("partial evaluations" #S, state->r.evaluations == 3 && state->count == 3); \
    CHECK("partial stop" #S, state->r.stop == RM_ROOTS_STOP_NONE); \
    CHECK("partial value" #S, isnan(state->r.value)); \
    CHECK("restore defaults" #S, rm_roots_options_default##S(&state->o) == RM_ROOTS_OK); \
    memcpy(&state->r, &state->marker, sizeof state->r); \
    CHECK("nonfinite callback" #S, rm_roots_bisect##S(nan_value##S, &state->count, 2, 3, &state->o, &state->r) == RM_ROOTS_NON_FINITE_VALUE); \
    CHECK("nonfinite unchanged" #S, same_bytes(&state->r, &state->marker, sizeof state->r)); \
    CHECK("null output" #S, rm_roots_bisect##S(cubic##S, &state->count, 2, 3, &state->o, NULL) == RM_ROOTS_NULL_POINTER); \
    CHECK("null callback" #S, rm_roots_bisect##S(NULL, NULL, 2, 3, &state->o, &state->r) == RM_ROOTS_NULL_POINTER); \
    CHECK("null options" #S, rm_roots_bisect##S(cubic##S, &state->count, 2, 3, NULL, &state->r) == RM_ROOTS_NULL_POINTER); \
    CHECK("null unchanged" #S, same_bytes(&state->r, &state->marker, sizeof state->r)); \
} \
static void run##S(void) { \
    test_state##S state = {0}; \
    check_solvers##S(&state); \
    details##S(&state); \
    errors##S(&state); \
>>>>>>> origin/dev-003
}
PRECISION(double, , fabs, 1e-11)
PRECISION(float, _f32, fabsf, 1e-5f)

#define LAYOUT(type, size) CHECK("sizeof " #type, sizeof(type) == (size))
#define OFFSET(type, field, offset) \
    CHECK("offsetof " #type "." #field, offsetof(type, field) == (offset))
<<<<<<< HEAD
int main(void) {
    const char *names[] = {"ok", "no_sign_change", "non_finite_value", "invalid_input",
        "iteration_limit", "null_pointer", "panic", "unknown_error"};
    int32_t i;
=======
static void result_layout(void) {
>>>>>>> origin/dev-003
    LAYOUT(rm_roots_result, 48);
    OFFSET(rm_roots_result, root, 0); OFFSET(rm_roots_result, value, 8);
    OFFSET(rm_roots_result, lo, 16); OFFSET(rm_roots_result, hi, 24);
    OFFSET(rm_roots_result, iterations, 32); OFFSET(rm_roots_result, evaluations, 36);
    OFFSET(rm_roots_result, stop, 40);
    LAYOUT(rm_roots_result_f32, 28);
    OFFSET(rm_roots_result_f32, root, 0); OFFSET(rm_roots_result_f32, value, 4);
    OFFSET(rm_roots_result_f32, lo, 8); OFFSET(rm_roots_result_f32, hi, 12);
    OFFSET(rm_roots_result_f32, iterations, 16); OFFSET(rm_roots_result_f32, evaluations, 20);
    OFFSET(rm_roots_result_f32, stop, 24);
}

static void options_layout(void) {
    LAYOUT(rm_roots_options, 24);
    OFFSET(rm_roots_options, xtol, 0); OFFSET(rm_roots_options, rtol, 8);
    OFFSET(rm_roots_options, max_iter, 16);
    LAYOUT(rm_roots_options_f32, 12);
    OFFSET(rm_roots_options_f32, xtol, 0); OFFSET(rm_roots_options_f32, rtol, 4);
    OFFSET(rm_roots_options_f32, max_iter, 8);
}

static void bracket_layout(void) {
    LAYOUT(rm_roots_bracket, 40);
    OFFSET(rm_roots_bracket, lo, 0); OFFSET(rm_roots_bracket, hi, 8);
    OFFSET(rm_roots_bracket, f_lo, 16); OFFSET(rm_roots_bracket, f_hi, 24);
    OFFSET(rm_roots_bracket, evaluations, 32);
    LAYOUT(rm_roots_bracket_f32, 20);
    OFFSET(rm_roots_bracket_f32, lo, 0); OFFSET(rm_roots_bracket_f32, hi, 4);
    OFFSET(rm_roots_bracket_f32, f_lo, 8); OFFSET(rm_roots_bracket_f32, f_hi, 12);
    OFFSET(rm_roots_bracket_f32, evaluations, 16);
}

static void error_layout(void) {
    LAYOUT(rm_roots_error, 120);
    OFFSET(rm_roots_error, status, 0);
    OFFSET(rm_roots_error, x, 8);
    OFFSET(rm_roots_error, value, 16);
    OFFSET(rm_roots_error, lo, 24);
    OFFSET(rm_roots_error, hi, 32);
    OFFSET(rm_roots_error, f_lo, 40);
    OFFSET(rm_roots_error, f_hi, 48);
    OFFSET(rm_roots_error, reason, 56);
    LAYOUT(rm_roots_error_f32, 92);
    OFFSET(rm_roots_error_f32, status, 0);
    OFFSET(rm_roots_error_f32, x, 4);
    OFFSET(rm_roots_error_f32, value, 8);
    OFFSET(rm_roots_error_f32, lo, 12);
    OFFSET(rm_roots_error_f32, hi, 16);
    OFFSET(rm_roots_error_f32, f_lo, 20);
    OFFSET(rm_roots_error_f32, f_hi, 24);
    OFFSET(rm_roots_error_f32, reason, 28);
}

int main(void) {
    const char *names[] = {"ok", "no_sign_change", "non_finite_value", "invalid_input",
        "iteration_limit", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    result_layout();
    options_layout();
    bracket_layout();
    error_layout();
    /* Stop before ABI calls if the header layout disagrees. */
    if (!failures) { run(); run_f32(); }
    for (i = 0; i < 8; ++i) {
        CHECK(names[i], strcmp(rm_roots_status_name(i), names[i]) == 0);
    }
    CHECK("unknown status", strcmp(rm_roots_status_name(99), "unknown") == 0);
    CHECK("version", rm_roots_version()[0] != '\0');
    printf("C smoke: %u checks\n", checks);
    return failures ? 1 : 0;
}
