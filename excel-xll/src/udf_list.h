/* The UDFs of the XLL. One line each: X(C function suffix, Excel id, shape, help).
 * The C function is rm_roots_<name>, the procedure is xll_<name>, the Excel name is
 * ROOTS.<ID>. Shapes: COEF_BOOL (one slice, truth value), COEF_U32 (one slice, count),
 * RAT_U32 (numerators and denominators, count), IN_U32 (one slice and the bounds a and
 * b as fractions, count). The XLL and the harness expand this list. */
#ifndef RICEMATH_XLL_UDF_LIST_H
#define RICEMATH_XLL_UDF_LIST_H

/* Type text (result, arguments, thread safe), argument count and argument texts. */
#define XLL_TYPE_COEF_BOOL "QQ$"
#define XLL_TYPE_COEF_U32 "QQ$"
#define XLL_TYPE_RAT_U32 "QQQ$"
#define XLL_TYPE_IN_U32 "QQBBBB$"
#define XLL_NARGS_COEF_BOOL 1
#define XLL_NARGS_COEF_U32 1
#define XLL_NARGS_RAT_U32 2
#define XLL_NARGS_IN_U32 5
#define XLL_ARGTEXT_COEF_BOOL "coefficients"
#define XLL_ARGTEXT_COEF_U32 "coefficients"
#define XLL_ARGTEXT_RAT_U32 "numerators,denominators"
#define XLL_ARGTEXT_IN_U32 "coefficients,a_num,a_den,b_num,b_den"
#define XLL_ARGHELP_COEF_BOOL "Whole numbers, constant term first (unitless)."
#define XLL_ARGHELP_COEF_U32 "Whole numbers, constant term first (unitless)."
#define XLL_ARGHELP_RAT_U32 "Whole numbers, constant term first (unitless)."
#define XLL_ARGHELP_IN_U32 "Whole numbers, constant term first (unitless)."

#define XLL_UDF_LIST(X) \
    X(has_multiple_root, HAS_MULTIPLE_ROOT, COEF_BOOL, \
      "TRUE when a polynomial has a repeated root (coefficients unitless).") \
    X(count_real_roots, COUNT_REAL_ROOTS, COEF_U32, \
      "Counts the distinct real roots of a polynomial (result is a count).") \
    X(count_real_roots_rational, COUNT_REAL_ROOTS_RATIONAL, RAT_U32, \
      "Counts the distinct real roots of a polynomial with rational coefficients (count).") \
    X(count_real_roots_in, COUNT_REAL_ROOTS_IN, IN_U32, \
      "Counts the distinct real roots in (a, b] with a=a_num/a_den, b=b_num/b_den (count).")

#endif
