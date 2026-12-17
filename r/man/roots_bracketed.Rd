\name{roots_bracketed}
\alias{roots_bisect}
\alias{roots_brent}
\alias{roots_toms748}
\alias{roots_chandrupatla}
\alias{roots_itp}
\alias{roots_ridders}
\alias{roots_newton}
\alias{roots_halley}
\alias{roots_expand_bracket}
\alias{roots_options_default}
\alias{roots_status_name}
\alias{roots_version}
\title{Root finders of the C library}
\usage{
roots_bisect(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_brent(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_toms748(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_chandrupatla(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_itp(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_ridders(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_newton(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_halley(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
  on_error = c("stop", "status"))
roots_expand_bracket(f, a, b, factor = 1.6, max_steps = 50L, single = FALSE,
  on_error = c("stop", "status"))
roots_options_default(single = FALSE)
roots_status_name(status)
roots_version()
}
\arguments{
\item{f}{Function of one number. Newton returns c(value, d1), Halley c(value, d1, d2).}
\item{a, b}{Ends of the bracket.}
\item{x0}{Start value inside the bracket.}
\item{xtol, rtol, max_iter}{Options. NULL keeps the default of the C library.}
\item{single}{Use 32 bit arithmetic when TRUE.}
\item{on_error}{"stop" raises an error of class ricemath_roots_error. "status" returns the
  list with its status and the process goes on.}
\item{factor, max_steps}{Growth factor and step limit of the expansion.}
\item{status}{Integer status code of the C library.}
}
\value{
A list with status, status_name, root, value, lo, hi, iterations, evaluations, stop, reason
and detail. For expand_bracket: lo, hi, f_lo, f_hi, evaluations.
}
\description{
Each function calls the function of the same name in the C library.
}
