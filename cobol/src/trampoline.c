/* Callback trampolines for COBOL.
 *
 * A GnuCOBOL program is a C function that takes every argument by reference and returns an int.
 * The callbacks of ricemath_roots.h take a double or float by value and return one. A COBOL
 * program therefore cannot be passed to the library directly. These functions have the exact C
 * callback types. Each one calls the COBOL program held in the context (a PROCEDURE-POINTER),
 * passing x, the user pointer and the output fields by reference.
 *
 * The context is the COBOL group RM-TRAMP-CTX of copybooks/ricemath-roots-structs.cpy.
 */
#include <stdint.h>

typedef struct rmc_ctx {
    void *entry; /* the COBOL program, set with SET ... TO ENTRY */
    void *user;  /* the pointer that the COBOL program receives as its second argument */
} rmc_ctx;

typedef int (*rmc_entry)();

double rmc_fn(double x, void *c) {
    const rmc_ctx *k = c;
    double value = 0.0;
    ((rmc_entry)k->entry)(&x, k->user, &value);
    return value;
}

float rmc_fn_f32(float x, void *c) {
    const rmc_ctx *k = c;
    float value = 0.0f;
    ((rmc_entry)k->entry)(&x, k->user, &value);
    return value;
}

void rmc_fn_d1(double x, void *c, double *value, double *d1) {
    const rmc_ctx *k = c;
    ((rmc_entry)k->entry)(&x, k->user, value, d1);
}

void rmc_fn_d1_f32(float x, void *c, float *value, float *d1) {
    const rmc_ctx *k = c;
    ((rmc_entry)k->entry)(&x, k->user, value, d1);
}

void rmc_fn_d2(double x, void *c, double *value, double *d1, double *d2) {
    const rmc_ctx *k = c;
    ((rmc_entry)k->entry)(&x, k->user, value, d1, d2);
}

void rmc_fn_d2_f32(float x, void *c, float *value, float *d1, float *d2) {
    const rmc_ctx *k = c;
    ((rmc_entry)k->entry)(&x, k->user, value, d1, d2);
}

/* COBOL gets the address of each trampoline with CALL ... RETURNING a POINTER. */
void *rmc_addr_fn(void) { return (void *)rmc_fn; }
void *rmc_addr_fn_f32(void) { return (void *)rmc_fn_f32; }
void *rmc_addr_fn_d1(void) { return (void *)rmc_fn_d1; }
void *rmc_addr_fn_d1_f32(void) { return (void *)rmc_fn_d1_f32; }
void *rmc_addr_fn_d2(void) { return (void *)rmc_fn_d2; }
void *rmc_addr_fn_d2_f32(void) { return (void *)rmc_fn_d2_f32; }
