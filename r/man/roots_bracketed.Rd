\name{roots_bracketed}
\alias{roots_bisect}
\alias{roots_brent}
\alias{roots_toms748}
\alias{roots_chandrupatla}
\alias{roots_itp}
\alias{roots_ridders}
\title{Bracketed root finders}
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
}
\arguments{
\item{f}{Function of one number that returns one number.}
\item{a, b}{Ends of the bracket.}
\item{xtol, rtol, max_iter}{Options. NULL keeps the default of the C library.}
\item{single}{Use 32 bit arithmetic when TRUE.}
\item{on_error}{"stop" raises an error of class ricemath_roots_error. "status" returns the
  list with its status and the process goes on.}
}
\value{
A list with status, status_name, root, value, lo, hi, iterations, evaluations, stop,
reason and detail.
}
\description{
Each function calls the solver of the same name in the C library.
}
