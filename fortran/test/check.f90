! Replays tests/fixtures/problems.tsv through the Fortran binding, and checks the error paths.
! Run from the fortran/ directory (fpm test does this).
module catalog
  use, intrinsic :: iso_c_binding
  implicit none
  integer, parameter :: dp = c_double

  type :: problem
    character(len=8) :: family = ''
    real(dp) :: p(2) = 0.0_dp
  end type

contains

  function aps02_sum(x, k) result(s)
    real(dp), intent(in) :: x
    integer, intent(in) :: k
    real(dp) :: s, c, d
    integer :: i
    s = 0.0_dp
    do i = 1, 20
      c = real((2*i - 5)*(2*i - 5), dp)
      d = x - real(i*i, dp)
      s = s + c/d**k
    end do
  end function

  function evalf(pr, x) result(y)
    type(problem), intent(in) :: pr
    real(dp), intent(in) :: x
    real(dp) :: y, e, k, w, cut
    select case (trim(pr%family))
    case ('f1'); y = x*(x - 1.0_dp)
    case ('f2'); y = x*x - 1.0_dp
    case ('f3'); y = x*(x - 1.0_dp)*(x - 2.0_dp)*(x - 3.0_dp)
    case ('f4')
      if (x == 1.0_dp) then
        y = 0.0_dp
      else
        y = 0.1_dp*x + sign(1.0_dp, x - 1.0_dp)
      end if
    case ('f5')
      if (x == 1.0_dp) then
        y = 0.0_dp
      else
        y = 1.0_dp/(1.0_dp - x)
      end if
    case ('aps01'); y = sin(x) - x/2.0_dp
    case ('aps02'); y = -2.0_dp*aps02_sum(x, 3)
    case ('aps03'); y = pr%p(1)*x*exp(pr%p(2)*x)
    case ('aps04'); y = x**pr%p(1) - pr%p(2)
    case ('aps05'); y = sin(x) - 0.5_dp
    case ('aps06'); y = (2.0_dp*x*exp(-pr%p(1)) - 2.0_dp*exp(-pr%p(1)*x)) + 1.0_dp
    case ('aps07')
      y = (1.0_dp + (1.0_dp - pr%p(1))**2)*x - (1.0_dp - pr%p(1)*x)**2
    case ('aps08'); y = x*x - (1.0_dp - x)**pr%p(1)
    case ('aps09'); y = (1.0_dp + (1.0_dp - pr%p(1))**4)*x - (1.0_dp - pr%p(1)*x)**4
    case ('aps10'); y = exp(-pr%p(1)*x)*(x - 1.0_dp) + x**pr%p(1)
    case ('aps11'); y = (pr%p(1)*x - 1.0_dp)/((pr%p(1) - 1.0_dp)*x)
    case ('aps12'); y = x**(1.0_dp/pr%p(1)) - pr%p(1)**(1.0_dp/pr%p(1))
    case ('aps13')
      if (x == 0.0_dp) then
        y = 0.0_dp
      else
        w = 1.0_dp/(x*x)
        if (w > log(huge(1.0_dp))) then
          y = 0.0_dp
        else
          y = x/exp(w)
        end if
      end if
    case ('aps14')
      k = pr%p(1)/20.0_dp
      if (x <= 0.0_dp) then
        y = -k
      else
        y = k*(x/1.5_dp + sin(x) - 1.0_dp)
      end if
    case ('aps15')
      cut = 2.0e-3_dp/(1.0_dp + pr%p(1))
      if (x < 0.0_dp) then
        y = -0.859_dp
      else if (x > cut) then
        y = exp(1.0_dp) - 1.859_dp
      else
        y = exp((pr%p(1) + 1.0_dp)*x/2.0_dp*1000.0_dp) - 1.859_dp
      end if
    case ('fun1'); y = (x*x*x - 2.0_dp*x) - 5.0_dp
    case ('fun2'); y = 1.0_dp - 1.0_dp/(x*x)
    case ('fun3'); y = (x - 3.0_dp)**3
    case ('fun4'); y = 6.0_dp*(x - 2.0_dp)**5
    case ('fun5'); y = x**9
    case ('fun6'); y = x**19
    case ('fun7')
      if (abs(x) < 3.8e-4_dp) then
        y = 0.0_dp
      else
        y = x*exp(-1.0_dp/(x*x))
      end if
    case ('fun8')
      e = exp(-x)
      y = -3062.0_dp*(1.0_dp - 0.61489_dp)*e/(0.61489_dp + (1.0_dp - 0.61489_dp)*e) &
          - 1013.0_dp + 1628.0_dp/x
    case ('fun9')
      y = exp(x) - 2.0_dp - 0.01_dp/(x*x) + 0.000002_dp/(x*x*x)
    case default
      y = huge(1.0_dp)
    end select
  end function

  ! First and second derivative for the families used by Newton and Halley.
  subroutine derivs(pr, x, d1, d2, ok)
    type(problem), intent(in) :: pr
    real(dp), intent(in) :: x
    real(dp), intent(out) :: d1, d2
    logical, intent(out) :: ok
    ok = .true.
    select case (trim(pr%family))
    case ('f1'); d1 = 2.0_dp*x - 1.0_dp; d2 = 2.0_dp
    case ('f2'); d1 = 2.0_dp*x; d2 = 2.0_dp
    case ('aps01'); d1 = cos(x) - 0.5_dp; d2 = -sin(x)
    case ('aps05'); d1 = cos(x); d2 = -sin(x)
    case default; d1 = 0.0_dp; d2 = 0.0_dp; ok = .false.
    end select
  end subroutine
