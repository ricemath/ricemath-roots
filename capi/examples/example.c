#include "ricemath_roots.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx; return x*x*x - 2*x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx; return x*x*x - 2.0f*x - 5.0f;
}
static void cosine(double x, void *ctx, double *value, double *d1) {
    (void)ctx; *value = cos(x) - x; *d1 = -sin(x) - 1;
}
static double positive(double x, void *ctx) {
    (void)ctx; return x*x + 1;
}
int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_error detail;
    rm_roots_result_f32 r32;
    int32_t status;
    if (rm_roots_options_default(&o) != RM_ROOTS_OK ||
<<<<<<< HEAD
        rm_roots_options_default_f32(&o32) != RM_ROOTS_OK) {
        return 1;
    }
    if (rm_roots_brent(cubic, NULL, 2, 3, &o, &r) != RM_ROOTS_OK) {
        return 1;
    }
    printf("brent: root=%.15g evaluations=%" PRIu32 " stop=%" PRId32 "\n",
           r.root, r.evaluations, r.stop);
    if (rm_roots_itp_f32(cubic_f32, NULL, 2, 3, &o32, &r32) != RM_ROOTS_OK) {
        return 1;
    }
    printf("itp_f32: root=%.6g evaluations=%" PRIu32 " stop=%" PRId32 "\n",
           (double)r32.root, r32.evaluations, r32.stop);
    if (rm_roots_newton(cosine, NULL, 0, 1, 0.5, &o, &r) != RM_ROOTS_OK) {
        return 1;
    }
=======
        rm_roots_options_default_f32(&o32) != RM_ROOTS_OK) { return 1; }
    if (rm_roots_brent(cubic, NULL, 2, 3, &o, &r) != RM_ROOTS_OK) { return 1; }
    printf("brent: root=%.15g evaluations=%" PRIu32 " stop=%" PRId32 "\n",
           r.root, r.evaluations, r.stop);
    if (rm_roots_itp_f32(cubic_f32, NULL, 2, 3, &o32, &r32) != RM_ROOTS_OK) { return 1; }
    printf("itp_f32: root=%.6g evaluations=%" PRIu32 " stop=%" PRId32 "\n",
           (double)r32.root, r32.evaluations, r32.stop);
    if (rm_roots_newton(cosine, NULL, 0, 1, 0.5, &o, &r) != RM_ROOTS_OK) { return 1; }
>>>>>>> origin/dev-003
    printf("newton: root=%.15g evaluations=%" PRIu32 " stop=%" PRId32 "\n",
           r.root, r.evaluations, r.stop);
    status = rm_roots_bisect_detail(positive, NULL, -1, 1, &o, &r, &detail);
    printf("bisect: status=%" PRId32 " (%s) f(lo)=%.15g f(hi)=%.15g\n",
           status, rm_roots_status_name(status), detail.f_lo, detail.f_hi);
    o.max_iter = 0;
    status = rm_roots_bisect_detail(cubic, NULL, 2, 3, &o, &r, &detail);
    printf("bisect: status=%" PRId32 " (%s) reason=%s\n",
           status, rm_roots_status_name(status), detail.reason);
    return 0;
}
