\name{roots_derivative}
\alias{roots_newton}
\alias{roots_halley}
\alias{roots_expand_bracket}
\title{Safeguarded Newton and Halley, and bracket expansion}
\usage{
roots_newton(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_halley(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_expand_bracket(f, a, b, factor = 1.6, max_steps = 50L, single = FALSE,
  on_error = c("stop", "status"))
}
\arguments{
\item{f}{For Newton, a function that returns c(value, d1). For Halley, c(value, d1, d2).
  For expand_bracket, a function that returns one number.}
\item{a, b}{Ends of the bracket.}
\item{x0}{Start value inside the bracket.}
\item{xtol, rtol, max_iter}{Options. NULL keeps the default.}
\item{single}{Use 32 bit arithmetic when TRUE.}
\item{on_error}{"stop" or "status", as for the bracketed solvers.}
\item{factor}{Growth factor of the expansion.}
\item{max_steps}{Largest number of expansion steps.}
}
\value{
A list with status and the result fields. For expand_bracket: lo, hi, f_lo, f_hi, evaluations.
}
\description{
Each function calls the function of the same name in the C library.
}
