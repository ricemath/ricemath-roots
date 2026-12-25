.res <- c("root", "value", "lo", "hi", "iterations", "evaluations", "stop")
roots_options_default <- function(single = FALSE) {
  stats::setNames(.Call(rm_r_options_default, isTRUE(single)), c("xtol", "rtol", "max_iter"))
}
roots_status_name <- function(status) .Call(rm_r_status_name, as.integer(status))
roots_version <- function() .Call(rm_r_version)
# Run one solver kind and turn the raw list into a result or a condition. A failed call never
# stops the process: with on_error = "status" the list is returned, else an R error is raised.
.run <- function(kind, k, f, p, op, single, on_error, names_result = .res) {
  stopifnot(is.function(f))
  on_error <- match.arg(on_error, c("stop", "status"))
  raw <- .Call(rm_r_solve, kind, k, f, as.numeric(p), as.numeric(op), isTRUE(single))
  st <- raw[[1]]
  out <- c(list(status = st, status_name = roots_status_name(st)),
           as.list(stats::setNames(raw[[2]][seq_along(names_result)], names_result)),
           list(reason = raw[[3]], detail = stats::setNames(raw[[2]][8:13],
                c("x", "value", "lo", "hi", "f_lo", "f_hi"))))
  if (st == 0L || on_error == "status") return(out)
  msg <- if (isTRUE(raw[[4]])) "the R callback failed or returned too few numbers" else
    paste0("root finder status ", st, " (", out$status_name, ")")
  if (st == 4L) {
    warning(msg, call. = FALSE)
    return(out)
  }
  stop(structure(class = c("ricemath_roots_error", "error", "condition"),
                 list(message = msg, call = NULL, status = st, result = out)))
}
.opts <- function(single, xtol, rtol, max_iter) {
  o <- roots_options_default(single)
  if (!is.null(xtol)) o[["xtol"]] <- xtol
  if (!is.null(rtol)) o[["rtol"]] <- rtol
  if (!is.null(max_iter)) o[["max_iter"]] <- max_iter
  as.numeric(o)
}
.def <- function(k) {
  force(k)
  function(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
           on_error = c("stop", "status")) {
    .run(0L, k, f, c(a, b, 0), .opts(single, xtol, rtol, max_iter), single, on_error[1])
  }
}
.der <- function(kind) {
  force(kind)
  function(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
           on_error = c("stop", "status")) {
    .run(kind, 0L, f, c(a, b, x0), .opts(single, xtol, rtol, max_iter), single, on_error[1])
  }
}
roots_bisect <- .def(0L)
roots_brent <- .def(1L)
roots_toms748 <- .def(2L)
roots_chandrupatla <- .def(3L)
roots_itp <- .def(4L)
roots_ridders <- .def(5L)
roots_newton <- .der(1L)
roots_halley <- .der(2L)
roots_expand_bracket <- function(f, a, b, factor = 1.6, max_steps = 50L, single = FALSE,
                                 on_error = c("stop", "status")) {
  .run(3L, 0L, f, c(a, b, factor), max_steps, single, on_error[1],
       c("lo", "hi", "f_lo", "f_hi", "evaluations"))
}
# Polynomial roots. Coefficients start with the constant term, except quadratic and cubic, which
# take a, b, c (, d) with a the leading one. The result is list(re, im), or the bounds for the errors.
.poly <- function(op, coef, re = numeric(0), im = numeric(0), single = FALSE, max_iter = 100L,
                  on_error = c("stop", "status")) {
  on_error <- match.arg(on_error[1], c("stop", "status"))
  if (op == 3L && (length(re) != length(coef) - 1L || length(im) != length(re)))
    stop("re and im need one number for each root", call. = FALSE)
  raw <- .Call(rm_r_poly, as.integer(op), as.numeric(coef), as.numeric(re), as.numeric(im),
               isTRUE(single), as.integer(max_iter))
  st <- raw[[1]]
  out <- list(status = st, status_name = roots_status_name(st), re = raw[[2]], im = raw[[3]],
              reason = raw[[4]], sweeps = raw[[5]])
  if (op == 3L) out$errors <- raw[[3]]
  if (st == 0L || on_error == "status") return(out)
  if (st == 4L) {
    warning("root finder status 4 (", out$status_name, ")", call. = FALSE)
    return(out)
  }
  stop(structure(class = c("ricemath_roots_error", "error", "condition"),
                 list(message = paste0("root finder status ", st, " (", out$status_name, "): ",
                                       out$reason), call = NULL, status = st, result = out)))
}
roots_quadratic <- function(a, b, c, single = FALSE, on_error = c("stop", "status")) {
  .poly(0L, c(c, b, a), single = single, on_error = on_error)
}
roots_cubic <- function(a, b, c, d, single = FALSE, on_error = c("stop", "status")) {
  .poly(1L, c(d, c, b, a), single = single, on_error = on_error)
}
roots_polynomial <- function(coefficients, max_iter = 100L, single = FALSE,
                             on_error = c("stop", "status")) {
  .poly(2L, coefficients, max_iter = max_iter, single = single, on_error = on_error)
}
roots_polynomial_errors <- function(coefficients, re, im, single = FALSE,
                                    on_error = c("stop", "status")) {
  .poly(3L, coefficients, re, im, single = single, on_error = on_error)
}
roots_polynomial_work_len <- function(degree) .Call(rm_r_poly_work_len, as.integer(degree))
