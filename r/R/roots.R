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
# Real root count and isolation. Coefficients are whole numbers, constant term first, degree at
# most 30. Status 8 (overflow of the exact arithmetic) raises class ricemath_roots_overflow.
.sturm <- function(op, c, den = numeric(0), ends = numeric(0), tol = 0, pairs = numeric(0)) {
  raw <- .Call(rm_r_sturm, as.integer(op), as.numeric(c), as.numeric(den), as.numeric(ends),
               as.numeric(tol), as.numeric(pairs))
  if (raw[[1]] != 0L) {
    cls <- if (raw[[1]] == 8L) "ricemath_roots_overflow" else "ricemath_roots_invalid_input"
    stop(structure(class = c(cls, "ricemath_roots_error", "error", "condition"),
                   list(message = paste0("status ", raw[[1]], " (", roots_status_name(raw[[1]]),
                                         "): ", raw[[2]]), call = NULL, status = raw[[1]])))
  }
  raw[[3]]
}
.pairs <- function(v, second) matrix(v, ncol = 2, byrow = TRUE, dimnames = list(NULL, second))
roots_count_real_roots <- function(c) as.integer(.sturm(0L, c))
roots_count_positive_roots <- function(c) as.integer(.sturm(1L, c))
roots_count_negative_roots <- function(c) as.integer(.sturm(2L, c))
roots_has_multiple_root <- function(c) .sturm(3L, c) != 0
roots_sign_changes <- function(c) as.integer(.sturm(4L, c))
roots_root_bound <- function(c) .sturm(5L, c)
roots_count_real_roots_rational <- function(num, den) as.integer(.sturm(6L, num, den))
roots_count_real_roots_in <- function(c, a_num, a_den, b_num, b_den)
  as.integer(.sturm(7L, c, ends = c(a_num, a_den, b_num, b_den)))
roots_count_real_roots_in_rational <- function(num, den, a_num, a_den, b_num, b_den)
  as.integer(.sturm(8L, num, den, c(a_num, a_den, b_num, b_den)))
roots_isolate_real_roots <- function(c) .pairs(.sturm(9L, c), c("lo", "hi"))
roots_refine_real_roots <- function(c, intervals, tolerance = 1e-12)
  .pairs(.sturm(10L, c, tol = tolerance, pairs = t(as.matrix(intervals))), c("root", "width"))
roots_real_roots <- function(c) .pairs(.sturm(11L, c), c("root", "width"))
