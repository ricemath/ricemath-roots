"""Write tests/fixtures/problems.tsv, problems_f32.tsv and MANIFEST.

Run from the repository root (needs mpmath and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the root of each problem by bisection in mpmath at DPS decimal digits, then a check
that f changes sign across the root at that precision. Route X: scipy.optimize.brentq and
scipy.optimize.toms748 on scipy's own problem functions (scipy/optimize/_tstutils.py) at
their tightest tolerances. The halfwidth column is defined in HEADER_RULE below.
"""

import argparse
import hashlib
import math
import os
import sys
from functools import partial
from importlib import import_module
from pathlib import Path
from typing import Any, cast

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

<<<<<<< HEAD
import mpmath
import numpy
import problems
import scipy
from mpmath import mpf
from scipy.optimize import _tstutils, brentq, toms748
=======
import problems

# Oracle dependencies are loaded at runtime; the offline gate does not need them.
mpmath = import_module("mpmath")
numpy = import_module("numpy")
scipy = import_module("scipy")
mpf = mpmath.mpf
_tstutils = import_module("scipy.optimize._tstutils")
brentq = scipy.optimize.brentq
toms748 = scipy.optimize.toms748
>>>>>>> 54e69e2668d3988c5712c87c987132b7d049ea40

GENERATOR_VERSION = "1.0"
DPS = 60
K = 64
EPS64 = mpf(2) ** -52
COLUMNS = ["id", "family", "params", "a", "b", "x0", "root", "root_dec", "x_brentq", "x_toms748", "halfwidth"]
HEADER_RULE = (
    "halfwidth h: the largest d such that every x within d of the oracle root (inside the bracket) "
    "satisfies flat(x) or |f(x)| <= max(K * 2^-52 * scale(x), U), with K = 64, U = 2^-1074 (f64 file) "
    "or 2^-150 (f32 file: the f64 value is rounded to f32); found by a search on powers of two and "
    "10 bisection steps, then times 1.0001; scale and flat are defined in tools/oracle/problems.py"
)


def fmt(v):
    """Shortest text that reads back to the same binary64 value."""
    return repr(float(v))


def bisect_mp(f, a, b):
    fa, fb = f(a), f(b)
    if fa == 0:
        return a
    if fb == 0:
        return b
    assert fa * fb < 0, "no sign change"
    for _ in range(1400):
        mid = (a + b) / 2
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm < 0) == (fa < 0):
            a, fa = mid, fm
        else:
            b = mid
        if abs(b - a) <= mpf(10) ** (-(DPS - 5)) * max(abs(mid), mpf(2) ** -1100):
            break
    return (a + b) / 2


def sign(v):
    return (v > 0) - (v < 0)


def check_sign_change(f, r):
    d = mpf(10) ** (-(DPS - 10)) * max(abs(r), mpf(1))
    lo, hi, mid = f(r - d), f(r + d), f(r)
    assert mid == 0 or sign(lo) * sign(hi) <= 0, f"no sign change around {r}"


def halfwidth(fam, p, r, side, limit, under):
    def cond(d):
        x = r + side * d
        if fam.flat(x, p):
            return True
        return abs(fam.f(x, p)) <= max(K * EPS64 * fam.scale(x, p), under)

    if limit <= 0:
        return mpf(0)
    lo_e, hi_e = -1100, math.floor(float(mpmath.log(limit, 2)))
    if not cond(mpf(2) ** lo_e):
        return mpf(0)
    if cond(limit):
        return limit
    if cond(mpf(2) ** hi_e):
        lo, hi = mpf(2) ** hi_e, limit
    else:
        while hi_e - lo_e > 1:
            mid_e = (lo_e + hi_e) // 2
            if cond(mpf(2) ** mid_e):
                lo_e = mid_e
            else:
                hi_e = mid_e
        lo, hi = mpf(2) ** lo_e, mpf(2) ** hi_e
    for _ in range(10):
        mid = (lo + hi) / 2
        if cond(mid):
            lo = mid
        else:
            hi = mid
    return hi


def scipy_cases():
    out = {}
    for coll in ("original", "aps", "chandrupatla"):
        for d in _tstutils.get_tests(coll):
            out.setdefault(d["ID"], d)
    return out


