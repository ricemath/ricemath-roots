# ruff: noqa: S112, RUF007, BLE001
"""Fresh oracle points for SVERIF-2: brackets and parameters that are not fixture rows.

The points come from the sampler of tools/oracle/gen_fixtures.py (``samples`` with a density
above one: new parameters between catalog rows, or brackets drawn towards the oracle root).
Route O is mpmath bisection at 60 digits and route X is scipy ``brentq`` and ``toms748``, both
through ``make_rows`` of the generator; this script only filters and writes. It changes nothing
under tools/oracle/ or tests/fixtures/. Never edit the output by hand.

For D2.9 the script also logs the iterates of scipy ``newton`` (``fprime``, and ``fprime2`` for
Halley) on each fresh f64 row that has an x0 and scipy derivatives: rows of kind ``newton`` and
``halley`` with the row id, the points where scipy evaluates ``f``, in order, and the values
of ``f``, ``fprime`` and ``fprime2`` that scipy sees at those points. The values let the test of
D2.9 tell a crate step error from a difference of the function values: the catalog functions of
the crate use the ``libm`` crate, numpy uses the platform ``pow``, and on aps.12.11.dense1 the
two ``f`` values at x0 differ by 8 ulp (finding F11 of docs/sverif/report.md).

Usage: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--density 3] [--upstream-src PATH]
"""

import argparse
import contextlib
import importlib
import sys
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Any

ROOT = Path(__file__).absolute().parent.parent.parent
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"


def fixture_keys(name: str) -> set[tuple[str, str, str, str]]:
    """Return (family, params, a, b) of each data row of a fixture file."""
    keys = set()
    for line in (ROOT / "tests" / "fixtures" / name).read_text(encoding="utf-8").splitlines():
        if line.startswith(("#", "id\t")):
            continue
        f = line.split("\t")
        keys.add((f[1], f[2], repr(float(f[3])), repr(float(f[4]))))
    return keys


def iterates(
    newton: Callable[..., object], case: dict[str, Any], args: tuple, x0: float, *, halley: bool
) -> list[str]:
    """Return the scipy ``newton`` evaluation points and the values scipy sees there.

    The first list holds the points where scipy evaluates ``f`` (at most 12 steps); the next
    lists hold the values of ``f``, ``fprime`` and ``fprime2`` there. Each list is comma-joined.
    """
    seen: list[str] = []
    vals: dict[str, list[str]] = {"f": [], "fprime": [], "fprime2": []}

    def logged(name: str) -> Callable[..., float] | None:
        if case.get(name) is None:
            return None  # scipy then takes secant steps, as before

        def g(x: float, *a: float) -> float:
            if name == "f":
                seen.append(repr(float(x)))
            v = case[name](x, *a)
            vals[name].append(repr(float(v)))
            return v

        return g

    with warnings.catch_warnings(), contextlib.suppress(ArithmeticError, ValueError):
        warnings.simplefilter("ignore")
        fp2 = logged("fprime2") if halley else None
        newton(logged("f"), x0, logged("fprime"), args, 5e-324, 12, fp2, disp=False)
    return [",".join(v) for v in (seen, vals["f"], vals["fprime"], vals["fprime2"])]


NEW_KINDS = ("quad", "cubic", "poly", "sturm_all", "sturm_in", "sys")


def f32(x: float) -> float:
    """Round a double to the nearest binary32 value (returned as a double)."""
    import struct

    return struct.unpack("<f", struct.pack("<f", x))[0]


def tolerance(mp: Any, c: list, z: Any, eps: float) -> Any:
    """Condition bound of one root: 64 eps S / |p'(z)|, or the sqrt form for a multiple root.

    S is the sum of |c_i| |z|^i. Both are first order bounds from the spec of polynomial_roots.
    """
    s = sum(abs(mp.mpf(ci)) * abs(z) ** i for i, ci in enumerate(c))
    d1 = abs(sum(i * mp.mpf(ci) * z ** (i - 1) for i, ci in enumerate(c) if i >= 1))
    d2 = abs(sum(i * (i - 1) * mp.mpf(ci) * z ** (i - 2) for i, ci in enumerate(c) if i >= 2)) / 2
    t = 64 * eps * s
    a = t / d1 if d1 > 0 else mp.inf
    b = mp.sqrt(t / d2) if d2 > 0 else mp.inf
    return min(a, b)


