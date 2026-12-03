"""The test problem catalog of ricemath-roots, in mpmath (route O) form.

This is the only Python definition of the problems. `gen_fixtures.py` imports it.
`tests/common/mod.rs` holds the same problems in Rust (f64, through libm).

Source: scipy 1.16.3, scipy/optimize/_tstutils.py (BSD-3-Clause), read directly. It gives
the problems of Alefeld, Potra and Shi (1995) ("aps"), of Chandrupatla (1997) ("fun1" to
"fun9") and five "original" problems. The papers were not read: the problems are
cited `read: via scipy`. The random problem `f6` of scipy is left out (it has no fixed
function values).

A problem is the mathematical function of the float code: every constant has the binary64
value that the float code uses (for example 0.1, 1.859, 0.61489, e). The oracle uses the
exact value of each constant and exact arithmetic at the working precision.

Each family has:
  f(x, p)      the value, exact math (mpmath);
  scale(x, p)  the sum of the absolute values of the terms that the float code adds
               (the size of the rounding noise of the float code is about eps * scale);
  flat(x, p)   True where the float code returns exactly 0 by its own definition
               (a branch of the code, not an underflow).
"""

import math
from collections.abc import Callable, Sequence
from typing import TYPE_CHECKING, Any

import mpmath

if TYPE_CHECKING:
    # mpmath types `mpf` as a variable, which a type checker rejects in an annotation.
    # A class with an unknown base is valid in an annotation and callable.
    class Mpf(Any):
        """Type-check stand-in for mpmath.mpf."""

    mpf = Mpf
else:
    from mpmath import mpf

DBL_MAX = mpf(2) ** 1024 - mpf(2) ** 971
# Set by setup(): mpmath.log(DBL_MAX) at the working precision.
_STATE: dict[str, Any] = {"ln_dbl_max": None}

Params = Sequence[Any]
Row = tuple[str, str, tuple[Any, ...], Any, Any, Any]


def setup(dps: int) -> None:
    """Set the working precision of mpmath (decimal digits)."""
    mpmath.mp.dps = dps
    _STATE["ln_dbl_max"] = mpmath.log(DBL_MAX)


def m(v: float) -> mpf:
    """Return the exact value of a Python float (or int) as an mpf."""
    return mpf(v)


# ---- families -----------------------------------------------------------------------------


def _f1(x: mpf, _p: Params) -> mpf:
    return x * (x - 1)


def _f2(x: mpf, _p: Params) -> mpf:
    return x**2 - 1


def _f2s(x: mpf, _p: Params) -> mpf:
    return x**2 + 1


def _f3(x: mpf, _p: Params) -> mpf:
    return x * (x - 1) * (x - 2) * (x - 3)


def _f4(x: mpf, _p: Params) -> mpf:
    if x > 1:
        return 1 + m(0.1) * x
    if x < 1:
        return -1 + m(0.1) * x
    return mpf(0)


def _f4s(x: mpf, _p: Params) -> mpf:
    return mpf(1) + abs(m(0.1) * x)


def _f5(x: mpf, _p: Params) -> mpf:
    if x != 1:
        return mpf(1) / (1 - x)
    return mpf(0)


def _aps01(x: mpf, _p: Params) -> mpf:
    return mpmath.sin(x) - x / 2


def _aps01s(x: mpf, _p: Params) -> mpf:
    return abs(mpmath.sin(x)) + abs(x / 2)


def _aps02_terms(x: mpf) -> list[mpf]:
    return [-2 * (2 * i - 5) ** 2 / (x - i * i) ** 3 for i in range(1, 21)]


def _aps02(x: mpf, _p: Params) -> mpf:
    return mpmath.fsum(_aps02_terms(x))


def _aps02s(x: mpf, _p: Params) -> mpf:
    return mpmath.fsum(abs(t) for t in _aps02_terms(x))


def _aps03(x: mpf, p: Params) -> mpf:
    a, b = p
    return m(a) * x * mpmath.exp(m(b) * x)


def _aps04(x: mpf, p: Params) -> mpf:
    n, a = p
    return x ** int(n) - m(a)


def _aps04s(x: mpf, p: Params) -> mpf:
    n, a = p
    return abs(x) ** int(n) + abs(m(a))


