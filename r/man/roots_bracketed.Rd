\name{roots_bracketed}
lias{roots_bisect} lias{roots_brent} lias{roots_toms748} lias{roots_chandrupatla} lias{roots_itp} lias{roots_ridders} lias{roots_newton} lias{roots_halley} lias{roots_expand_bracket} lias{roots_options_default} lias{roots_status_name} lias{roots_version}
\title{Root finders of the C library}
\usage{
roots_bisect(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_brent(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_toms748(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_chandrupatla(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_itp(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_ridders(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_newton(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_halley(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE, on_error = c("stop", "status"))
roots_expand_bracket(f, a, b, factor = 1.6, max_steps = 50L, single = FALSE, on_error = c("stop", "status"))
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
\value{A list with status, status_name, the result fields, reason and detail.}
\description{
Each function calls the function of the same name in the C library.
}