def root_cell(mp: Any, z: Any) -> str:
    """Write one complex root as re:im with 25 digits."""
    return f"{mp.nstr(z.real, 25)}:{mp.nstr(z.imag, 25)}"


def sorted_roots(mp: Any, roots: list) -> list:
    """Sort roots by real part, then imaginary part (rounded at 30 digits for conjugate pairs)."""
    return sorted(roots, key=lambda z: (float(z.real), float(z.imag)))


def poly_row(mp: Any, seen: set, kind: str, typ: str, ident: str, c: list) -> list[str]:
    """One row of kind quad, cubic or poly: coefficients, 50 digit roots, tolerance of each root."""
    key = ",".join(repr(v) for v in c)
    if key in seen or c[-1] == 0:
        return []
    seen.add(key)
    eps = 2.0**-52 if typ == "f64" else 2.0**-23
    roots = mp.polyroots([mp.mpf(v) for v in reversed(c)], maxsteps=500, extraprec=300)
    zs = sorted_roots(mp, [mp.mpc(z) for z in roots])
    tol = [tolerance(mp, c, z, eps) for z in zs]
    cells = [kind, typ, ident, key]
    cells += [";".join(root_cell(mp, z) for z in zs), ";".join(mp.nstr(t, 6) for t in tol)]
    return ["\t".join(cells)]


def quad_rows(mp: Any, rnd: Any, seen: set, typ: str, r: Any) -> list[str]:
    """Quadratic rows of one float type: random, near discriminant 0, cancellation, tiny a."""
    out: list[str] = []

    def emit(ident: str, c: list) -> None:
        out.extend(poly_row(mp, seen, "quad", typ, f"quad.{typ}.{ident}", c))

    for i in range(10):
        a, b, c = (r(rnd.uniform(-4, 4)) for _ in range(3))
        emit(f"rand{i}", [c, b, a])
    for i in range(5):  # discriminant 0 and one rounding step each side
        a, b = r(rnd.uniform(0.5, 3)), r(rnd.uniform(-5, 5))
        c0 = r(b * b / (4 * a))
        step = abs(c0) * 2.0**-20
        for j, c in enumerate((c0, r(c0 + step), r(c0 - step))):
            emit(f"disc{i}.{j}", [c, b, a])
    for i, big in enumerate((1e3, -1e3, 3e5, -3e5)):  # b much larger: cancellation
        emit(f"cancel{i}", [r(rnd.uniform(0.5, 2)), r(big), r(rnd.uniform(0.5, 2))])
    emit("tinya", [r(rnd.uniform(1, 2)), r(rnd.uniform(1, 2)), r(1e-6 * rnd.uniform(1, 2))])
    return out


def cubic_rows(mp: Any, rnd: Any, seen: set, typ: str, r: Any) -> list[str]:
    """Cubic rows of one float type: random, near discriminant 0, large coefficient."""
    out: list[str] = []

    def emit(ident: str, c: list) -> None:
        out.extend(poly_row(mp, seen, "cubic", typ, f"cubic.{typ}.{ident}", c))

    for i in range(10):
        emit(f"rand{i}", [r(rnd.uniform(-4, 4)) for _ in range(4)])
    for i in range(5):  # x^3 + p x + q with the discriminant 0 and each side
        p = r(-rnd.uniform(0.5, 4))
        q0 = 2 * (-p / 3) ** 1.5
        for j, q in enumerate((q0, q0 * (1 + 2.0**-18), q0 * (1 - 2.0**-18))):
            emit(f"disc{i}.{j}", [r(q), r(p), 0.0, 1.0])
    for i, big in enumerate((1e3, -1e3, 1e4)):
        emit(f"big{i}", [r(rnd.uniform(0.5, 2)), r(rnd.uniform(0.5, 2)), r(big), 1.0])
    return out