def route_x(case: dict[str, Any], a, b):
    eps = numpy.finfo(float).eps
    res = []
    for solver in (brentq, toms748):
        try:
            x, info = cast(tuple[float, Any], solver(
                case["f"], a, b, args=tuple(case.get("args", ())), xtol=5e-324,
                rtol=4 * eps, maxiter=2000, full_output=True))
            res.append(fmt(x) if info.converged else "-")
        except (ValueError, RuntimeError, ZeroDivisionError, OverflowError):
            res.append("-")
    return res


def to_f32(v):
    return float(numpy.float32(v))


def samples(cases, density):
    """Keep the catalog rows, then insert parameter or bracket samples between them.

    Integer powers stay integers. Where a parameter interval has no further distinct
    values (including singleton families), sample brackets towards the oracle root.
    Each original row contributes exactly density samples before the usual drops.

    Given the catalog, density one retains every original row in order; density ten
    inserts distinct samples in every family, retaining those rows as a subset.
    Run with python3 -m doctest tools/oracle/gen_fixtures.py (oracle dependencies needed).

    >>> problems.setup(DPS)
    >>> cases = scipy_cases()
    >>> base = [row for row, _ in samples(cases, 1)]
    >>> base == problems.ROWS
    True
    >>> dense = [row for row, _ in samples(cases, 10)]
    >>> dense[::10] == base and len(dense) == 10 * len(base)
    True
    >>> all(sum(r[1] == fam for r in dense) == 10 * sum(r[1] == fam for r in base)
    ...     for fam in problems.FAMILIES)
    True
    >>> len({r[0] for r in dense}) == len(dense)
    True
    >>> all(len({r[1:] for r in dense[i:i + 10]}) == 10
    ...     for i in range(0, len(dense), 10))
    True
    >>> all(isinstance(r[2][0], int) for r in dense
    ...     if r[1] in ('aps04', 'aps08', 'aps10'))
    True
    """
    for index, row in enumerate(problems.ROWS):
        rid, famname, p, a, b, x0 = row
        sc = cases[rid]
        assert tuple(float(v) for v in sc["bracket"]) == (a, b), rid
        assert tuple(float(v) for v in sc.get("args", ())) == tuple(float(v) for v in p), rid
        if x0 is not None:
            assert float(sc["x0"]) == x0, rid
        yield row, sc
        if density == 1:
            continue
        following = problems.ROWS[index + 1] if index + 1 < len(problems.ROWS) else None
        next_params = (following[2] if p and following is not None
                       and following[1] == famname and following[3:5] == (a, b) else p)
        used = {p}
        root = None
        for j in range(1, density):
            t = j / density
            params = p
            if next_params != p:
                params = tuple(v + (w - v) * t for v, w in zip(p, next_params))
                if famname in ("aps04", "aps08", "aps10"):
                    params = (int(params[0]),) + params[1:]
            aa, bb, start = a, b, x0
            if params in used or params == next_params:
                params = p
                if root is None:
                    fam = problems.FAMILIES[famname]
                    root = float(bisect_mp(partial(fam.f, p=p), mpf(a), mpf(b)))
                aa, bb = a + (root - a) * t, b + (root - b) * t
                start = None if x0 is None else aa + (bb - aa) / 2
            used.add(params)
            dense_id = f"{rid}.dense{j}"
            case = sc | {"args": params, "bracket": (aa, bb), "x0": start}
            yield (dense_id, famname, params, aa, bb, start), case


def make_rows(kind, cases, density=1):
    under = mpf(2) ** (-1074 if kind == "f64" else -150)
    out, dropped = [], []
    for (rid, famname, p, a, b, x0), sc in samples(cases, density):
        fam = problems.FAMILIES[famname]
        if kind == "f32":
            a, b = to_f32(a), to_f32(b)
            x0 = None if x0 is None else to_f32(x0)
<<<<<<< HEAD
        f = lambda x: fam.f(x, p)
=======
        f = partial(fam.f, p=p)
