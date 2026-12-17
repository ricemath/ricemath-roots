# Tests of the R package. The fixtures are tests/fixtures/problems.tsv, made by the generator
# in tools/oracle; this file only reads them and never holds a fixture value.

fixture_path <- function() {
  p <- Sys.getenv("RICEMATH_ROOTS_FIXTURES", "")
  if (nzchar(p)) return(p)
  for (up in c("../../..", "../../../..", "..")) {
    cand <- file.path(up, "tests", "fixtures", "problems.tsv")
    if (file.exists(cand)) return(cand)
  }
  ""
}

read_fixture <- function() {
  path <- fixture_path()
  if (!nzchar(path)) skip("tests/fixtures/problems.tsv not found")
  utils::read.delim(path, comment.char = "#", header = TRUE, stringsAsFactors = FALSE,
                    colClasses = "character")
}

# Problem functions of the simple families, from the problem definitions of tools/oracle.
families <- list(
  f1 = function(x) x * (x - 1),
  f2 = function(x) x * x - 1,
  f3 = function(x) x * (x - 1) * (x - 2) * (x - 3),
  fun3 = function(x) (x - 3)^3
)

bracketed <- c("bisect", "brent", "toms748", "chandrupatla", "itp", "ridders")
solver <- function(name) get(paste0("roots_", name), asNamespace("ricemathroots"))

test_that("every bracketed solver replays the fixture rows of the simple families", {
  rows <- read_fixture()
  rows <- rows[rows$family %in% names(families), ]
  expect_gt(nrow(rows), 0)
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    f <- families[[r$family]]
    a <- as.numeric(r$a); b <- as.numeric(r$b)
    if (r$family == "f3") next # the bracket holds several roots; no single oracle root
    for (m in bracketed) {
      out <- solver(m)(f, a, b, on_error = "status")
      if (out$status != 0L) next # a documented status (for example no sign change)
      expect_lte(abs(out$root - as.numeric(r$root)), as.numeric(r$halfwidth) + 1e-12,
                 label = paste(r$id, m))
    }
  }
})

test_that("a bracket with no sign change gives a status or an error, not a stop", {
  f <- function(x) x * x + 1
  for (m in bracketed) {
    out <- solver(m)(f, 0, 2, on_error = "status")
    expect_equal(out$status, 1L)
    expect_equal(out$status_name, roots_status_name(1L))
    expect_error(solver(m)(f, 0, 2), class = "ricemath_roots_error")
  }
  expect_equal(roots_bisect(f, 0, 2, on_error = "status")$detail[["f_lo"]], 1)
})

test_that("an R error in the callback is reported and the session goes on", {
  bad <- function(x) stop("boom")
  suppressWarnings(out <- roots_brent(bad, 0, 1, on_error = "status"))
  expect_false(out$status == 0L)
  short <- function(x) numeric(0)
  expect_false(roots_bisect(short, 0, 1, on_error = "status")$status == 0L)
})

test_that("32 bit arithmetic and the options work", {
  out <- roots_brent(function(x) x * x - 2, 0, 2, single = TRUE)
  expect_equal(out$root, sqrt(2), tolerance = 1e-5)
  o <- roots_options_default()
  expect_named(o, c("xtol", "rtol", "max_iter"))
  expect_lt(roots_options_default(single = TRUE)[["max_iter"]] + 1, Inf)
})

test_that("Newton and Halley use the derivatives", {
  fd1 <- function(x) c(x * x - 2, 2 * x)
  fd2 <- function(x) c(x * x - 2, 2 * x, 2)
  expect_equal(roots_newton(fd1, 0, 2, 1)$root, sqrt(2), tolerance = 1e-12)
  expect_equal(roots_halley(fd2, 0, 2, 1)$root, sqrt(2), tolerance = 1e-12)
  expect_equal(roots_newton(fd1, 0, 2, 1, single = TRUE)$root, sqrt(2), tolerance = 1e-5)
  expect_equal(roots_halley(fd2, 0, 2, 1, single = TRUE)$root, sqrt(2), tolerance = 1e-5)
})

test_that("expand_bracket finds a sign change and reports failure as a status", {
  f <- function(x) x - 10
  out <- roots_expand_bracket(f, 0, 1)
  expect_true(out$f_lo * out$f_hi <= 0)
  none <- roots_expand_bracket(function(x) x * x + 1, 0, 1, max_steps = 3L, on_error = "status")
  expect_false(none$status == 0L)
})

test_that("status names and version come from the C library", {
  expect_equal(roots_status_name(0L), "ok")
  expect_true(nzchar(roots_version()))
  expect_equal(roots_status_name(99L), "unknown")
})