def separated_roots(mp: Any, rnd: Any, n: int) -> list:
    """Draw n roots (real or conjugate pairs) that are at least 0.3 apart."""
    zs: list = []
    while len(zs) < n:
        if n - len(zs) >= 2 and rnd.random() < 0.5:
            z = mp.mpc(rnd.uniform(-2, 2), rnd.uniform(0.3, 2))
            new = [z, z.conjugate()]
        else:
            new = [mp.mpc(rnd.uniform(-2, 2), 0)]
        if all(abs(u - v) > 0.3 for u in new for v in zs):
            zs += new
    return zs


def polynomial_rows(mp: Any, rnd: Any, seen: set) -> list[str]:
    """Rows of kind quad, cubic and poly."""
    out: list[str] = []
    for typ in ("f64", "f32"):
        r = (lambda v: v) if typ == "f64" else f32
        out += quad_rows(mp, rnd, seen, typ, r) + cubic_rows(mp, rnd, seen, typ, r)
    for i in range(24):  # degree 4 to 8 from separated roots
        c = [mp.mpf(1)]
        for z in separated_roots(mp, rnd, 4 + i % 5):
            c = [x - z * y for x, y in zip(c + [0], [0] + c)]
        coeffs = [float(v.real) for v in reversed(c)]
        out += poly_row(mp, seen, "poly", "f64", f"poly.f64.{i}", coeffs)
    return out


def sturm_factors(rnd: Any, i: int) -> list[tuple[str, Any, int]]:
    """Factors (kind, value, multiplicity) of test polynomial i."""
    from fractions import Fraction

    facs: list[tuple[str, Any, int]] = [
        ("q", Fraction(rnd.randint(-9, 9), rnd.randint(1, 3)), rnd.choice((1, 1, 1, 2)))
        for _ in range(rnd.randint(0, 3))
    ]
    if i % 5 == 0:
        facs.append(("q", Fraction(0), 1))
    if i % 7 == 1:
        facs.extend((("q", Fraction(10**6), 1), ("q", Fraction(1, 10**6), 1)))
    if i % 3 == 0:
        facs.append(("s", rnd.choice((2, 3, 5, 7, 11)), 1))  # x^2 - k, roots +-sqrt(k)
    if i % 4 == 0:
        facs.append(("n", rnd.randint(1, 5), 1))  # x^2 + m, no real root
    return facs or [("n", 1, 1)]


def sturm_poly(mp: Any, facs: list) -> tuple[list, dict, dict]:
    """Integer coefficients, distinct real roots and multiplicities of the product of factors."""
    c = [1]
    roots: dict = {}
    mult_of: dict = {}
    for kind, v, m in facs:
        if kind == "q":
            f = [-v.numerator, v.denominator]
            roots[(kind, v)] = mp.mpf(v.numerator) / v.denominator
        elif kind == "s":
            f = [-v, 0, 1]
            roots[(kind, v)] = mp.sqrt(v)
            roots[(kind, -v)] = -mp.sqrt(v)
        else:
            f = [v, 0, 1]
        for _ in range(m):
            c = [
                sum(c[j] * f[k - j] for j in range(len(c)) if 0 <= k - j < len(f))
                for k in range(len(c) + len(f) - 1)
            ]
        mult_of[(kind, v)] = mult_of.get((kind, v), 0) + m
    return c, roots, mult_of


def sturm_in_rows(mp: Any, rnd: Any, i: int, key: str, facs: list, rs: list) -> list[str]:
    """Rows of kind sturm_in: counts of roots in (lo, hi] with ends on roots and off them."""
    from fractions import Fraction

    out = []
    ends = [Fraction(v) for kind, v, _ in facs if kind == "q"]  # an end exactly on a root
    for j in range(3):
        if ends and j == 0:
            lo = rnd.choice(ends)
        else:
            lo = Fraction(rnd.randint(-40, 10), rnd.randint(1, 4))
        hi = lo + Fraction(rnd.randint(1, 60), rnd.randint(1, 4))
        if j == 1 and ends:
            hi = rnd.choice(ends)
            lo = min(lo, hi - 1)
        flo = mp.mpf(lo.numerator) / lo.denominator
        fhi = mp.mpf(hi.numerator) / hi.denominator
        n = sum(1 for r in rs if flo < r <= fhi)
        cells = ["sturm_in", f"sturm.{i}.{j}", key]
        cells += [str(x) for x in (lo.numerator, lo.denominator, hi.numerator, hi.denominator, n)]
        out.append("\t".join(cells))
    return out


