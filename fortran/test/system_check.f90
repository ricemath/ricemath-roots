! Calls the system solvers of capi/include/ricemath_roots.h through the Fortran binding.
! It compares with the reference roots of tests/systems_data/systems.tsv (read in place) and
! checks the error statuses. Run from the fortran/ directory (fpm test does this).
module system_callbacks
  use, intrinsic :: iso_c_binding
  implicit none
contains
  function rosen(x, out, ctx) bind(C) result(ok)
    real(c_double), intent(in) :: x(*)
    real(c_double), intent(inout) :: out(*)
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: ok
    if (.false.) ok = merge(0, 0, c_associated(ctx))
    out(1) = 10.0_c_double * (x(2) - x(1) * x(1))
    out(2) = 1.0_c_double - x(1)
    ok = 1
  end function
  function rosen_jac(x, out, ctx) bind(C) result(ok)
    real(c_double), intent(in) :: x(*)
    real(c_double), intent(inout) :: out(*)
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: ok
    if (.false.) ok = merge(0, 0, c_associated(ctx))
    out(1) = -20.0_c_double * x(1)
    out(2) = 10.0_c_double
    out(3) = -1.0_c_double
    out(4) = 0.0_c_double
    ok = 1
  end function
  function refuse(x, out, ctx) bind(C) result(ok)
    real(c_double), intent(in) :: x(*)
    real(c_double), intent(inout) :: out(*)
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: ok
    if (.false.) ok = merge(0, 0, c_associated(ctx))
    out(1) = x(1)
    ok = 0
  end function
  function circle32(x, out, ctx) bind(C) result(ok)
    real(c_float), intent(in) :: x(*)
    real(c_float), intent(inout) :: out(*)
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: ok
    if (.false.) ok = merge(0, 0, c_associated(ctx))
    out(1) = x(1) * x(1) + x(2) * x(2) - 4.0_c_float
    out(2) = x(1) * x(2) - 1.0_c_float
    ok = 1
  end function
end module

program system_check
  use, intrinsic :: iso_c_binding
  use ricemath_roots
  use system_callbacks
  implicit none
  integer :: failures, checked

  failures = 0
  checked = 0
  call rosenbrock()
  call circle_f32()
  call invalid_inputs()
  print '(a,i0,a,i0,a)', 'fortran system checks: ', checked, ' run, ', failures, ' failed'
  if (failures > 0) error stop 1

contains

  subroutine expect(ok, msg)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: msg
    checked = checked + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', msg
    end if
  end subroutine

  ! Reads the start point (col 3) and the root (col 5) of a named case from the shared file.
  subroutine reference(name, x0, root)
    character(len=*), intent(in) :: name
    real(c_double), intent(out) :: x0(2), root(2)
    character(len=4000) :: line
    integer :: u, ios, t(4), k
    open (newunit=u, file='../tests/systems_data/systems.tsv', status='old', action='read')
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) error stop 'case not found'
      if (line(1:len(name) + 1) == name // achar(9)) exit
    end do
    close (u)
    t(1) = index(line, achar(9))
    do k = 2, 4
      t(k) = t(k - 1) + index(line(t(k - 1) + 1:), achar(9))
    end do
    call numbers(line(t(2) + 1:t(3) - 1), x0)
    call numbers(line(t(4) + 1:), root)
  end subroutine

  subroutine numbers(text, v)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(2)
    character(len=len(text)) :: copy
    integer :: k
    copy = text
    do k = 1, len(copy)
      if (copy(k:k) == ';') copy(k:k) = ' '
    end do
    read (copy, *) v
  end subroutine

  subroutine rosenbrock()
    type(rm_roots_system_options) :: opt
    type(rm_roots_system_result) :: res
    type(rm_roots_error) :: err
    real(c_double) :: x0(2), root(2), x(2), fx(2), work(30)
    integer(c_int32_t) :: st
    call reference('rosenbrock', x0, root)
    st = rm_roots_system_options_default(opt)
    call expect(st == RM_ROOTS_OK, 'default options')
    call expect(rm_roots_system_work_len(2_c_int32_t) == 30, 'work length')
    x = x0
    st = rm_roots_solve_system(c_funloc(rosen), c_null_ptr, 2_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_OK, 'rosenbrock status')
    call expect(maxval(abs(x - root)) < 1.0e-9_c_double, 'rosenbrock root')
    x = x0
    st = rm_roots_solve_system_with_jacobian(c_funloc(rosen), c_funloc(rosen_jac), c_null_ptr, &
                                             2_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_OK, 'rosenbrock jacobian status')
    call expect(maxval(abs(x - root)) < 1.0e-9_c_double, 'rosenbrock jacobian root')
    call expect(res%jacobian_evaluations > 0, 'jacobian calls counted')
  end subroutine

  subroutine circle_f32()
    type(rm_roots_system_options_f32) :: opt
    type(rm_roots_system_result_f32) :: res
    type(rm_roots_error_f32) :: err
    real(c_double) :: x0(2), root(2)
    real(c_float) :: x(2), fx(2), work(30)
    integer(c_int32_t) :: st
    call reference('circle_hyperbola', x0, root)
    st = rm_roots_system_options_default_f32(opt)
    x = real(x0, c_float)
    st = rm_roots_solve_system_f32(c_funloc(circle32), c_null_ptr, 2_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_OK, 'circle f32 status')
    call expect(maxval(abs(real(x, c_double) - root)) < 1.0e-3_c_double, 'circle f32 root')
  end subroutine

  subroutine invalid_inputs()
    type(rm_roots_system_options) :: opt
    type(rm_roots_system_result) :: res
    type(rm_roots_error) :: err
    real(c_double) :: x(2), fx(2), work(30)
    integer(c_int32_t) :: st
    st = rm_roots_system_options_default(opt)
    x = 1.0_c_double
    st = rm_roots_solve_system(c_funloc(refuse), c_null_ptr, 2_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_INVALID_INPUT .and. err%status == st, 'refused point')
    st = rm_roots_solve_system(c_funloc(rosen), c_null_ptr, 0_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_INVALID_INPUT, 'n = 0')
    st = rm_roots_solve_system(c_null_funptr, c_null_ptr, 2_c_int32_t, x, fx, opt, work, 30_c_int32_t, res, err)
    call expect(st == RM_ROOTS_NULL_POINTER, 'null callback')
  end subroutine
end program system_check
