! Replays tests/fixtures_sturm/sturm.tsv (read in place) through the real root count and isolation
! routines of the Fortran binding, and checks one invalid input. Run from fortran/ (fpm test).
program sturm_check
  use, intrinsic :: iso_c_binding
  use ricemath_roots
  implicit none
  integer, parameter :: dp = c_double
  integer :: failures, checked, exact

  failures = 0
  checked = 0
  exact = 0
  call hand_cases()
  call replay('../tests/fixtures_sturm/sturm.tsv')
  call invalid_input()
  print '(a,i0,a,i0,a,i0,a)', 'fortran sturm checks: ', checked, ' run, ', failures, ' failed, ', exact, ' exact rows'
  if (failures > 0 .or. exact < 80) error stop 1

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

  subroutine hand_cases()
    integer(c_int64_t) :: c(4), num(3), den(3)
    integer(c_int32_t) :: out, st
    real(dp) :: bound
    real(dp) :: pairs(6)
    type(rm_roots_refined) :: rr(3)
    type(rm_roots_error) :: d
    integer(c_size_t) :: cnt, found
    c = [1_c_int64_t, -3_c_int64_t, 0_c_int64_t, 1_c_int64_t]
    st = rm_roots_count_real_roots(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out == 3, 'count_real_roots x^3-3x+1')
    st = rm_roots_count_positive_roots(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out == 2, 'count_positive_roots')
    st = rm_roots_count_negative_roots(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out == 1, 'count_negative_roots')
    st = rm_roots_sign_changes(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out == 2, 'sign_changes')
    st = rm_roots_has_multiple_root(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out == 0, 'has_multiple_root false')
    c = [2_c_int64_t, -3_c_int64_t, 0_c_int64_t, 1_c_int64_t]
    st = rm_roots_has_multiple_root(c, 4_c_size_t, out, d)
    call expect(st == 0 .and. out /= 0, 'has_multiple_root true')
    c = [1_c_int64_t, -3_c_int64_t, 0_c_int64_t, 1_c_int64_t]
    st = rm_roots_root_bound(c, 4_c_size_t, bound, d)
    call expect(st == 0 .and. abs(bound - 4.0_dp) < 1.0e-12_dp, 'root_bound')
    st = rm_roots_count_real_roots_in(c, 4_c_size_t, 0_c_int64_t, 1_c_int64_t, 1_c_int64_t, 1_c_int64_t, out, d)
    call expect(st == 0 .and. out == 1, 'count_real_roots_in (0,1]')
    num = [-1_c_int64_t, 0_c_int64_t, 1_c_int64_t]
    den = [4_c_int64_t, 1_c_int64_t, 1_c_int64_t]
    st = rm_roots_count_real_roots_rational(num, 3_c_size_t, den, 3_c_size_t, out, d)
    call expect(st == 0 .and. out == 2, 'count_real_roots_rational')
    st = rm_roots_count_real_roots_in_rational(num, 3_c_size_t, den, 3_c_size_t, &
      0_c_int64_t, 1_c_int64_t, 1_c_int64_t, 1_c_int64_t, out, d)
    call expect(st == 0 .and. out == 1, 'count_real_roots_in_rational')
    st = rm_roots_isolate_real_roots(c, 4_c_size_t, pairs, 3_c_size_t, cnt, d)
    found = cnt
    call expect(st == 0 .and. cnt == 3, 'isolate_real_roots')
    st = rm_roots_refine_real_roots(c, 4_c_size_t, pairs, found, 1.0e-12_dp, rr, 3_c_size_t, cnt, d)
    call expect(st == 0 .and. cnt == 3 .and. abs(rr(1)%root + 1.879385241571817_dp) < 1.0e-9_dp, 'refine_real_roots')
    st = rm_roots_real_roots(c, 4_c_size_t, rr, 3_c_size_t, cnt, d)
    call expect(st == 0 .and. cnt == 3 .and. abs(rr(3)%root - 1.532088886237956_dp) < 1.0e-9_dp, 'real_roots')
  end subroutine

  subroutine invalid_input()
    integer(c_int64_t) :: c(33), big(2)
    integer(c_int32_t) :: out, st
    type(rm_roots_error) :: d
    c = 1_c_int64_t
    st = rm_roots_count_real_roots(c, 33_c_size_t, out, d)
    call expect(st == RM_ROOTS_INVALID_INPUT, 'degree 32 is invalid')
    big = [ishft(1_c_int64_t, 62), ishft(1_c_int64_t, 62)]
    st = rm_roots_count_real_roots(big, 2_c_size_t, out, d)
    call expect(st == 0 .or. st == 8, 'large coefficients: ok or overflow')
    st = rm_roots_count_real_roots(c, 0_c_size_t, out, d)
    call expect(st == RM_ROOTS_INVALID_INPUT, 'empty polynomial is invalid')
  end subroutine

  ! Replace the characters in `from` by blanks.
  subroutine blank(s, from)
    character(len=*), intent(inout) :: s
    character(len=*), intent(in) :: from
    integer :: i
    do i = 1, len(s)
      if (index(from, s(i:i)) > 0) s(i:i) = ' '
    end do
  end subroutine

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=4096) :: line, f_coef, f_iv, f_roots
    integer :: u, ios, t(6), k, n, nc, i, ndist
    integer(c_int64_t) :: c(31), iv(15)
    integer(c_int32_t) :: out, st
    integer(c_size_t) :: cnt
    real(dp) :: want(31)
    type(rm_roots_refined) :: rr(31)
    type(rm_roots_error) :: d
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    call expect(ios == 0, 'fixture opens')
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:2) == 'id') cycle
      ! Tab positions: fields 1 to 7.
      n = 0
      do k = 1, len_trim(line)
        if (line(k:k) == achar(9)) then
          n = n + 1
          if (n <= 6) t(n) = k
        end if
      end do
      read (line(t(1) + 1:t(2) - 1), *) nc
      f_coef = line(t(2) + 1:t(3) - 1)
      call blank(f_coef, ',')
      read (f_coef, *) c(1:nc + 1)
      read (line(t(3) + 1:t(4) - 1), *) ndist
      f_roots = line(t(4) + 1:t(5) - 1)
      f_iv = line(t(5) + 1:t(6) - 1)
      call blank(f_iv, ';,/:')
      read (f_iv, *) iv(1:15)
      st = rm_roots_count_real_roots(c, int(nc + 1, c_size_t), out, d)
      if (st == 0) then
        call expect(out == ndist, 'count ' // line(1:t(1) - 1))
        exact = exact + 1
      else
        call expect(st == 8, 'count status ' // line(1:t(1) - 1))
      end if
      do i = 0, 2
        st = rm_roots_count_real_roots_in(c, int(nc + 1, c_size_t), iv(5*i + 1), iv(5*i + 2), &
          iv(5*i + 3), iv(5*i + 4), out, d)
        if (st == 0) then
          call expect(out == iv(5*i + 5), 'count_in ' // line(1:t(1) - 1))
        else
          call expect(st == 8, 'count_in status ' // line(1:t(1) - 1))
        end if
      end do
      st = rm_roots_real_roots(c, int(nc + 1, c_size_t), rr, 31_c_size_t, cnt, d)
      if (st == 0) then
        call expect(int(cnt) == ndist, 'real_roots count ' // line(1:t(1) - 1))
        if (int(cnt) == ndist .and. ndist > 0) then
          call blank(f_roots, ';')
          read (f_roots, *) want(1:ndist)
          do i = 1, ndist
            call expect(abs(rr(i)%root - want(i)) <= 1.0e-6_dp * max(abs(want(i)), 1.0_dp), &
              'real_roots value ' // line(1:t(1) - 1))
          end do
        end if
      else
        call expect(st == 8, 'real_roots status ' // line(1:t(1) - 1))
      end if
    end do
    close (u)
  end subroutine

end program
