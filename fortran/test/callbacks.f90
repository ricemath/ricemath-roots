module callbacks
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use catalog
  implicit none
contains
  function cb_f(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    type(problem), pointer :: pr
    call c_f_pointer(ctx, pr)
    y = evalf(pr, x)
  end function

  subroutine cb_d1(x, ctx, value, d1) bind(C)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double), intent(out) :: value, d1
    type(problem), pointer :: pr
    real(c_double) :: s
    logical :: ok
    call c_f_pointer(ctx, pr)
    value = evalf(pr, x)
    call derivs(pr, x, d1, s, ok)
  end subroutine

  subroutine cb_d2(x, ctx, value, d1, d2) bind(C)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double), intent(out) :: value, d1, d2
    type(problem), pointer :: pr
    logical :: ok
    call c_f_pointer(ctx, pr)
    value = evalf(pr, x)
    call derivs(pr, x, d1, d2, ok)
  end subroutine

  ! f32 callbacks: the f64 value rounded to f32, which is how the f32 fixtures define f.
  function cb_f32(x, ctx) bind(C) result(y)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float) :: y
    type(problem), pointer :: pr
    call c_f_pointer(ctx, pr)
    y = real(evalf(pr, real(x, dp)), c_float)
  end function

  subroutine cb_d1_f32(x, ctx, value, d1) bind(C)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float), intent(out) :: value, d1
    type(problem), pointer :: pr
    real(dp) :: g1, g2
    logical :: ok
    call c_f_pointer(ctx, pr)
    value = real(evalf(pr, real(x, dp)), c_float)
    call derivs(pr, real(x, dp), g1, g2, ok)
    d1 = real(g1, c_float)
  end subroutine

  subroutine cb_d2_f32(x, ctx, value, d1, d2) bind(C)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float), intent(out) :: value, d1, d2
    type(problem), pointer :: pr
    real(dp) :: g1, g2
    logical :: ok
    call c_f_pointer(ctx, pr)
    value = real(evalf(pr, real(x, dp)), c_float)
    call derivs(pr, real(x, dp), g1, g2, ok)
    d1 = real(g1, c_float)
    d2 = real(g2, c_float)
  end subroutine

  ! Always NaN; a non-null context returns x, so that both arguments are used.
  function cb_nan(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    y = ieee_value(x, ieee_quiet_nan)
    if (c_associated(ctx)) y = x
  end function
end module callbacks
