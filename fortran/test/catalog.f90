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
      if (abs(x - 1.0_dp) <= 0.0_dp) then
        y = 0.0_dp
      else
        y = 0.1_dp*x + sign(1.0_dp, x - 1.0_dp)
      end if
    case ('f5')
      if (abs(x - 1.0_dp) <= 0.0_dp) then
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
      if (abs(x) <= 0.0_dp) then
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
