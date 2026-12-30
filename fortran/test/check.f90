! Calls every function of capi/include/ricemath_roots.h through the Fortran binding.
! It replays tests/fixtures/problems.tsv and problems_f32.tsv and checks the error statuses.
! Run from the fortran/ directory (fpm test does this).
program check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_roots
  use catalog
  use callbacks
  implicit none
  integer, parameter :: sp = c_float
  character(len=12), parameter :: names(8) = [character(len=12) :: 'bisect', 'brent', &
    'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley']
  integer :: failures, checked

  failures = 0
  checked = 0
  call options_defaults()
  call replay_fixture('../tests/fixtures/problems.tsv', .false., 204)
  call replay_fixture('../tests/fixtures/problems_f32.tsv', .true., 193)
  call brackets()
  call brackets_f32()
  call no_sign_change()
  call other_errors()
  call polynomial_fixture()
  call polynomial_invalid()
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

  ! Exact equality, written so that -Wcompare-reals accepts it.
  logical function same(a, b)
    real(dp), intent(in) :: a, b
    same = abs(a - b) <= 0.0_dp
  end function

  ! The oracle rule of the other language replays (go/replay_test.go): the distance to the fixture
  ! root is at most the final bracket width (0 on an exact zero), the fixture half-width and 2 ulp.
  logical function near_oracle(x, lo, hi, stop_code, root, hw, eps, smallest)
    real(dp), intent(in) :: x, lo, hi, root, hw, eps, smallest
    integer(c_int32_t), intent(in) :: stop_code
    real(dp) :: w
    w = hi - lo
    if (stop_code == RM_ROOTS_STOP_EXACT_ZERO) w = 0.0_dp
    near_oracle = abs(x - root) <= w + hw + 2.0_dp*max(abs(root)*eps, smallest*eps)
  end function

  subroutine options_defaults()
    type(rm_roots_options) :: o
    type(rm_roots_options_f32) :: o32
    o = rm_roots_options(-1.0_dp, -1.0_dp, -1)
    o32 = rm_roots_options_f32(-1.0_sp, -1.0_sp, -1)
    call expect(rm_roots_options_default(o) == RM_ROOTS_OK, 'options_default')
    call expect(o%xtol >= 0.0_dp .and. o%rtol >= 0.0_dp .and. o%max_iter > 0, 'default values')
    call expect(rm_roots_options_default_f32(o32) == RM_ROOTS_OK, 'options_default_f32')
    call expect(o32%xtol >= 0.0_sp .and. o32%rtol >= 0.0_sp .and. o32%max_iter > 0, &
                'default values f32')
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

  function num(s) result(v)
    character(len=*), intent(in) :: s
    real(dp) :: v
    v = 0.0_dp
    if (trim(s) /= '-') read (s, *) v
  end function

  subroutine replay_fixture(path, single, expected_rows)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    integer, intent(in) :: expected_rows
    integer :: u, ios, n, nrows, k, last
    character(len=4096) :: line
    character(len=256) :: f(16)
    type(problem), target :: pr
    logical :: header, has_derivs, has_x0
    real(dp) :: a, b, x0, root, hw, d1, d2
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
      a = num(f(4))
      b = num(f(5))
      has_x0 = trim(f(6)) /= '-'
      x0 = num(f(6))
      root = num(f(7))
      hw = num(f(11))
      nrows = nrows + 1
      ! Newton and Halley run on the rows that have a start point and derivatives here.
      call derivs(pr, a, d1, d2, has_derivs)
      last = 6
      if (has_derivs .and. has_x0) last = 8
      do k = 1, last
        if (single) then
          call solve_f32(k, pr, trim(f(1)), a, b, x0, root, hw)
        else
          call solve_f64(k, pr, trim(f(1)), a, b, x0, root, hw)
        end if
      end do
    end do
    close (u)
    call expect(nrows == expected_rows, 'all fixture rows replayed: ' // path)
  end subroutine

  function call_f64(k, f, f1, f2, ctx, a, b, x0, o, r) result(st)
    integer, intent(in) :: k
    type(c_funptr), intent(in) :: f, f1, f2
    type(c_ptr), intent(in) :: ctx
    real(dp), intent(in) :: a, b, x0
    type(rm_roots_options), intent(in) :: o
    type(rm_roots_result), intent(inout) :: r
    integer(c_int32_t) :: st
    select case (k)
    case (1); st = rm_roots_bisect(f, ctx, a, b, o, r)
    case (2); st = rm_roots_brent(f, ctx, a, b, o, r)
    case (3); st = rm_roots_toms748(f, ctx, a, b, o, r)
    case (4); st = rm_roots_chandrupatla(f, ctx, a, b, o, r)
    case (5); st = rm_roots_itp(f, ctx, a, b, o, r)
    case (6); st = rm_roots_ridders(f, ctx, a, b, o, r)
    case (7); st = rm_roots_newton(f1, ctx, a, b, x0, o, r)
    case default; st = rm_roots_halley(f2, ctx, a, b, x0, o, r)
    end select
  end function

  function detail_f64(k, f, f1, f2, ctx, a, b, x0, o, r, d) result(st)
    integer, intent(in) :: k
    type(c_funptr), intent(in) :: f, f1, f2
    type(c_ptr), intent(in) :: ctx
    real(dp), intent(in) :: a, b, x0
    type(rm_roots_options), intent(in) :: o
    type(rm_roots_result), intent(inout) :: r
    type(rm_roots_error), intent(inout) :: d
    integer(c_int32_t) :: st
    select case (k)
    case (1); st = rm_roots_bisect_detail(f, ctx, a, b, o, r, d)
    case (2); st = rm_roots_brent_detail(f, ctx, a, b, o, r, d)
    case (3); st = rm_roots_toms748_detail(f, ctx, a, b, o, r, d)
    case (4); st = rm_roots_chandrupatla_detail(f, ctx, a, b, o, r, d)
    case (5); st = rm_roots_itp_detail(f, ctx, a, b, o, r, d)
    case (6); st = rm_roots_ridders_detail(f, ctx, a, b, o, r, d)
    case (7); st = rm_roots_newton_detail(f1, ctx, a, b, x0, o, r, d)
    case default; st = rm_roots_halley_detail(f2, ctx, a, b, x0, o, r, d)
    end select
  end function

  function call_f32(k, f, f1, f2, ctx, a, b, x0, o, r) result(st)
    integer, intent(in) :: k
    type(c_funptr), intent(in) :: f, f1, f2
    type(c_ptr), intent(in) :: ctx
    real(sp), intent(in) :: a, b, x0
    type(rm_roots_options_f32), intent(in) :: o
    type(rm_roots_result_f32), intent(inout) :: r
    integer(c_int32_t) :: st
    select case (k)
    case (1); st = rm_roots_bisect_f32(f, ctx, a, b, o, r)
    case (2); st = rm_roots_brent_f32(f, ctx, a, b, o, r)
    case (3); st = rm_roots_toms748_f32(f, ctx, a, b, o, r)
    case (4); st = rm_roots_chandrupatla_f32(f, ctx, a, b, o, r)
    case (5); st = rm_roots_itp_f32(f, ctx, a, b, o, r)
    case (6); st = rm_roots_ridders_f32(f, ctx, a, b, o, r)
    case (7); st = rm_roots_newton_f32(f1, ctx, a, b, x0, o, r)
    case default; st = rm_roots_halley_f32(f2, ctx, a, b, x0, o, r)
    end select
  end function

  function detail_f32(k, f, f1, f2, ctx, a, b, x0, o, r, d) result(st)
    integer, intent(in) :: k
    type(c_funptr), intent(in) :: f, f1, f2
    type(c_ptr), intent(in) :: ctx
    real(sp), intent(in) :: a, b, x0
    type(rm_roots_options_f32), intent(in) :: o
    type(rm_roots_result_f32), intent(inout) :: r
    type(rm_roots_error_f32), intent(inout) :: d
    integer(c_int32_t) :: st
    select case (k)
    case (1); st = rm_roots_bisect_detail_f32(f, ctx, a, b, o, r, d)
    case (2); st = rm_roots_brent_detail_f32(f, ctx, a, b, o, r, d)
    case (3); st = rm_roots_toms748_detail_f32(f, ctx, a, b, o, r, d)
    case (4); st = rm_roots_chandrupatla_detail_f32(f, ctx, a, b, o, r, d)
    case (5); st = rm_roots_itp_detail_f32(f, ctx, a, b, o, r, d)
    case (6); st = rm_roots_ridders_detail_f32(f, ctx, a, b, o, r, d)
    case (7); st = rm_roots_newton_detail_f32(f1, ctx, a, b, x0, o, r, d)
    case default; st = rm_roots_halley_detail_f32(f2, ctx, a, b, x0, o, r, d)
    end select
  end function

  subroutine solve_f64(k, pr, id, a, b, x0, root, hw)
    integer, intent(in) :: k
    type(problem), intent(in), target :: pr
    character(len=*), intent(in) :: id
    real(dp), intent(in) :: a, b, x0, root, hw
    type(rm_roots_options) :: o
    type(rm_roots_result) :: r, rd
    type(rm_roots_error) :: d
    integer(c_int32_t) :: st, std
    character(len=:), allocatable :: label
    label = id // ' ' // trim(names(k))
    st = rm_roots_options_default(o)
    r = rm_roots_result(0, 0, 0, 0, 0, 0, 0)
    rd = r
    st = call_f64(k, c_funloc(cb_f), c_funloc(cb_d1), c_funloc(cb_d2), c_loc(pr), a, b, x0, o, r)
    std = detail_f64(k, c_funloc(cb_f), c_funloc(cb_d1), c_funloc(cb_d2), c_loc(pr), &
                     a, b, x0, o, rd, d)
    call expect(st == RM_ROOTS_OK .or. st == RM_ROOTS_ITERATION_LIMIT, label // ' status')
    call expect(near_oracle(r%root, r%lo, r%hi, r%stop, root, hw, epsilon(1.0_dp), &
                            tiny(1.0_dp)), label // ' root vs fixture')
    call expect(std == st .and. d%status == st .and. same(rd%root, r%root) &
                .and. rd%evaluations == r%evaluations, label // ' detail agrees')
  end subroutine

  subroutine solve_f32(k, pr, id, a, b, x0, root, hw)
    integer, intent(in) :: k
    type(problem), intent(in), target :: pr
    character(len=*), intent(in) :: id
    real(dp), intent(in) :: a, b, x0, root, hw
    type(rm_roots_options_f32) :: o
    type(rm_roots_result_f32) :: r, rd
    type(rm_roots_error_f32) :: d
    integer(c_int32_t) :: st, std
    real(dp) :: eps
    character(len=:), allocatable :: label
    label = id // ' ' // trim(names(k)) // '_f32'
    eps = real(epsilon(1.0_sp), dp)
    st = rm_roots_options_default_f32(o)
    r = rm_roots_result_f32(0, 0, 0, 0, 0, 0, 0)
    rd = r
    st = call_f32(k, c_funloc(cb_f32), c_funloc(cb_d1_f32), c_funloc(cb_d2_f32), c_loc(pr), &
                  real(a, sp), real(b, sp), real(x0, sp), o, r)
    std = detail_f32(k, c_funloc(cb_f32), c_funloc(cb_d1_f32), c_funloc(cb_d2_f32), c_loc(pr), &
                     real(a, sp), real(b, sp), real(x0, sp), o, rd, d)
    call expect(st == RM_ROOTS_OK .or. st == RM_ROOTS_ITERATION_LIMIT, label // ' status')
    call expect(near_oracle(real(r%root, dp), real(r%lo, dp), real(r%hi, dp), r%stop, root, hw, &
                            eps, real(tiny(1.0_sp), dp)), label // ' root vs fixture')
    call expect(std == st .and. d%status == st .and. same(real(rd%root, dp), real(r%root, dp)) &
                .and. rd%evaluations == r%evaluations, label // ' detail agrees')
  end subroutine

  ! A start interval with no sign change grows until it has one.
  subroutine brackets()
    type(problem), target :: pr
    type(rm_roots_bracket) :: br, bd
    type(rm_roots_error) :: d
    integer(c_int32_t) :: st
    pr%family = 'f2'
    st = rm_roots_expand_bracket(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, 2.0_dp, 20, br)
    call expect(st == RM_ROOTS_OK .and. br%f_lo*br%f_hi <= 0.0_dp, 'expand_bracket')
    call expect(same(br%f_lo, evalf(pr, br%lo)) .and. same(br%f_hi, evalf(pr, br%hi)) &
                .and. br%evaluations > 0, 'expand_bracket fields')
    st = rm_roots_expand_bracket_detail(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, 2.0_dp, &
                                        20, bd, d)
    call expect(st == RM_ROOTS_OK .and. d%status == st .and. same(bd%lo, br%lo) &
                .and. same(bd%hi, br%hi), 'expand_bracket_detail')
  end subroutine

  subroutine brackets_f32()
    type(problem), target :: pr
    type(rm_roots_bracket_f32) :: br, bd
    type(rm_roots_error_f32) :: d
    integer(c_int32_t) :: st
    pr%family = 'f2'
    st = rm_roots_expand_bracket_f32(c_funloc(cb_f32), c_loc(pr), 2.0_sp, 3.0_sp, 2.0_sp, 20, br)
    call expect(st == RM_ROOTS_OK .and. br%f_lo*br%f_hi <= 0.0_sp &
                .and. br%evaluations > 0, 'expand_bracket_f32')
    st = rm_roots_expand_bracket_detail_f32(c_funloc(cb_f32), c_loc(pr), 2.0_sp, 3.0_sp, &
                                            2.0_sp, 20, bd, d)
    call expect(st == RM_ROOTS_OK .and. d%status == st .and. &
                same(real(bd%lo, dp), real(br%lo, dp)) .and. &
                same(real(bd%hi, dp), real(br%hi, dp)), 'expand_bracket_detail_f32')
  end subroutine

  ! Every solver gets a bracket with no sign change: a status comes back and the program goes on.
  subroutine no_sign_change()
    type(problem), target :: pr
    type(rm_roots_options) :: o
    type(rm_roots_options_f32) :: o32
    type(rm_roots_result) :: r
    type(rm_roots_result_f32) :: r32
    type(rm_roots_error) :: d
    type(rm_roots_error_f32) :: d32
    type(rm_roots_bracket) :: br
    type(rm_roots_bracket_f32) :: br32
    integer(c_int32_t) :: st
    integer :: k
    pr%family = 'f2'
    st = rm_roots_options_default(o)
    st = rm_roots_options_default_f32(o32)
    do k = 1, 8
      st = call_f64(k, c_funloc(cb_f), c_funloc(cb_d1), c_funloc(cb_d2), c_loc(pr), &
                    2.0_dp, 3.0_dp, 2.5_dp, o, r)
      call expect(st == RM_ROOTS_NO_SIGN_CHANGE, trim(names(k)) // ' no sign change')
      st = detail_f64(k, c_funloc(cb_f), c_funloc(cb_d1), c_funloc(cb_d2), c_loc(pr), &
                      2.0_dp, 3.0_dp, 2.5_dp, o, r, d)
      call expect(st == RM_ROOTS_NO_SIGN_CHANGE .and. d%status == st .and. same(d%lo, 2.0_dp) &
                  .and. same(d%hi, 3.0_dp) .and. same(d%f_lo, 3.0_dp) &
                  .and. same(d%f_hi, 8.0_dp), trim(names(k)) // ' detail no sign change')
      st = call_f32(k, c_funloc(cb_f32), c_funloc(cb_d1_f32), c_funloc(cb_d2_f32), c_loc(pr), &
                    2.0_sp, 3.0_sp, 2.5_sp, o32, r32)
      call expect(st == RM_ROOTS_NO_SIGN_CHANGE, trim(names(k)) // '_f32 no sign change')
      st = detail_f32(k, c_funloc(cb_f32), c_funloc(cb_d1_f32), c_funloc(cb_d2_f32), c_loc(pr), &
                      2.0_sp, 3.0_sp, 2.5_sp, o32, r32, d32)
      call expect(st == RM_ROOTS_NO_SIGN_CHANGE .and. d32%status == st &
                  .and. same(real(d32%f_hi, dp), 8.0_dp), &
                  trim(names(k)) // '_f32 detail no sign change')
    end do
    ! With no expansion step allowed, the search cannot find a sign change.
    st = rm_roots_expand_bracket(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, 2.0_dp, 0, br)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE, 'expand_bracket no sign change')
    st = rm_roots_expand_bracket_detail(c_funloc(cb_f), c_loc(pr), 2.0_dp, 3.0_dp, 2.0_dp, &
                                        0, br, d)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE .and. d%status == st, &
                'expand_bracket_detail no sign change')
    st = rm_roots_expand_bracket_f32(c_funloc(cb_f32), c_loc(pr), 2.0_sp, 3.0_sp, 2.0_sp, 0, br32)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE, 'expand_bracket_f32 no sign change')
    st = rm_roots_expand_bracket_detail_f32(c_funloc(cb_f32), c_loc(pr), 2.0_sp, 3.0_sp, &
                                            2.0_sp, 0, br32, d32)
    call expect(st == RM_ROOTS_NO_SIGN_CHANGE .and. d32%status == st, &
                'expand_bracket_detail_f32 no sign change')
  end subroutine

  ! Splits seg at sep and reads each part as a real.
  subroutine parse_list(seg, sep, vals)
    character(len=*), intent(in) :: seg
    character(len=1), intent(in) :: sep
    real(dp), allocatable, intent(out) :: vals(:)
    integer :: i, start, k
    allocate (vals(count([(seg(i:i) == sep, i=1, len(seg))]) + 1))
    start = 1
    k = 0
    do i = 1, len(seg) + 1
      if (i > len(seg) .or. i <= len(seg) .and. seg(min(i, len(seg)):min(i, len(seg))) == sep) then
        k = k + 1
        read (seg(start:i - 1), *) vals(k)
        start = i + 1
      end if
    end do
  end subroutine

  ! Replays tests/fixtures_polynomial/polynomial_roots.tsv with the tolerance of tests/polynomial.rs.
  subroutine polynomial_fixture()
    character(len=12000) :: line
    integer :: unit, ios, tabs(6), i, k, j, n, nt, best
    real(dp), allocatable :: c(:), rt(:), kap(:), mu(:), re(:), im(:), work(:), err(:)
    real(dp) :: d, dbest, tol, eps
    logical, allocatable :: used(:)
    integer(c_int32_t) :: status, sweeps
    type(rm_roots_error) :: detail
    eps = epsilon(1.0_dp)
    open (newunit=unit, file='../tests/fixtures_polynomial/polynomial_roots.tsv', status='old', action='read')
    nt = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      nt = nt + 1
      if (nt == 1) cycle
      nt = nt + 0
      k = 0
      do i = 1, len_trim(line)
        if (line(i:i) == char(9)) then
          k = k + 1
          if (k <= 6) tabs(k) = i
        end if
      end do
      call parse_list(line(tabs(3) + 1:tabs(4) - 1), ',', c)
      call parse_list(translate(line(tabs(4) + 1:tabs(5) - 1)), ';', rt)
      call parse_list(line(tabs(5) + 1:tabs(6) - 1), ';', kap)
      call parse_list(line(tabs(6) + 1:len_trim(line)), ';', mu)
      n = size(c) - 1
      allocate (re(n), im(n), err(n), used(n))
      allocate (work(rm_roots_polynomial_work_len(int(n, c_size_t))))
      status = rm_roots_polynomial(c, int(n + 1, c_size_t), re, im, work, int(size(work), c_size_t), &
                                   100_c_int32_t, sweeps, detail)
      call expect(status == RM_ROOTS_OK, 'polynomial status ' // trim(line(1:tabs(1) - 1)))
      used = .false.
      do k = 1, n
        dbest = huge(1.0_dp)
        best = 1
        do j = 1, n
          if (used(j)) cycle
          d = hypot(re(j) - rt(2*k - 1), im(j) - rt(2*k))
          if (d < dbest) then
            dbest = d
            best = j
          end if
        end do
        used(best) = .true.
        tol = 16.0_dp*(4.0_dp*n*eps*kap(k))**(1.0_dp/mu(k)) + 4.0_dp*eps*hypot(rt(2*k - 1), rt(2*k))
        call expect(dbest <= tol, 'polynomial root ' // trim(line(1:tabs(1) - 1)))
      end do
      status = rm_roots_polynomial_errors(c, int(n + 1, c_size_t), re, im, err, detail)
      call expect(status == RM_ROOTS_OK .and. all(err >= 0.0_dp), 'polynomial errors ' // trim(line(1:tabs(1) - 1)))
      deallocate (re, im, err, used, work)
    end do
    close (unit)
    call expect(nt > 1, 'polynomial fixture rows replayed')
  end subroutine

  ! Colons of a root list become semicolons.
  function translate(s) result(t)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: t
    integer :: i
    t = s
    do i = 1, len(s)
      if (t(i:i) == ':') t(i:i) = ';'
    end do
  end function

  subroutine polynomial_invalid()
    real(dp) :: re(3), im(3), work(16)
    type(rm_roots_error) :: detail
    integer(c_int32_t) :: status, sweeps
    status = rm_roots_quadratic(0.0_dp, 1.0_dp, 1.0_dp, re, im, detail)
    call expect(status == RM_ROOTS_INVALID_INPUT, 'quadratic with a = 0 is invalid input')
    call expect(detail%reason(1) /= c_null_char, 'quadratic error has a reason')
    status = rm_roots_polynomial([1.0_dp, ieee_value(1.0_dp, ieee_quiet_nan), 1.0_dp], 3_c_size_t, re, im, &
                                 work, 16_c_size_t, 100_c_int32_t, sweeps, detail)
    call expect(status == RM_ROOTS_INVALID_INPUT, 'NaN coefficient is invalid input')
  end subroutine

  subroutine other_errors()
    type(problem), target :: pr
    type(rm_roots_options) :: opt
    type(rm_roots_result) :: res
    integer(c_int32_t) :: st
    pr%family = 'f2'
    st = rm_roots_options_default(opt)
    ! A callback that returns NaN gives status 2.
    st = rm_roots_bisect(c_funloc(cb_nan), c_null_ptr, 0.0_dp, 1.0_dp, opt, res)
    call expect(st == RM_ROOTS_NON_FINITE_VALUE, 'nan callback status')
    ! A null callback gives status 5.
    st = rm_roots_bisect(c_null_funptr, c_null_ptr, 0.0_dp, 1.0_dp, opt, res)
    call expect(st == RM_ROOTS_NULL_POINTER, 'null callback status')
    ! Invalid input: a NaN endpoint.
    st = rm_roots_brent(c_funloc(cb_f), c_loc(pr), ieee_value(1.0_dp, ieee_quiet_nan), &
                        1.0_dp, opt, res)
    call expect(st == RM_ROOTS_INVALID_INPUT, 'nan endpoint status')
  end subroutine

  subroutine version_and_names()
    call expect(index(rm_version(), '.') > 0, 'version')
    call expect(rm_status_name(RM_ROOTS_OK) == 'ok', 'ok status name')
    call expect(rm_status_name(RM_ROOTS_NO_SIGN_CHANGE) == 'no_sign_change', 'status name')
    call expect(rm_status_name(99) == 'unknown', 'unknown status name')
  end subroutine
end program check