def _aps05(x: mpf, _p: Params) -> mpf:
    return mpmath.sin(x) - mpf(1) / 2


def _aps05s(x: mpf, _p: Params) -> mpf:
    return abs(mpmath.sin(x)) + mpf(1) / 2


def _aps06_terms(x: mpf, n: float) -> list[mpf]:
    n = m(n)
    return [2 * x * mpmath.exp(-n), -2 * mpmath.exp(-n * x), mpf(1)]


def _power_pair_terms(x: mpf, n: float, k: int) -> list[mpf]:
    """Return the terms of the aps07 and aps09 families for the power k."""
    n = m(n)
    return [(mpf(1) + (1 - n) ** k) * x, -((1 - n * x) ** k)]


def _aps08_terms(x: mpf, n: float) -> list[mpf]:
    return [x * x, -((1 - x) ** int(n))]




def _aps10_terms(x: mpf, n: float) -> list[mpf]:
    n = m(n)
    return [mpmath.exp(-n * x) * (x - 1), x ** int(n)]


def _aps11(x: mpf, p: Params) -> mpf:
    (n,) = p
    n = m(n)
    return (n * x - 1) / ((n - 1) * x)


def _aps11s(x: mpf, p: Params) -> mpf:
    (n,) = p
    n = m(n)
    return abs(n * x / ((n - 1) * x)) + abs(1 / ((n - 1) * x))


def _aps12_terms(x: mpf, n: float) -> list[mpf]:
    c = m(1.0 / n)  # the float code raises to the binary64 value of 1/n
    return [x**c, -(m(n) ** c)]


def _aps13(x: mpf, _p: Params) -> mpf:
    if x == 0:
        return mpf(0)
    return x * mpmath.exp(-1 / x**2)


def _aps13flat(x: mpf, _p: Params) -> bool:
    # The float code returns 0 when 1/x**2 > ln(DBL_MAX) (its exp would overflow).
    return x == 0 or 1 / x**2 > _STATE["ln_dbl_max"]


def _aps14_terms(x: mpf, n: float) -> list[mpf]:
    k = m(n) / m(20.0)
    if x <= 0:
        return [-k]
    return [k * x / m(1.5), k * mpmath.sin(x), -k]


def _aps15_cut(n: float) -> mpf:
    return m(2 * 1e-3 / (1 + n))  # the binary64 value the float code computes


def _aps15_terms(x: mpf, n: float) -> list[mpf]:
    if x < 0:
        return [m(-0.859)]
    if x > _aps15_cut(n):
        return [m(math.e), -m(1.859)]
    return [mpmath.exp((m(n) + 1) * x / 2 * 1000), -m(1.859)]


def _fun1_terms(x: mpf) -> list[mpf]:
    return [x**3, -2 * x, mpf(-5)]


def _fun2_terms(x: mpf) -> list[mpf]:
    return [mpf(1), -1 / x**2]


def _fun3(x: mpf, _p: Params) -> mpf:
    return (x - 3) ** 3


def _fun4(x: mpf, _p: Params) -> mpf:
    return 6 * (x - 2) ** 5


def _fun5(x: mpf, _p: Params) -> mpf:
    return x**9


def _fun6(x: mpf, _p: Params) -> mpf:
    return x**19


def _fun7(x: mpf, _p: Params) -> mpf:
    # The float code returns 0 for |x| < 3.8e-4 (see _fun7flat); the oracle uses the function
    # without that cut, so the oracle root is the root of x * exp(-1/x**2), which is 0.
    if x == 0:
        return mpf(0)
    return x * mpmath.exp(-(x ** (-2)))


def _fun7flat(x: mpf, _p: Params) -> bool:
    return abs(x) < m(3.8e-4)


def _fun8_terms(x: mpf) -> list[mpf]:
    xi = m(0.61489)
    e = mpmath.exp(-x)
    return [-(3062 * (1 - xi) * e) / (xi + (1 - xi) * e), mpf(-1013), 1628 / x]


def _fun9_terms(x: mpf) -> list[mpf]:
    return [mpmath.exp(x), mpf(-2), -m(0.01) / x**2, m(0.000002) / x**3]


