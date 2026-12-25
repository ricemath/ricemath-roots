! Fortran binding of the C library of capi/ (header capi/include/ricemath_roots.h).
! Every routine is a direct bind(C) interface; the status code is the function result.
! Generated once from the header; edit by hand from here.
module ricemath_roots
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: RM_ROOTS_OK, RM_ROOTS_NO_SIGN_CHANGE, RM_ROOTS_NON_FINITE_VALUE
  public :: RM_ROOTS_INVALID_INPUT, RM_ROOTS_ITERATION_LIMIT, RM_ROOTS_NULL_POINTER
  public :: RM_ROOTS_PANIC, RM_ROOTS_UNKNOWN_ERROR
  public :: RM_ROOTS_STOP_NONE, RM_ROOTS_STOP_EXACT_ZERO, RM_ROOTS_STOP_TOLERANCE
  public :: RM_ROOTS_STOP_NO_PROGRESS
  public :: rm_roots_options, rm_roots_options_f32, rm_roots_result, rm_roots_result_f32
  public :: rm_roots_bracket, rm_roots_bracket_f32, rm_roots_error, rm_roots_error_f32
  public :: rm_status_name, rm_version
  public :: rm_roots_refined
  public :: rm_roots_count_real_roots
  public :: rm_roots_count_positive_roots
  public :: rm_roots_count_negative_roots
  public :: rm_roots_has_multiple_root
  public :: rm_roots_sign_changes
  public :: rm_roots_root_bound
  public :: rm_roots_count_real_roots_rational
  public :: rm_roots_count_real_roots_in
  public :: rm_roots_count_real_roots_in_rational
  public :: rm_roots_isolate_real_roots
  public :: rm_roots_refine_real_roots
  public :: rm_roots_real_roots
  public :: rm_roots_options_default
  public :: rm_roots_options_default_f32
  public :: rm_roots_bisect
  public :: rm_roots_bisect_f32
  public :: rm_roots_brent
  public :: rm_roots_brent_f32
  public :: rm_roots_toms748
  public :: rm_roots_toms748_f32
  public :: rm_roots_chandrupatla
  public :: rm_roots_chandrupatla_f32
  public :: rm_roots_itp
  public :: rm_roots_itp_f32
  public :: rm_roots_ridders
  public :: rm_roots_ridders_f32
  public :: rm_roots_newton
  public :: rm_roots_newton_f32
  public :: rm_roots_halley
  public :: rm_roots_halley_f32
  public :: rm_roots_expand_bracket
  public :: rm_roots_expand_bracket_f32
  public :: rm_roots_bisect_detail
  public :: rm_roots_bisect_detail_f32
  public :: rm_roots_brent_detail
  public :: rm_roots_brent_detail_f32
  public :: rm_roots_toms748_detail
  public :: rm_roots_toms748_detail_f32
  public :: rm_roots_chandrupatla_detail
  public :: rm_roots_chandrupatla_detail_f32
  public :: rm_roots_itp_detail
  public :: rm_roots_itp_detail_f32
  public :: rm_roots_ridders_detail
  public :: rm_roots_ridders_detail_f32
  public :: rm_roots_newton_detail
  public :: rm_roots_newton_detail_f32
  public :: rm_roots_halley_detail
  public :: rm_roots_halley_detail_f32
  public :: rm_roots_expand_bracket_detail
  public :: rm_roots_expand_bracket_detail_f32
  public :: rm_roots_status_name
  public :: rm_roots_quadratic
  public :: rm_roots_cubic
  public :: rm_roots_polynomial
  public :: rm_roots_polynomial_errors
  public :: rm_roots_quadratic_f32
  public :: rm_roots_cubic_f32
  public :: rm_roots_polynomial_f32
  public :: rm_roots_polynomial_errors_f32
  public :: rm_roots_polynomial_work_len
  public :: rm_roots_version
  public :: RM_ROOTS_MAX_UNKNOWNS
  public :: rm_roots_system_options, rm_roots_system_options_f32
  public :: rm_roots_system_result, rm_roots_system_result_f32
  public :: rm_roots_system_work_len
  public :: rm_roots_system_options_default, rm_roots_system_options_default_f32
  public :: rm_roots_solve_system, rm_roots_solve_system_f32
  public :: rm_roots_solve_system_with_jacobian, rm_roots_solve_system_with_jacobian_f32

  integer(c_int32_t), parameter :: RM_ROOTS_OK = 0, RM_ROOTS_NO_SIGN_CHANGE = 1
  integer(c_int32_t), parameter :: RM_ROOTS_NON_FINITE_VALUE = 2, RM_ROOTS_INVALID_INPUT = 3
  integer(c_int32_t), parameter :: RM_ROOTS_ITERATION_LIMIT = 4, RM_ROOTS_NULL_POINTER = 5
  integer(c_int32_t), parameter :: RM_ROOTS_PANIC = 6, RM_ROOTS_UNKNOWN_ERROR = 7
  integer(c_int32_t), parameter :: RM_ROOTS_STOP_NONE = 0, RM_ROOTS_STOP_EXACT_ZERO = 1
  integer(c_int32_t), parameter :: RM_ROOTS_STOP_TOLERANCE = 2, RM_ROOTS_STOP_NO_PROGRESS = 3

  type, bind(C) :: rm_roots_options
    real(c_double) :: xtol, rtol
    integer(c_int32_t) :: max_iter
  end type
  type, bind(C) :: rm_roots_options_f32
    real(c_float) :: xtol, rtol
    integer(c_int32_t) :: max_iter
  end type
  type, bind(C) :: rm_roots_result
    real(c_double) :: root, value, lo, hi
    integer(c_int32_t) :: iterations, evaluations, stop
  end type
  type, bind(C) :: rm_roots_result_f32
    real(c_float) :: root, value, lo, hi
    integer(c_int32_t) :: iterations, evaluations, stop
  end type
  type, bind(C) :: rm_roots_bracket
    real(c_double) :: lo, hi, f_lo, f_hi
    integer(c_int32_t) :: evaluations
  end type
  type, bind(C) :: rm_roots_bracket_f32
    real(c_float) :: lo, hi, f_lo, f_hi
    integer(c_int32_t) :: evaluations
  end type
  type, bind(C) :: rm_roots_error
    integer(c_int32_t) :: status
    real(c_double) :: x, value, lo, hi, f_lo, f_hi
    character(kind=c_char) :: reason(64)
  end type
  type, bind(C) :: rm_roots_error_f32
    integer(c_int32_t) :: status
    real(c_float) :: x, value, lo, hi, f_lo, f_hi
    character(kind=c_char) :: reason(64)
  end type