def sturm_rows(mp: Any, rnd: Any, seen: set) -> list[str]:
    """Rows of kind sturm_all and sturm_in built from known factors (exact counts)."""
    out: list[str] = []
    for i in range(30):
        facs = sturm_factors(rnd, i)
        c, roots, mult_of = sturm_poly(mp, facs)
        if len(c) - 1 > 12 or max(abs(x) for x in c) > 2**62 or len(c) < 2:
            continue
        key = ",".join(str(x) for x in c)
        if key in seen:
            continue
        seen.add(key)
        rs = sorted(roots.values())
        pos = sum(1 for r in rs if r > 0)
        neg = sum(1 for r in rs if r < 0)
        mult = int(any(m > 1 for k, m in mult_of.items() if k[0] != "n"))
        gap = min([float(b - a) for a, b in zip(rs, rs[1:])] or [1e9])
        cells = ["sturm_all", f"sturm.{i}", key, str(len(rs)), str(pos), str(neg), str(mult)]
        cells += [repr(gap), ";".join(mp.nstr(r, 35) for r in rs)]
        out.append("\t".join(cells))
        out += sturm_in_rows(mp, rnd, i, key, facs, rs)
    return out


def system_rows(mp: Any, rnd: Any) -> list[str]:
    """Rows of kind sys: family, parameters, start point and the 50 digit root of mp.findroot.

    The parameters come from a drawn point, so a root is near it; the start is within 0.3 of the
    point, and the root that mp.findroot reaches from the start must be within 0.4 of the start.
    """
    fams = {
        "circle_line": (
            2,
            lambda r: (r[0] ** 2 + r[1] ** 2, r[0] - r[1]),
            lambda p: lambda x, y: (x * x + y * y - p[0], x - y - p[1]),
        ),
        "exp_cubic": (
            2,
            lambda r: (mp.exp(r[0]) + r[1], r[0] + r[1] ** 3),
            lambda p: lambda x, y: (mp.exp(x) + y - p[0], x + y**3 - p[1]),
        ),
        "three": (
            3,
            lambda r: (r[0] + r[1] + r[2], r[0] * r[1] + r[2], r[0] - r[1] * r[2]),
            lambda p: lambda x, y, z: (x + y + z - p[0], x * y + z - p[1], x - y * z - p[2]),
        ),
    }
    out = []
    for name, (n, params, make) in fams.items():
        k = tries = 0
        while k < 10 and tries < 200:
            tries += 1
            pt = [rnd.uniform(-2, 2) for _ in range(n)]
            p = [round(float(v), 6) for v in params(pt)]
            x0 = [round(v + rnd.uniform(-0.3, 0.3), 3) for v in pt]
            try:
                r = mp.findroot(make(p), x0, tol=mp.mpf(10) ** -45, maxsteps=60)
            except Exception:  # mpmath raises NoConvergence and ValueError
                continue
            if max(abs(r[i] - x0[i]) for i in range(n)) > 0.4:
                continue
            out.append(
                "\t".join(
                    [
                        "sys",
                        f"sys.{name}.{k}",
                        name,
                        ",".join(map(repr, p)),
                        ",".join(map(repr, x0)),
                        ",".join(mp.nstr(r[i], 30) for i in range(n)),
                    ]
                )
            )
            k += 1
    return out


def new_families(date: str) -> None:
    """Add the rows of the families added since 2026-12-09 to the tsv, at 50 digits."""
    mpmath = importlib.import_module("mpmath")
    with mpmath.workdps(50):
        write_new_families(mpmath, date)


