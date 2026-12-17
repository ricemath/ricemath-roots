# Status codes of the C library (header capi/include/ricemath_roots.h).
.ok <- 0L
.limit <- 4L

#' Default options
#' @param single Use 32 bit arithmetic when TRUE.
#' @return Named numeric vector xtol, rtol, max_iter.
#' @export
roots_options_default <- function(single = FALSE) {
  v <- .Call(rm_r_options_default, isTRUE(single))
  stats::setNames(v, c("xtol", "rtol", "max_iter"))
}

#' Name of a status code
#' @param status Integer status code.
#' @export
roots_status_name <- function(status) .Call(rm_r_status_name, as.integer(status))

#' Version string of the C library
#' @export
roots_version <- function() .Call(rm_r_version)

.options <- function(single, xtol, rtol, max_iter) {
  o <- roots_options_default(single)
  if (!is.null(xtol)) o[["xtol"]] <- xtol
  if (!is.null(rtol)) o[["rtol"]] <- rtol
  if (!is.null(max_iter)) o[["max_iter"]] <- max_iter
  as.numeric(o)
}

# Turn the raw list into a result or a condition. A failed call never stops the process:
# with on_error = "status" the list is returned with its status, else an R error is raised.
.finish <- function(raw, on_error, names_result) {
  st <- raw$status
  res <- as.list(stats::setNames(raw$result[seq_along(names_result)], names_result))
  out <- c(list(status = st, status_name = roots_status_name(st)), res,
           list(reason = raw$reason, detail = stats::setNames(raw$detail,
                c("x", "value", "lo", "hi", "f_lo", "f_hi"))))
  if (st == .ok || identical(on_error, "status")) return(out)
  msg <- if (isTRUE(raw$callback_failed)) {
    "the R callback failed or returned too few numbers"
  } else {
    paste0("root finder status ", st, " (", out$status_name, ")")
  }
  if (st == .limit) {
    warning(msg, call. = FALSE)
    return(out)
  }
  stop(structure(class = c("ricemath_roots_error", "error", "condition"),
                 list(message = msg, call = NULL, status = st, result = out)))
}

.res <- c("root", "value", "lo", "hi", "iterations", "evaluations", "stop")

.bracketed <- function(method, f, a, b, xtol, rtol, max_iter, single, on_error) {
  stopifnot(is.function(f))
  on_error <- match.arg(on_error, c("stop", "status"))
  o <- .options(single, xtol, rtol, max_iter)
  raw <- .Call(rm_r_bracketed, method, f, as.numeric(a), as.numeric(b), o, isTRUE(single))
  .finish(raw, on_error, .res)
}

.def <- function(method) {
  force(method)
  function(f, a, b, xtol = NULL, rtol = NULL, max_iter = NULL, single = FALSE,
           on_error = c("stop", "status")) {
    .bracketed(method, f, a, b, xtol, rtol, max_iter, single, on_error[1])
  }
}

#' Bracketed root finders
#'
#' @param f Function of one number returning one number.
#' @param a,b Ends of the bracket.
#' @param xtol,rtol,max_iter Options; NULL keeps the library default.
#' @param single Use 32 bit arithmetic when TRUE.
#' @param on_error "stop" raises an error of class ricemath_roots_error;
#'   "status" returns the list with its status.
#' @return List with status, root, value, lo, hi, iterations, evaluations, stop.
#' @name roots_bracketed
NULL

#' @rdname roots_bracketed
#' @export
roots_bisect <- .def("bisect")
#' @rdname roots_bracketed
#' @export
roots_brent <- .def("brent")
#' @rdname roots_bracketed
#' @export
roots_toms748 <- .def("toms748")
#' @rdname roots_bracketed
#' @export
roots_chandrupatla <- .def("chandrupatla")
#' @rdname roots_bracketed
#' @export
roots_itp <- .def("itp")
#' @rdname roots_bracketed
#' @export
roots_ridders <- .def("ridders")

.deriv <- function(order, f, a, b, x0, xtol, rtol, max_iter, single, on_error) {
  stopifnot(is.function(f))
  on_error <- match.arg(on_error, c("stop", "status"))
  o <- .options(single, xtol, rtol, max_iter)
  raw <- .Call(rm_r_derivative, as.integer(order), f, as.numeric(a), as.numeric(b),
               as.numeric(x0), o, isTRUE(single))
  .finish(raw, on_error, .res)
}

#' Safeguarded Newton and Halley
#'
#' The function f returns c(value, d1) for Newton and c(value, d1, d2) for Halley.
#' @inheritParams roots_bracketed
#' @param x0 Start value inside the bracket.
#' @rdname roots_derivative
#' @export
roots_newton <- function(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL,
                         single = FALSE, on_error = c("stop", "status")) {
  .deriv(1L, f, a, b, x0, xtol, rtol, max_iter, single, on_error[1])
}

#' @rdname roots_derivative
#' @export
roots_halley <- function(f, a, b, x0, xtol = NULL, rtol = NULL, max_iter = NULL,
                         single = FALSE, on_error = c("stop", "status")) {
  .deriv(2L, f, a, b, x0, xtol, rtol, max_iter, single, on_error[1])
}

#' Expand a bracket from its centre
#' @inheritParams roots_bracketed
#' @param factor Growth factor.
#' @param max_steps Largest number of expansion steps.
#' @return List with status, lo, hi, f_lo, f_hi, evaluations.
#' @export
roots_expand_bracket <- function(f, a, b, factor = 1.6, max_steps = 50L, single = FALSE,
                                 on_error = c("stop", "status")) {
  stopifnot(is.function(f))
  on_error <- match.arg(on_error[1], c("stop", "status"))
  raw <- .Call(rm_r_expand, f, as.numeric(a), as.numeric(b), as.numeric(factor),
               as.integer(max_steps), isTRUE(single))
  .finish(raw, on_error, c("lo", "hi", "f_lo", "f_hi", "evaluations"))
}