<<<<<<< HEAD
  ! Result of refine_real_roots and real_roots: a root and the width of its final interval.
  type, bind(C) :: rm_roots_refined
    real(c_double) :: root, width
  end type

=======
  integer(c_int32_t), parameter :: RM_ROOTS_MAX_UNKNOWNS = 50

  ! System solvers: the callback reads n values at x, writes n residuals (or the row-major n*n
  ! Jacobian) at out, and returns nonzero; it returns 0 to refuse the point.
  type, bind(C) :: rm_roots_system_options
    real(c_double) :: f_tol, x_tol
    integer(c_int32_t) :: max_evals
    type(c_ptr) :: scale, step
  end type
  type, bind(C) :: rm_roots_system_options_f32
    real(c_float) :: f_tol, x_tol
    integer(c_int32_t) :: max_evals
    type(c_ptr) :: scale, step
  end type
  type, bind(C) :: rm_roots_system_result
    real(c_double) :: residual, condition
    integer(c_int32_t) :: iterations, evaluations, jacobian_evaluations, stop
  end type
  type, bind(C) :: rm_roots_system_result_f32
    real(c_float) :: residual, condition
    integer(c_int32_t) :: iterations, evaluations, jacobian_evaluations, stop
  end type

  interface
    function rm_roots_system_work_len(n) bind(C, name="rm_roots_system_work_len") result(len)
      import
      integer(c_int32_t), value :: n
      integer(c_int32_t) :: len
    end function
    function rm_roots_system_options_default(out) bind(C, name="rm_roots_system_options_default") &
        result(status)
      import
      type(rm_roots_system_options), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_system_options_default_f32(out) &
        bind(C, name="rm_roots_system_options_default_f32") result(status)
      import
      type(rm_roots_system_options_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_solve_system(f, ctx, n, x, fx, options, work, work_len, out, detail) &
        bind(C, name="rm_roots_solve_system") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: n
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: fx(*)
      type(rm_roots_system_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_int32_t), value :: work_len
      type(rm_roots_system_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_solve_system_f32(f, ctx, n, x, fx, options, work, work_len, out, detail) &
        bind(C, name="rm_roots_solve_system_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: n
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: fx(*)
      type(rm_roots_system_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_int32_t), value :: work_len
      type(rm_roots_system_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_solve_system_with_jacobian(f, jac, ctx, n, x, fx, options, work, work_len, &
        out, detail) bind(C, name="rm_roots_solve_system_with_jacobian") result(status)
      import
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: n
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: fx(*)
      type(rm_roots_system_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_int32_t), value :: work_len
      type(rm_roots_system_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_solve_system_with_jacobian_f32(f, jac, ctx, n, x, fx, options, work, &
        work_len, out, detail) bind(C, name="rm_roots_solve_system_with_jacobian_f32") &
        result(status)
      import
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: n
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: fx(*)
      type(rm_roots_system_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_int32_t), value :: work_len
      type(rm_roots_system_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
  end interface

>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
  interface
    function rm_roots_options_default(out) bind(C, name="rm_roots_options_default") result(status)
      import
      type(rm_roots_options), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_options_default_f32(out) bind(C, name="rm_roots_options_default_f32") result(status)
      import
      type(rm_roots_options_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_bisect(f, ctx, a, b, options, out) bind(C, name="rm_roots_bisect") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_bisect_f32(f, ctx, a, b, options, out) &
      bind(C, name="rm_roots_bisect_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_brent(f, ctx, a, b, options, out) bind(C, name="rm_roots_brent") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_brent_f32(f, ctx, a, b, options, out) bind(C, name="rm_roots_brent_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_toms748(f, ctx, a, b, options, out) bind(C, name="rm_roots_toms748") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_toms748_f32(f, ctx, a, b, options, out) &
      bind(C, name="rm_roots_toms748_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_chandrupatla(f, ctx, a, b, options, out) &
      bind(C, name="rm_roots_chandrupatla") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_chandrupatla_f32(f, ctx, a, b, options, out) &
      bind(C, name="rm_roots_chandrupatla_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_itp(f, ctx, a, b, options, out) bind(C, name="rm_roots_itp") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_itp_f32(f, ctx, a, b, options, out) bind(C, name="rm_roots_itp_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_ridders(f, ctx, a, b, options, out) bind(C, name="rm_roots_ridders") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_ridders_f32(f, ctx, a, b, options, out) &
      bind(C, name="rm_roots_ridders_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_newton(f, ctx, a, b, x0, options, out) bind(C, name="rm_roots_newton") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x0
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_newton_f32(f, ctx, a, b, x0, options, out) &
      bind(C, name="rm_roots_newton_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x0
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_halley(f, ctx, a, b, x0, options, out) bind(C, name="rm_roots_halley") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x0
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_halley_f32(f, ctx, a, b, x0, options, out) &
      bind(C, name="rm_roots_halley_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x0
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_expand_bracket(f, ctx, a, b, factor, max_steps, out) &
      bind(C, name="rm_roots_expand_bracket") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: factor
      integer(c_int32_t), value :: max_steps
      type(rm_roots_bracket), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_expand_bracket_f32(f, ctx, a, b, factor, max_steps, out) &
      bind(C, name="rm_roots_expand_bracket_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: factor
      integer(c_int32_t), value :: max_steps
      type(rm_roots_bracket_f32), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
    function rm_roots_bisect_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_bisect_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_bisect_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_bisect_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_brent_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_brent_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_brent_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_brent_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_toms748_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_toms748_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_toms748_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_toms748_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_chandrupatla_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_chandrupatla_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_chandrupatla_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_chandrupatla_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_itp_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_itp_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_itp_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_itp_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_ridders_detail(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_ridders_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_ridders_detail_f32(f, ctx, a, b, options, out, detail) &
      bind(C, name="rm_roots_ridders_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_newton_detail(f, ctx, a, b, x0, options, out, detail) &
      bind(C, name="rm_roots_newton_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x0
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_newton_detail_f32(f, ctx, a, b, x0, options, out, detail) &
      bind(C, name="rm_roots_newton_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x0
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_halley_detail(f, ctx, a, b, x0, options, out, detail) &
      bind(C, name="rm_roots_halley_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x0
      type(rm_roots_options), intent(in) :: options
      type(rm_roots_result), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_halley_detail_f32(f, ctx, a, b, x0, options, out, detail) &
      bind(C, name="rm_roots_halley_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x0
      type(rm_roots_options_f32), intent(in) :: options
      type(rm_roots_result_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_expand_bracket_detail(f, ctx, a, b, factor, max_steps, out, detail) &
      bind(C, name="rm_roots_expand_bracket_detail") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: factor
      integer(c_int32_t), value :: max_steps
      type(rm_roots_bracket), intent(inout) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_expand_bracket_detail_f32(f, ctx, a, b, factor, max_steps, out, detail) &
      bind(C, name="rm_roots_expand_bracket_detail_f32") result(status)
      import
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: factor
      integer(c_int32_t), value :: max_steps
      type(rm_roots_bracket_f32), intent(inout) :: out
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_status_name(status) bind(C, name="rm_roots_status_name") result(p)
      import
      integer(c_int32_t), value :: status
      type(c_ptr) :: p
    end function
    function rm_roots_version() bind(C, name="rm_roots_version") result(p)
      import
      type(c_ptr) :: p
    end function
<<<<<<< HEAD
    function rm_roots_count_real_roots(c, n, out, detail) &
      bind(C, name="rm_roots_count_real_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_count_positive_roots(c, n, out, detail) &
      bind(C, name="rm_roots_count_positive_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_count_negative_roots(c, n, out, detail) &
      bind(C, name="rm_roots_count_negative_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_has_multiple_root(c, n, out, detail) &
      bind(C, name="rm_roots_has_multiple_root") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_sign_changes(c, n, out, detail) bind(C, name="rm_roots_sign_changes") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_root_bound(c, n, out, detail) bind(C, name="rm_roots_root_bound") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_count_real_roots_rational(num, num_n, den, den_n, out, detail) &
      bind(C, name="rm_roots_count_real_roots_rational") result(status)
      import
      integer(c_int64_t), intent(in) :: num(*)
      integer(c_size_t), value :: num_n
      integer(c_int64_t), intent(in) :: den(*)
      integer(c_size_t), value :: den_n
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_count_real_roots_in(c, n, a_num, a_den, b_num, b_den, out, detail) &
      bind(C, name="rm_roots_count_real_roots_in") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), value :: a_num, a_den, b_num, b_den
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_count_real_roots_in_rational(num, num_n, den, den_n, a_num, a_den, b_num, b_den, out, detail) &
      bind(C, name="rm_roots_count_real_roots_in_rational") result(status)
      import
      integer(c_int64_t), intent(in) :: num(*)
      integer(c_size_t), value :: num_n
      integer(c_int64_t), intent(in) :: den(*)
      integer(c_size_t), value :: den_n
      integer(c_int64_t), value :: a_num, a_den, b_num, b_den
      integer(c_int32_t), intent(out) :: out
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_isolate_real_roots(c, n, pairs, cap, count, detail) &
      bind(C, name="rm_roots_isolate_real_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: pairs(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(out) :: count
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_refine_real_roots(c, n, pairs, m, tolerance, out, cap, count, detail) &
      bind(C, name="rm_roots_refine_real_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: pairs(*)
      integer(c_size_t), value :: m
      real(c_double), value :: tolerance
      type(rm_roots_refined), intent(out) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(out) :: count
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_real_roots(c, n, out, cap, count, detail) &
      bind(C, name="rm_roots_real_roots") result(status)
      import
      integer(c_int64_t), intent(in) :: c(*)
      integer(c_size_t), value :: n
      type(rm_roots_refined), intent(out) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(out) :: count
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
=======
    function rm_roots_quadratic(a, b, c, re, im, detail) bind(C, name="rm_roots_quadratic") result(status)
      import
      real(c_double), value :: a, b, c
      real(c_double), intent(out) :: re(*), im(*)
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_cubic(a, b, c, d, re, im, detail) bind(C, name="rm_roots_cubic") result(status)
      import
      real(c_double), value :: a, b, c, d
      real(c_double), intent(out) :: re(*), im(*)
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_polynomial(coefficients, count, re, im, work, work_len, max_iter, sweeps, detail) &
      bind(C, name="rm_roots_polynomial") result(status)
      import
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: count
      real(c_double), intent(out) :: re(*), im(*)
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int32_t), value :: max_iter
      integer(c_int32_t), intent(out) :: sweeps
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_polynomial_errors(coefficients, count, re, im, errors, detail) &
      bind(C, name="rm_roots_polynomial_errors") result(status)
      import
      real(c_double), intent(in) :: coefficients(*), re(*), im(*)
      integer(c_size_t), value :: count
      real(c_double), intent(out) :: errors(*)
      type(rm_roots_error), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_quadratic_f32(a, b, c, re, im, detail) bind(C, name="rm_roots_quadratic_f32") result(status)
      import
      real(c_float), value :: a, b, c
      real(c_float), intent(out) :: re(*), im(*)
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_cubic_f32(a, b, c, d, re, im, detail) bind(C, name="rm_roots_cubic_f32") result(status)
      import
      real(c_float), value :: a, b, c, d
      real(c_float), intent(out) :: re(*), im(*)
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_polynomial_f32(coefficients, count, re, im, work, work_len, max_iter, sweeps, detail) &
      bind(C, name="rm_roots_polynomial_f32") result(status)
      import
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: count
      real(c_float), intent(out) :: re(*), im(*)
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int32_t), value :: max_iter
      integer(c_int32_t), intent(out) :: sweeps
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_polynomial_errors_f32(coefficients, count, re, im, errors, detail) &
      bind(C, name="rm_roots_polynomial_errors_f32") result(status)
      import
      real(c_float), intent(in) :: coefficients(*), re(*), im(*)
      integer(c_size_t), value :: count
      real(c_float), intent(out) :: errors(*)
      type(rm_roots_error_f32), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_roots_polynomial_work_len(degree) bind(C, name="rm_roots_polynomial_work_len") result(n)
      import
      integer(c_size_t), value :: degree
      integer(c_size_t) :: n
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
    end function
  end interface

contains

  !> Copies a nul-terminated C string into a Fortran string.
  function c_to_f(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n, i
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [256])
    n = 0
    do while (n < 256)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function

  !> The static name of a status code, as a Fortran string.
  function rm_status_name(status) result(s)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: s
    s = c_to_f(rm_roots_status_name(status))
  end function

  !> The version string of the C library.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = c_to_f(rm_roots_version())
  end function

end module ricemath_roots
