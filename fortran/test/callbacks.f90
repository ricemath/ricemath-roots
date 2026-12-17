module callbacks
  use, intrinsic :: iso_c_binding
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

  function cb_f32(x, ctx) bind(C) result(y)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float) :: y
    y = x*x - 1.0_c_float
    if (.not. c_associated(ctx)) y = y + 0.0_c_float
  end function

  function cb_nan(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    y = 0.0_c_double
    y = y/y
    if (.not. c_associated(ctx)) y = y + 0.0_c_double
  end function
end module callbacks
