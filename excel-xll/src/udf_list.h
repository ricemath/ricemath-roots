/* The UDFs of the XLL. One line each: X(C function suffix, Excel id, shape, help).
 * The C function is rm_roots_<name>, the procedure is xll_<name>, the Excel name is
 * ROOTS.<ID>. Shapes: COEF_BOOL (one slice, truth value), COEF_U32 (one slice, count),
 * RAT_U32 (numerators and denominators, count), IN_U32 (one slice and the bounds a and
 * b as fractions, count), and more shapes at the end of the type list. The XLL and the harness expand this list. */
#ifndef RICEMATH_XLL_UDF_LIST_H
#define RICEMATH_XLL_UDF_LIST_H

/* Type text (result, arguments, thread safe), argument count and argument texts. */
#define XLL_TYPE_COEF_BOOL "QQ$"
#define XLL_TYPE_COEF_U32 "QQ$"
#define XLL_TYPE_RAT_U32 "QQQ$"
#define XLL_TYPE_IN_U32 "QQBBBB$"
#define XLL_TYPE_COEF_F64 "QQ$"
#define XLL_TYPE_INR_U32 "QQQBBBB$"
#define XLL_TYPE_QUAD "QBBB$"
#define XLL_TYPE_CUBIC "QBBBB$"
#define XLL_TYPE_POLY "QQB$"
#define XLL_TYPE_POLY_ERR "QQQQ$"
#define XLL_TYPE_ISOLATE "QQB$"
#define XLL_TYPE_REFINE "QQQBB$"
#define XLL_TYPE_ROOTS "QQB$"
#define XLL_NARGS_COEF_F64 1
#define XLL_NARGS_INR_U32 6
#define XLL_NARGS_QUAD 3
#define XLL_NARGS_CUBIC 4
#define XLL_NARGS_POLY 2
#define XLL_NARGS_POLY_ERR 3
#define XLL_NARGS_ISOLATE 2
#define XLL_NARGS_REFINE 4
#define XLL_NARGS_ROOTS 2
#define XLL_ARGTEXT_COEF_F64 "coefficients"
#define XLL_ARGTEXT_INR_U32 "numerators,denominators,a_num,a_den,b_num,b_den"
#define XLL_ARGTEXT_QUAD "a,b,c"
#define XLL_ARGTEXT_CUBIC "a,b,c,d"
#define XLL_ARGTEXT_POLY "coefficients,max_iter"
#define XLL_ARGTEXT_POLY_ERR "coefficients,re,im"
#define XLL_ARGTEXT_ISOLATE "coefficients,intervals_out"
#define XLL_ARGTEXT_REFINE "coefficients,intervals,tolerance,roots_out"
#define XLL_ARGTEXT_ROOTS "coefficients,roots_out"
#define XLL_ARGHELP_COEF_F64 "Whole numbers, constant term first (unitless)."
#define XLL_ARGHELP_INR_U32 "Whole numbers; bounds a and b as fractions (unitless)."
#define XLL_ARGHELP_QUAD "Coefficients of a x^2 + b x + c (unitless)."
#define XLL_ARGHELP_CUBIC "Coefficients of a x^3 + b x^2 + c x + d (unitless)."
#define XLL_ARGHELP_POLY "Coefficients, constant term first; max_iter is the sweep limit (count)."
#define XLL_ARGHELP_POLY_ERR "Coefficients, constant term first, then the real and imaginary parts of the roots."
#define XLL_ARGHELP_ISOLATE "Whole numbers, constant term first; the last argument is the largest number of intervals (count)."
#define XLL_ARGHELP_REFINE "Coefficients, interval pairs (lo, hi), tolerance (same unit as x), largest number of roots (count)."
#define XLL_ARGHELP_ROOTS "Whole numbers, constant term first; the last argument is the largest number of roots (count)."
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
      "Counts the distinct real roots in (a, b] with a=a_num/a_den, b=b_num/b_den (count).") \
    X(count_real_roots_in_rational, COUNT_REAL_ROOTS_IN_RATIONAL, INR_U32, \
      "Counts the distinct real roots in (a, b] of a polynomial with rational coefficients (count).") \
    X(count_positive_roots, COUNT_POSITIVE_ROOTS, COEF_U32, \
      "Counts the distinct positive real roots of a polynomial (count).") \
    X(count_negative_roots, COUNT_NEGATIVE_ROOTS, COEF_U32, \
      "Counts the distinct negative real roots of a polynomial (count).") \
    X(sign_changes, SIGN_CHANGES, COEF_U32, \
      "Counts the sign changes in the coefficients of a polynomial (count).") \
    X(root_bound, ROOT_BOUND, COEF_F64, \
      "Bound for the absolute value of every root of a polynomial (same unit as the roots).") \
    X(quadratic, QUADRATIC, QUAD, \
      "Roots of a x^2 + b x + c as one row: real parts, then imaginary parts (unitless).") \
    X(cubic, CUBIC, CUBIC, \
      "Roots of a x^3 + b x^2 + c x + d as one row: real parts, then imaginary parts (unitless).") \
    X(polynomial, POLYNOMIAL, POLY, \
      "All roots of a polynomial as one row: real parts, then imaginary parts (unitless).") \
    X(polynomial_errors, POLYNOMIAL_ERRORS, POLY_ERR, \
      "Distance bound of each given root of a polynomial, as one row (same unit as the roots).") \
    X(isolate_real_roots, ISOLATE_REAL_ROOTS, ISOLATE, \
      "Intervals (lo, hi] with one real root each, as one row of pairs (same unit as the roots).") \
    X(refine_real_roots, REFINE_REAL_ROOTS, REFINE, \
      "Refines the intervals; one row of pairs: root, width (same unit as the roots).") \
    X(real_roots, REAL_ROOTS, ROOTS, \
      "All real roots as one row of pairs: root, width (same unit as the roots).")

#endif