def write_new_families(mpmath: Any, date: str) -> None:
    """Draw the rows of the new families and keep the old rows of the tsv."""
    import random

    mp = mpmath.mp
    rnd = random.Random(20261226)
    seen: set[str] = set()
    for name in (
        "tests/fixtures_polynomial/polynomial_roots.tsv",
        "tests/fixtures_sturm/sturm.tsv",
    ):
        for line in (ROOT / name).read_text(encoding="utf-8").splitlines():
            if not line.startswith("#"):
                f = line.split("\t")
                seen.add(f[3] if "polynomial" in name else f[2])
    systems = (ROOT / "tests/systems_data/systems.tsv").read_text(encoding="utf-8")
    rows = polynomial_rows(mp, rnd, seen) + sturm_rows(mp, rnd, seen)
    rows += [r for r in system_rows(mp, rnd) if r.split("\t")[3] not in systems]
    keep = [
        ln
        for ln in OUT.read_text(encoding="utf-8").splitlines()
        if not ln.startswith((*(k + "\t" for k in NEW_KINDS), "# new-families"))
    ]
    note = (
        f"# new-families: tools/sverif/fresh_points.py --new-families {date} mpmath {mpmath.__version__}; "
        "kinds quad, cubic, poly: kind, type, id, coefficients (constant term first), roots re:im, "
        "tolerance of each root; sturm_all: id, coefficients, distinct, positive, negative, "
        "multiple(0/1), smallest gap, roots; sturm_in: id, coefficients, a_num, a_den, b_num, "
        "b_den, count in (a, b]; sys: id, family, parameters, start, root"
    )
    keep.insert(1, note)
    OUT.write_text("\n".join(keep + rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} new-family rows")


def main() -> None:
    """Draw the fresh rows of both float types and write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=3)
    ap.add_argument("--upstream-src")
    ap.add_argument("--new-families", action="store_true")
    args = ap.parse_args()
    if args.new_families:
        new_families(args.date)
        return
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    gen_fixtures = importlib.import_module("gen_fixtures")
    mpmath = importlib.import_module("mpmath")
    scipy = importlib.import_module("scipy")
    newton = importlib.import_module("scipy.optimize").newton

    gen_fixtures.problems.setup(gen_fixtures.DPS)
    cases = gen_fixtures.scipy_cases()
    old = fixture_keys("problems.tsv") | fixture_keys("problems_f32.tsv")
    lines, logs = [], []
    for kind in ("f64", "f32"):
        rows, _dropped = gen_fixtures.make_rows(kind, cases, args.density)
        kept = 0
        for row in rows:
            if ".dense" not in row[0]:
                continue
            a, b = float(row[3]), float(row[4])
            keys = {(row[1], row[2], repr(a), repr(b))}
            keys.add((row[1], row[2], repr(gen_fixtures.to_f32(a)), repr(gen_fixtures.to_f32(b))))
            if keys & old:
                continue
            row[7] = mpmath.nstr(mpmath.mpf(row[7]), 17)
            lines.append("\t".join([kind, *row]))
            kept += 1
            case = cases.get(row[0].split(".dense")[0], {})
            if kind == "f64" and row[5] != "-" and "fprime" in case:
                p = tuple(float(v) for v in row[2].split(",")) if row[2] != "-" else ()
                for name in ("newton", "halley"):
                    if name == "halley" and "fprime2" not in case:
                        continue
                    xs = iterates(newton, case, p, float(row[5]), halley=name == "halley")
                    logs.append("\t".join([name, row[0], *xs]))
        print(f"{kind}: {kept} fresh rows")
    header = (
        f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mpmath.__version__} "
        f"upstream scipy {scipy.__version__}\n"
        f"# density {args.density}; columns as tests/fixtures/problems.tsv after the kind column; "
        "root_dec has 17 significant digits; '-' = no scipy result; rows of kind newton and "
        "halley: id, then the scipy newton iterates and the f, fprime and fprime2 values scipy "
        "sees there (fprime2 empty for newton)\n"
    )
    cols = "kind\t" + "\t".join(gen_fixtures.COLUMNS)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(header + cols + "\n" + "\n".join(lines + logs) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
