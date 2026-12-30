# Reference data: tests/systems_data/systems.tsv, read in place (made by tools/oracle/gen_systems.py).
systems_path <- function() {
  for (up in c("../../..", "../../../..", "..")) {
    cand <- file.path(up, "tests", "systems_data", "systems.tsv")
    if (file.exists(cand)) return(cand)
  }
  skip("tests/systems_data/systems.tsv not found")
}
column <- function(name, col) {
  rows <- strsplit(readLines(systems_path()), "\t", fixed = TRUE)
  row <- Filter(function(r) r[1] == name, rows)[[1]]
  as.numeric(strsplit(row[col], ";", fixed = TRUE)[[1]])
}
rosen <- function(x) c(10 * (x[2] - x[1]^2), 1 - x[1])
rosen_jac <- function(x) c(-20 * x[1], 10, -1, 0)
test_that("the Rosenbrock system matches the reference root, with and without a Jacobian", {
  x0 <- column("rosenbrock", 3); root <- column("rosenbrock", 5)
  a <- ricemathroots::roots_solve_system(rosen, x0)
  b <- ricemathroots::roots_solve_system_with_jacobian(rosen, rosen_jac, x0)
  expect_lt(max(abs(a$x - root)), 1e-9)
  expect_lt(max(abs(b$x - root)), 1e-9)
  expect_gt(b$jacobian_evaluations, 0)
})
test_that("the float form matches the reference within 1e-3", {
  circle <- function(x) c(x[1]^2 + x[2]^2 - 4, x[1] * x[2] - 1)
  r <- ricemathroots::roots_solve_system(circle, column("circle_hyperbola", 3), single = TRUE)
  expect_lt(max(abs(r$x - column("circle_hyperbola", 5))), 1e-3)
})
test_that("invalid input and callback errors do not cross the C call", {
  expect_error(ricemathroots::roots_solve_system(rosen, numeric(0)), class = "ricemath_roots_error")
  expect_error(ricemathroots::roots_solve_system(function(x) NULL, c(1, 1)), class = "ricemath_roots_error")
  expect_error(ricemathroots::roots_solve_system(function(x) stop("boom"), c(1, 1)),
               class = "ricemath_roots_error")
  r <- ricemathroots::roots_solve_system(function(x) stop("boom"), c(1, 1), on_error = "status")
  expect_equal(r$status, 3L)
  expect_equal(ricemathroots::roots_system_work_len(2), 30L)
})
