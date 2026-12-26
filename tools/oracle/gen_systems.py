"""Write tests/systems_data/systems.tsv: reference roots of small nonlinear systems.

Run from the repository root (needs mpmath; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_systems.py --date YYYY-MM-DD

The roots come from mpmath (multidimensional Newton at DPS digits, or an exact solve for the
linear system). The generator shares no code with the crate. Columns, tab separated:
name, n, x0 (floats, `;` between values), data (floats of the problem, `;`), root (decimal text at
DPS digits, `;`; `none` when the system has no root). The sha256 of the data file is written to
tests/systems_data/SHA256 and checked by tests/system.rs.
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

mpmath = import_module("mpmath")
mp = mpmath.mp
DPS = 50
VERSION = 1


def fmt_floats(values: list[float]) -> str:
    """Shortest round-trip text of floats, joined by `;`."""
    return ";".join(repr(float(v)) for v in values)


def fmt_roots(values: list) -> str:
    """Decimal text at 40 digits, joined by `;`."""
    return ";".join(mp.nstr(v, 40, min_fixed=-50, max_fixed=50) for v in values)


def newton_root(fn: Callable[[list], list], x0: list[float]) -> list:
    """Newton's method at DPS digits with the mpmath numeric Jacobian; `fn` takes a list."""
    x = mp.matrix([mp.mpf(v) for v in x0])
    for _ in range(200):
        fx = mp.matrix(fn(list(x)))
        step = mp.lu_solve(mp.jacobian(lambda *a: fn(list(a)), list(x)), -fx)
        x += step
        if mp.norm(step) < mp.mpf(10) ** (-DPS + 8):
            return [x[i] for i in range(len(x0))]
    msg = "Newton did not converge"
    raise ValueError(msg)


def linear() -> tuple[str, list[float], list[float], list]:
    """Return A x = b with A_ij = 1/(i+j+2) (+4 on the diagonal) and b_i = i + 1, n = 4."""
    n = 4
    a = [
        [mp.mpf(float(mp.mpf(4 if i == j else 0) + mp.mpf(1) / (i + j + 2))) for j in range(n)]
        for i in range(n)
    ]
    b = [mp.mpf(i + 1) for i in range(n)]
    root = mp.lu_solve(mp.matrix(a), mp.matrix(b))
    data = [float(a[i][j]) for i in range(n) for j in range(n)] + [float(v) for v in b]
    return "linear4", [0.0] * n, data, [root[i] for i in range(n)]


def rosenbrock() -> tuple[str, list[float], list[float], list]:
    """F = (10 (x2 - x1^2), 1 - x1) from (-1.2, 1)."""
    root = newton_root(lambda v: [10 * (v[1] - v[0] ** 2), 1 - v[0]], [-1.2, 1.0])
    return "rosenbrock", [-1.2, 1.0], [], root


def powell_singular() -> tuple[str, list[float], list[float], list]:
    """Powell singular function from (3, -1, 0, 1); the root is 0 (singular Jacobian there)."""
    return "powell_singular", [3.0, -1.0, 0.0, 1.0], [], [mp.mpf(0)] * 4


def boundary10() -> tuple[str, list[float], list[float], list]:
    """Discrete boundary value problem, n = 10.

    F_i = 2 x_i - x_{i-1} - x_{i+1} + h^2 (x_i + t_i + 1)^3 / 2.
    """
    n = 10
    h = mp.mpf(1) / (n + 1)

    def fn(x: list) -> list:
        xs = [mp.mpf(0), *x, mp.mpf(0)]
        return [
            2 * xs[i] - xs[i - 1] - xs[i + 1] + h * h * (xs[i] + i * h + 1) ** 3 / 2
            for i in range(1, n + 1)
        ]

    start = [float(i * h * (i * h - 1)) for i in range(1, n + 1)]
    return "boundary10", start, [], newton_root(fn, start)


def circle_hyperbola() -> tuple[str, list[float], list[float], list]:
    """x^2 + y^2 = 4 and x y = 1 from (2, 0.5)."""
    root = newton_root(lambda v: [v[0] ** 2 + v[1] ** 2 - 4, v[0] * v[1] - 1], [2.0, 0.5])
    return "circle_hyperbola", [2.0, 0.5], [], root


def no_root() -> tuple[str, list[float], list[float], list]:
    """F = x^2 + 1 from 1: no real root; |F| has its minimum at x = 0."""
    return "no_root", [1.0], [], []


def main() -> None:
    """Write the data file and its sha256."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    mp.dps = DPS
    out = Path("tests/systems_data")
    out.mkdir(parents=True, exist_ok=True)
    lines = [
        (
            f"# generator: tools/oracle/gen_systems.py v{VERSION}; "
            f"python {sys.version.split()[0]}; "
            f"mpmath {mpmath.__version__}; date {args.date}; precision {DPS} digits"
        ),
        "name\tn\tx0\tdata\troot",
    ]
    for make in (linear, rosenbrock, powell_singular, boundary10, circle_hyperbola, no_root):
        name, x0, data, root = make()
        roots = fmt_roots(root) if root else "none"
        lines.append(f"{name}\t{len(x0)}\t{fmt_floats(x0)}\t{fmt_floats(data)}\t{roots}")
    body = "\n".join(lines) + "\n"
    (out / "systems.tsv").write_text(body, encoding="utf-8")
    (out / "SHA256").write_text(hashlib.sha256(body.encode()).hexdigest() + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