>>>>>>> 54e69e2668d3988c5712c87c987132b7d049ea40
        try:
            fa, fb = f(mpf(a)), f(mpf(b))
        except ZeroDivisionError:
            dropped.append(f"{rid}: f is not defined at an end of the bracket")
            continue
        limit_f = mpf(2) ** (128 if kind == "f32" else 1024)
        if not (sign(fa) * sign(fb) <= 0 and abs(fa) < limit_f and abs(fb) < limit_f):
            dropped.append(f"{rid}: no sign change or no finite value at the ends of the bracket")
            continue
        r = bisect_mp(f, mpf(a), mpf(b))
        check_sign_change(f, r)
        h = max(halfwidth(fam, p, r, -1, r - a, under), halfwidth(fam, p, r, 1, b - r, under))
        h = h * mpf("1.0001")
        xb, xt = route_x(sc, a, b)
        for xs in (xb, xt):
            if xs != "-":
                err = abs(mpf(float(xs)) - r)
                bound = 8 * EPS64 * abs(r) + h + mpf(2) ** -1070
                assert err <= bound, f"{rid}: scipy {xs} is {err} from the oracle root, bound {bound}"
        params = ",".join(repr(v) for v in p) if p else "-"
        out.append([rid, famname, params, fmt(a), fmt(b), "-" if x0 is None else fmt(x0),
                    fmt(r), mpmath.nstr(r, 30), xb, xt, fmt(h)])
    return out, dropped


def write(path, kind, rows, dropped, date, density=1):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; python "
                 f"{sys.version.split()[0]}; mpmath {mpmath.__version__}; scipy {scipy.__version__}; "
                 f"numpy {numpy.__version__}; date {date}\n")
        fh.write(f"# file: {kind} problems; {len(rows)} rows; dropped {len(dropped)}\n")
        if density > 1:
            fh.write(f"# density: {density}\n")
        fh.write(f"# route O: bisection in mpmath at {DPS} digits, sign change checked at that precision; "
                 "root is the nearest binary64 value, root_dec 30 digits\n")
        fh.write("# route X: scipy.optimize.brentq and toms748 on scipy's own _tstutils.py functions, "
                 "xtol=5e-324, rtol=4*eps, maxiter=2000; '-' = no converged result\n")
        fh.write(f"# {HEADER_RULE}\n")
        fh.writelines(f"# dropped: {d}\n" for d in dropped)
        fh.write("\t".join(COLUMNS) + "\n")
        fh.writelines("\t".join(row) + "\n" for row in rows)


def sha256(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.abspath(os.path.join(here, "..", ".."))
    if args.density > 1:
        if args.out is None:
            ap.error("--out is required when --density is greater than 1")
        out = os.path.realpath(args.out)
        fixtures = os.path.realpath(os.path.join(root, "tests", "fixtures"))
        if os.path.commonpath((out, fixtures)) in (out, fixtures):
            ap.error("dense output must be separate from tests/fixtures")
        for name in ("problems.tsv", "problems_f32.tsv", "MANIFEST"):
            destination = os.path.join(out, name)
            resolved = os.path.realpath(destination)
            if os.path.commonpath((resolved, fixtures)) == fixtures:
                ap.error("dense output files must not link into tests/fixtures")
            if Path(destination).exists() and any(
                os.path.samefile(destination, os.path.join(fixtures, original))
                for original in ("problems.tsv", "problems_f32.tsv", "MANIFEST")
            ):
                ap.error("dense output files must not alias tests/fixtures")
    args.out = args.out if args.out is not None else "tests/fixtures"
    Path(args.out).mkdir(parents=True, exist_ok=True)
    problems.setup(DPS)
    cases = scipy_cases()
    files = []
    for kind, name in (("f64", "problems.tsv"), ("f32", "problems_f32.tsv")):
        rows, dropped = make_rows(kind, cases, args.density)
        path = os.path.join(args.out, name)
        write(path, kind, rows, dropped, args.date, args.density)
        files.append((path, len(rows)))
        print(f"{path}: {len(rows)} rows, {len(dropped)} dropped")
    tracked = files + [(os.path.join(here, "problems.py"), 0), (os.path.abspath(__file__), 0)]
    with open(os.path.join(args.out, "MANIFEST"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.\n")
        for path, n in tracked:
            rel = os.path.relpath(os.path.abspath(path), root)
            fh.write(f"{sha256(path)}  {n}  {rel}\n")


if __name__ == "__main__":
    main()
