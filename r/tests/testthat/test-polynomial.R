# Fixture: tests/fixtures_polynomial/polynomial_roots.tsv, made by tools/oracle; read in place.
poly_fixture <- function() {
  p <- Sys.getenv("RICEMATH_ROOTS_POLY_FIXTURES", "")
  if (!nzchar(p)) {
    for (up in c("../../..", "../../../..", "..")) {
      cand <- file.path(up, "tests", "fixtures_polynomial", "polynomial_roots.tsv")
      if (file.exists(cand)) p <- cand
    }
  }
  if (!nzchar(p)) skip("tests/fixtures_polynomial/polynomial_roots.tsv not found")
  utils::read.delim(p, comment.char = "#", header = TRUE, stringsAsFactors = FALSE,
                    colClasses = "character")
}
nums <- function(s, sep) as.numeric(strsplit(s, sep, fixed = TRUE)[[1]])
# Tolerance of the Rust test: 16 (4 n eps kappa)^(1/mult) + 4 eps |z|.
tol <- function(n, kappa, mult, size) {
  eps <- .Machine$double.eps
  16 * (4 * n * eps * kappa)^(1 / mult) + 4 * eps * size
}
# Every wanted root has an unused computed root within its tolerance.
matches <- function(row, re, im) {
  want <- strsplit(strsplit(row$roots, ";", fixed = TRUE)[[1]], ":", fixed = TRUE)
  kappa <- nums(row$kappa, ";")
  mult <- nums(row$mult, ";")
  n <- length(want)
  used <- rep(FALSE, length(re))
  for (k in seq_len(n)) {
    w <- as.numeric(want[[k]])
    d <- sqrt((re - w[1])^2 + (im - w[2])^2)
    d[used] <- Inf
    j <- which.min(d)
    used[j] <- TRUE
    if (d[j] > tol(n, kappa[k], mult[k], sqrt(sum(w^2)))) return(FALSE)
  }
  TRUE
}
test_that("polynomial functions replay the fixture rows", {
  rows <- poly_fixture()
  expect_gt(nrow(rows), 0)
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    cf <- nums(row$coefficients, ",")
    r <- roots_polynomial(cf)
    expect_true(matches(row, r$re, r$im), info = paste(row$id, "polynomial"))
    b <- roots_polynomial_errors(cf, r$re, r$im)
    expect_length(b$errors, length(cf) - 1L)
    if (length(cf) == 3L) {
      q <- roots_quadratic(cf[3], cf[2], cf[1])
      expect_true(matches(row, q$re, q$im), info = paste(row$id, "quadratic"))
    }
    if (length(cf) == 4L) {
      q <- roots_cubic(cf[4], cf[3], cf[2], cf[1])
      expect_true(matches(row, q$re, q$im), info = paste(row$id, "cubic"))
    }
  }
})
test_that("polynomial work length is 15 for degree 4", {
  expect_equal(roots_polynomial_work_len(4), 15)
})
test_that("invalid input gives an error condition, or a status when asked", {
  expect_error(roots_quadratic(0, 1, 1), class = "ricemath_roots_error")
  e <- roots_quadratic(0, 1, 1, on_error = "status")
  expect_true(e$status != 0L)
  expect_true(nzchar(e$reason))
  expect_error(roots_polynomial(c(1, NaN, 1)), class = "ricemath_roots_error")
})
