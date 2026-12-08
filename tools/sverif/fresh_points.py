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


def main() -> None:
    """Draw the fresh rows of both float types and write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=3)
    ap.add_argument("--upstream-src")
    args = ap.parse_args()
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