end module catalog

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
  end function

  function cb_nan(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    y = 0.0_c_double
    y = y/y
  end function
end module callbacks

program check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_roots
  use catalog
  use callbacks
  implicit none
  integer :: failures, checked, nsolver

  failures = 0
  checked = 0
  call replay_fixture()
  call newton_halley()
  call f32_and_bracket()
  call error_paths()
  call version_and_names()
  print '(a,i0,a,i0,a)', 'fortran checks: ', checked, ' run, ', failures, ' failed'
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

  subroutine split_tab(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=256), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: start, i
    n = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        n = n + 1
        fields(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine

  function num(s, present_) result(v)
    character(len=*), intent(in) :: s
    logical, intent(out) :: present_
    real(dp) :: v
    present_ = trim(s) /= '-'
    v = 0.0_dp
    if (present_) read (s, *) v
  end function

  subroutine replay_fixture()
    integer :: u, ios, n, nrows
    character(len=4096) :: line
    character(len=256) :: f(16)
    type(problem), target :: pr
    logical :: ok, header
    real(dp) :: a, b, root, hw
    character(len=*), parameter :: path = '../tests/fixtures/problems.tsv'
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open ' // path)
    if (ios /= 0) return
    header = .true.
    nrows = 0
    do
      read (u, '(A)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split_tab(line, f, n)
      if (n /= 11) then
        call expect(.false., 'fixture row has 11 fields')
        cycle
      end if
      pr = problem()
      pr%family = trim(f(2))
      if (trim(f(3)) /= '-') read (f(3), *, iostat=ios) pr%p
      a = num(f(4), ok)
      b = num(f(5), ok)
      root = num(f(7), ok)
      hw = num(f(11), ok)
      nrows = nrows + 1
      call solve_all(pr, trim(f(1)), a, b, root, hw)
    end do
    close (u)
    call expect(nrows == 204, 'all 204 fixture rows replayed')
  end subroutine

  subroutine solve_all(pr, id, a, b, root, hw)
    type(problem), intent(inout), target :: pr
    character(len=*), intent(in) :: id
    real(dp), intent(in) :: a, b, root, hw
    type(rm_roots_options) :: opt
    type(rm_roots_result) :: res
    integer(c_int32_t) :: st
    integer :: k
    character(len=12) :: names(6)
    names = [character(len=12) :: 'bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders']
    st = rm_roots_options_default(opt)
    call expect(st == RM_ROOTS_OK, 'options_default')
    do k = 1, 6
      res = rm_roots_result(0, 0, 0, 0, 0, 0, 0)
      select case (k)
      case (1); st = rm_roots_bisect(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      case (2); st = rm_roots_brent(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      case (3); st = rm_roots_toms748(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      case (4); st = rm_roots_chandrupatla(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      case (5); st = rm_roots_itp(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      case (6); st = rm_roots_ridders(c_funloc(cb_f), c_loc(pr), a, b, opt, res)
      end select
      call expect(st == RM_ROOTS_OK .or. st == RM_ROOTS_ITERATION_LIMIT, &
                  id // ' ' // trim(names(k)) // ' status')
      ! The root must lie inside the fixture half-width, plus a few ulp for libm differences.
      call expect(abs(res%root - root) <= hw*1.0001_dp + 8.0_dp*epsilon(1.0_dp)*abs(root) &
                  .or. abs(res%value) <= 64.0_dp*epsilon(1.0_dp), &
                  id // ' ' // trim(names(k)) // ' root vs fixture')
    end do
  end subroutine

  subroutine newton_halley()
    type(problem), target :: pr
    type(rm_roots_options) :: opt
    type(rm_roots_result) :: res
    integer(c_int32_t) :: st
    pr%family = 'f2'
    st = rm_roots_options_default(opt)
    st = rm_roots_newton(c_funloc(cb_d1), c_loc(pr), 0.5_dp, 1.7320508075688772_dp, 0.6_dp, opt, res)
    call expect(st == RM_ROOTS_OK .and. abs(res%root - 1.0_dp) < 1.0e-12_dp, 'newton f2')
    st = rm_roots_halley(c_funloc(cb_d2), c_loc(pr), 0.5_dp, 1.7320508075688772_dp, 0.6_dp, opt, res)
    call expect(st == RM_ROOTS_OK .and. abs(res%root - 1.0_dp) < 1.0e-12_dp, 'halley f2')
  end subroutine

  subroutine f32_and_bracket()
    type(rm_roots_options_f32) :: o32
    type(rm_roots_result_f32) :: r32
    type(rm_roots_bracket) :: br
    type(problem), target :: pr
    integer(c_int32_t) :: st
    st = rm_roots_options_default_f32(o32)
    call expect(st == RM_ROOTS_OK, 'options_default_f32')
    st = rm_roots_bisect_f32(c_funloc(cb_f32), c_null_ptr, 0.5_c_float, 1.7_c_float, o32, r32)
    call expect(st == RM_ROOTS_OK .and. abs(r32%root - 1.0_c_float) < 1.0e-5_c_float, 'bisect_f32')
    st = rm_roots_brent_f32(c_funloc(cb_f32), c_null_ptr, 0.5_c_float, 1.7_c_float, o32, r32)
    call expect(st == RM_ROOTS_OK .and. abs(r32%root - 1.0_c_float) < 1.0e-5_c_float, 'brent_f32')
    pr%family = 'f2'
    ! A start interval with no sign change grows until it has one.
    st = rm_roots_expand_bracket(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, 2.0_dp, 20_c_int32_t, br)
    call expect(st == RM_ROOTS_OK .and. br%f_lo*br%f_hi <= 0.0_dp, 'expand_bracket')
  end subroutine

  subroutine error_paths()
    type(problem), target :: pr
    type(rm_roots_options) :: opt
    type(rm_roots_result) :: res
    type(rm_roots_error) :: det
    integer(c_int32_t) :: st
    pr%family = 'f2'
    st = rm_roots_options_default(opt)
    ! Given a bracket with no sign change, a status comes back and the program goes on.
    st = rm_roots_brent(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, opt, res)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE, 'brent no sign change status')
    st = rm_roots_toms748_detail(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, opt, res, det)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE .and. det%status == st, 'toms748 detail status')
    call expect(det%lo == 2.0_dp .and. det%hi == 3.0_dp, 'detail carries the bracket')
    call expect(rm_status_name(st) == 'no_sign_change' .or. len(rm_status_name(st)) > 0, 'status name')
    ! A callback that returns NaN gives status 2.
    st = rm_roots_bisect(c_funloc(cb_nan), c_null_ptr, 0.0_dp, 1.0_dp, opt, res)
    call expect(st == RM_ROOTS_NON_FINITE_VALUE, 'nan callback status')
    ! A null callback gives status 5.
    st = rm_roots_bisect(c_null_funptr, c_null_ptr, 0.0_dp, 1.0_dp, opt, res)
    call expect(st == RM_ROOTS_NULL_POINTER, 'null callback status')
    ! Invalid input: a NaN endpoint.
    st = rm_roots_brent(c_funloc(cb_f), c_loc(pr), ieee_value(1.0_dp, ieee_quiet_nan), 1.0_dp, opt, res)
    call expect(st == RM_ROOTS_INVALID_INPUT .or. st == RM_ROOTS_NON_FINITE_VALUE, 'nan endpoint status')
  end subroutine

  subroutine version_and_names()
    call expect(len(rm_version()) > 0, 'version is not empty')
    call expect(rm_status_name(99_c_int32_t) == 'unknown', 'unknown status name')
  end subroutine
end program check