def _sum(
    terms: Callable[..., Sequence[mpf]],
) -> tuple[Callable[[mpf, Params], mpf], Callable[[mpf, Params], mpf]]:
    def f(x: mpf, p: Params) -> mpf:
        return mpmath.fsum(terms(x, *p))

    def s(x: mpf, p: Params) -> mpf:
        return mpmath.fsum(abs(t) for t in terms(x, *p))

    return f, s


def _absf(f: Callable[[mpf, Params], mpf]) -> Callable[[mpf, Params], mpf]:
    return lambda x, p: abs(f(x, p))


def _never(_x: mpf, _p: Params) -> bool:
    return False


class Family:
    """One problem family: its value, its noise scale and its flat predicate."""

    def __init__(
        self,
        f: Callable[[mpf, Params], mpf],
        scale: Callable[[mpf, Params], mpf] | None = None,
        flat: Callable[[mpf, Params], bool] = _never,
    ) -> None:
        """Store the value function, the scale (default: abs of the value) and flat."""
        self.f = f
        self.scale = scale if scale is not None else _absf(f)
        self.flat = flat


def _fam_sum(
    terms: Callable[..., Sequence[mpf]],
    flat: Callable[[mpf, Params], bool] = _never,
) -> Family:
    f, s = _sum(terms)
    return Family(f, s, flat)


FAMILIES = {
    "f1": Family(_f1),
    "f2": Family(_f2, _f2s),
    "f3": Family(_f3),
    "f4": Family(_f4, _f4s),
    "f5": Family(_f5),
    "aps01": Family(_aps01, _aps01s),
    "aps02": Family(_aps02, _aps02s),
    "aps03": Family(_aps03),
    "aps04": Family(_aps04, _aps04s),
    "aps05": Family(_aps05, _aps05s),
    "aps06": _fam_sum(_aps06_terms),
    "aps07": _fam_sum(lambda x, n: _power_pair_terms(x, n, 2)),
    "aps08": _fam_sum(_aps08_terms),
    "aps09": _fam_sum(lambda x, n: _power_pair_terms(x, n, 4)),
    "aps10": _fam_sum(_aps10_terms),
    "aps11": Family(_aps11, _aps11s),
    "aps12": _fam_sum(_aps12_terms),
    "aps13": Family(_aps13, None, _aps13flat),
    "aps14": _fam_sum(_aps14_terms),
    "aps15": _fam_sum(_aps15_terms),
    "fun1": _fam_sum(_fun1_terms),
    "fun2": _fam_sum(_fun2_terms),
    "fun3": Family(_fun3),
    "fun4": Family(_fun4),
    "fun5": Family(_fun5),
    "fun6": Family(_fun6),
    "fun7": Family(_fun7, None, _fun7flat),
    "fun8": _fam_sum(_fun8_terms),
    "fun9": _fam_sum(_fun9_terms),
}

# ---- rows ---------------------------------------------------------------------------------
# One row per problem and parameter value: (id, family, params, a, b, x0). x0 is None where
# scipy gives no starting point. The ids are the ids of scipy's _tstutils.py.


def _rows_original() -> list[Row]:
    rows: list[Row] = []
    sq3 = math.sqrt(3)
    for i, fam in enumerate(["f1", "f2", "f3", "f4", "f5"], start=1):
        rows.append((f"original.{i:02d}.00", fam, (), 0.5, sq3, 0.6))
    return rows


def _rows_aps_01_to_05() -> list[Row]:
    rows: list[Row] = [("aps.01.00", "aps01", (), math.pi / 2, math.pi, 3)]
    rows.extend(
        (f"aps.02.{k - 1:02d}", "aps02", (), k * k + 1e-9, (k + 1) ** 2 - 1e-9, k * k + 1)
        for k in range(1, 11)
    )
    rows.extend(
        (f"aps.03.{j:02d}", "aps03", ab, -9, 31, -2)
        for j, ab in enumerate([(-40, -1), (-100, -2), (-200, -3)])
    )
    na = [(n, 0.2) for n in (4, 6, 8, 10, 12)] + [(n, 1) for n in (4, 6, 8, 10, 12)]
    rows.extend((f"aps.04.{j:02d}", "aps04", p, 0, 5, 2.5) for j, p in enumerate(na))
    rows.extend(
        (f"aps.04.{j + 10:02d}", "aps04", (n, 1), -0.95, 4.05, 1.5)
        for j, n in enumerate((8, 10, 12, 14))
    )
    rows.append(("aps.05.00", "aps05", (), 0, 1.5, 1.3))
    return rows


