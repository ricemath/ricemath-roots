\name{roots_count_real_roots}
\alias{roots_count_real_roots} \alias{roots_count_positive_roots} \alias{roots_count_negative_roots} \alias{roots_has_multiple_root} \alias{roots_sign_changes} \alias{roots_root_bound} \alias{roots_count_real_roots_rational} \alias{roots_count_real_roots_in} \alias{roots_count_real_roots_in_rational} \alias{roots_isolate_real_roots} \alias{roots_refine_real_roots} \alias{roots_real_roots}
\title{Exact count and isolation of real polynomial roots}
\usage{
roots_count_real_roots(c)
roots_count_positive_roots(c)
roots_count_negative_roots(c)
roots_has_multiple_root(c)
roots_sign_changes(c)
roots_root_bound(c)
roots_count_real_roots_rational(num, den)
roots_count_real_roots_in(c, a_num, a_den, b_num, b_den)
roots_count_real_roots_in_rational(num, den, a_num, a_den, b_num, b_den)
roots_isolate_real_roots(c)
roots_refine_real_roots(c, intervals, tolerance = 1e-12)
roots_real_roots(c)
}
\arguments{
\item{c, num, den}{Whole-number coefficients, constant term first, degree at most 30.}
\item{a_num, a_den, b_num, b_den}{Ends of the interval as fractions.}
\item{intervals}{Matrix with two columns (lo, hi) from roots_isolate_real_roots.}
\item{tolerance}{Relative tolerance of the refinement.}
}
\value{A whole number, a logical, a number, or a matrix with one row per root. An invalid input raises an error of class ricemath_roots_invalid_input; an overflow of the exact arithmetic raises ricemath_roots_overflow.}
\description{Sturm sequence counts and isolating intervals (lo, hi] over the C library.}
\examples{
roots_count_real_roots(c(1, -3, 0, 1))
}
