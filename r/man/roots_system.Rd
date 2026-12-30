\name{roots_system}
\alias{roots_solve_system}
\alias{roots_solve_system_with_jacobian}
\alias{roots_system_options_default}
\alias{roots_system_work_len}
\title{Roots of systems of nonlinear equations}
\usage{
roots_solve_system(f, x0, f_tol = NULL, x_tol = NULL, max_evals = NULL, scale = NULL, step = NULL, single = FALSE, on_error = c("stop", "status"))
roots_solve_system_with_jacobian(f, jac, x0, f_tol = NULL, x_tol = NULL, max_evals = NULL, scale = NULL, step = NULL, single = FALSE, on_error = c("stop", "status"))
roots_system_options_default(single = FALSE)
roots_system_work_len(n)
}
\arguments{
\item{f}{function of a numeric vector of n numbers; returns the n residuals}
\item{jac}{function of the same vector; returns the n*n Jacobian row by row}
\item{x0}{start point, n numbers (n from 1 to 50)}
\item{f_tol, x_tol, max_evals, scale, step}{options; NULL takes the default}
\item{single}{TRUE for 32 bit arithmetic}
\item{on_error}{"stop" raises an error of class ricemath_roots_error; "status" returns the list}
}
\value{A list with x, f, stop, residual, condition, iterations, evaluations, jacobian_evaluations, status.}
\description{An R error in a callback, or a wrong count of numbers, is reported as a refused point; it never crosses the C call.}