def _rows_aps_06_to_10() -> list[Row]:
    x06 = [0.5, 0.5, 0.5, 0.5, 0.4, 0.1, 5e-02, 1.0 / 30, 2.5e-02, 2e-02]
    rows: list[Row] = [
        (f"aps.06.{j:02d}", "aps06", (n,), 0, 1, x0)
        for j, (n, x0) in enumerate(zip((1, 2, 3, 4, 5, 20, 40, 60, 80, 100), x06, strict=True))
    ]
    simple = [
        ("aps07", (5, 10, 20), 0.4),
        ("aps08", (2, 5, 10, 15, 20), 0.9),
        ("aps09", (1, 2, 4, 5, 8, 15, 20), 0.5),
        ("aps10", (1, 5, 10, 15, 20), 0.9),
    ]
    rows.extend(
        (f"aps.{fam[3:]}.{j:02d}", fam, (n,), 0, 1, x0)
        for fam, ns, x0 in simple
        for j, n in enumerate(ns)
    )
    return rows


def _rows_aps_11_to_15() -> list[Row]:
    rows: list[Row] = [
        (f"aps.11.{j:02d}", "aps11", (n,), 0.01, 1, 1e-02) for j, n in enumerate((2, 5, 15, 20))
    ]
    rows.extend(
        (f"aps.12.{j:02d}", "aps12", (n,), 1, 100, 1.1)
        for j, n in enumerate((2, 3, 4, 5, 6, 7, *range(9, 34, 2)))
    )
    rows.append(("aps.13.00", "aps13", (), -1, 4, 1.5))
    rows.extend(
        (f"aps.14.{j:02d}", "aps14", (n,), -1000, math.pi / 2, 1)
        for j, n in enumerate(range(1, 41))
    )
    rows.extend(
        (f"aps.15.{j:02d}", "aps15", (n,), -1000, 1e-4, -2)
        for j, n in enumerate((*range(20, 41), *range(100, 1001, 100)))
    )
    return rows


def _rows_chandrupatla() -> list[Row]:
    chandrupatla = [
        ("fun1", [(2, 3), (1, 10), (1, 100), (-1e4, 1e4), (-1e10, 1e10)]),
        ("fun2", [(0.5, 1.51), (1e-4, 1e4), (1e-6, 1e6), (1e-10, 1e10), (1e-12, 1e12)]),
        ("fun3", [(0, 5), (-10, 10), (-1e4, 1e4), (-1e6, 1e6), (-1e10, 1e10)]),
        ("fun4", [(0, 5), (-10, 10), (-1e4, 1e4), (-1e6, 1e6), (-1e10, 1e10)]),
        ("fun5", [(-1, 4), (-2, 5), (-1, 10), (-5, 50), (-10, 100)]),
        ("fun6", [(-1, 4), (-2, 5), (-1, 10), (-5, 50), (-10, 100)]),
        ("fun7", [(-1, 4), (-2, 5), (-1, 10), (-5, 50), (-10, 100)]),
        ("fun8", [(2e-4, 2), (2e-4, 3), (2e-4, 9), (2e-4, 27), (2e-4, 81)]),
        ("fun9", [(2e-4, 1), (2e-4, 3), (2e-4, 9), (2e-4, 27), (2e-4, 81)]),
    ]
    return [
        (f"{fam}.{j + 1}", fam, (), a, b, None)
        for fam, brackets in chandrupatla
        for j, (a, b) in enumerate(brackets)
    ]


def _rows() -> list[Row]:
    rows = [
        *_rows_original(),
        *_rows_aps_01_to_05(),
        *_rows_aps_06_to_10(),
        *_rows_aps_11_to_15(),
        *_rows_chandrupatla(),
    ]
    return [
        (i, fam, p, float(a), float(b), None if x0 is None else float(x0))
        for i, fam, p, a, b, x0 in rows
    ]


ROWS = _rows()
