"""Write tests/fixtures_polynomial/polynomial_roots.tsv and its MANIFEST (mpmath, 60 digits).

Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_polynomial.py --date YYYY-MM-DD

Shares no code with the crate. Each row is a polynomial with coefficients that are binary64
values (constant term first), its roots (mpmath, 40 digits) and, for each root, the numbers
the test needs for its tolerance. The generator multiplies the roots back and checks the
coefficients (self-check, 1e-35 relative to the sum of |c_i|).

Columns: id, note, n, coefficients (comma list, repr of binary64), roots (re:im, ';' list),
kappa (';' list: m! B(r) / |p^(m)(r)| with B(r) = sum |c_i| |r|^i), mult (';' list: the
multiplicity m of each root). The stop test of the crate gives |p(z)| <= 4 n eps B, so the
distance to a root of multiplicity m is about (4 n eps kappa)^(1/m).
"""

import argparse
import hashlib
import math
import os
import sys
from pathlib import Path
from typing import Any, TypeAlias

import mpmath
from mpmath import mp, mpc, mpf

setattr(mp, "dps", 60)  # noqa: B010
HEADER = (
    "# generator: tools/oracle/gen_polynomial.py 1.0; python {}; mpmath {}; date {}; "
    "precision 60 digits"
)
Num: TypeAlias = Any


def expand(roots: list[Num]) -> list[Num]:
    """Return the coefficients (constant first) of the product of (x - r)."""
    c: list[Num] = [mpf(1)]
    for r in roots:
        c = [
            (c[i - 1] if i > 0 else 0) - r * (c[i] if i < len(c) else 0) for i in range(len(c) + 1)
        ]
    return c


def evalp(c: list[Num], z: Num) -> Num:
    """Evaluate the polynomial at z by Horner's rule."""
    v: Num = mpc(0)
    for a in reversed(c):
        v = v * z + a
    return v


def deriv(c: list[Num], m: int) -> list[Num]:
    """Return the coefficients of the m-th derivative."""
    for _ in range(m):
        c = [i * c[i] for i in range(1, len(c))]
    return c


def mp_roots(c: list[Num]) -> list[Num]:
    """Return all roots with mpmath's polyroots."""
    return mpmath.polyroots(list(reversed(c)), maxsteps=4000, extraprec=400)


def newton(c: list[Num], r0: Num) -> Num:
    """Refine a root by Newton's method at 60 digits."""
    z, dc = mpc(r0), deriv(c, 1)
    for _ in range(80):
        z -= evalp(c, z) / evalp(dc, z)
    return z


def kappa(c: list[Num], r: Num, m: int) -> Num:
    """Return m! B(r) / |p^(m)(r)| with B(r) = sum |c_i| |r|^i."""
    b = sum(abs(a) * abs(r) ** i for i, a in enumerate(c))
    d = abs(evalp(deriv(c, m), r))
    return mpf(0) if b == 0 else math.factorial(m) * b / d


def check_back(c: list[Num], roots: list[Num]) -> None:
    """Multiply the roots back and compare with the coefficients."""
    back = expand(roots)
    scale = sum(abs(a) for a in c) / abs(c[-1])
    err = max(abs(back[i] - c[i] / c[-1]) for i in range(len(c)))
    assert err <= mpf(10) ** -35 * scale, (err, scale)


def fmt(z: Num) -> str:
    """Format a root as re:im with 40 digits."""
    z = mpc(z)
    return f"{mpmath.nstr(z.real, 40)}:{mpmath.nstr(z.imag, 40)}"


def row(rid: str, note: str, c: list[Num], roots: list[Num], mults: list[int]) -> str:
    """Return one TSV data row after the multiply-back check."""
    check_back(c, roots)
    ks = [kappa(c, r, m) for r, m in zip(roots, mults, strict=True)]
    return "\t".join(
        [
            rid,
            note,
            str(len(c) - 1),
            ",".join(repr(float(a)) for a in c),
            ";".join(fmt(r) for r in roots),
            ";".join(str(mpmath.nstr(k, 20)) for k in ks),
            ";".join(str(m) for m in mults),
        ]
    )


def rounded(cs: list[Num]) -> list[Num]:
    """Round each coefficient to binary64 (and back to mpmath)."""
    return [mpf(float(a)) for a in cs]


class Lcg:
    """A small seeded generator (64-bit linear congruential), so the rows are reproducible."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def next_unit(self) -> float:
        """Return the next value in [-1, 1)."""
        self.state = (6364136223846793005 * self.state + 1442695040888963407) % 2**64
        return (self.state >> 11) / 2**52 - 1.0

    def degree(self) -> int:
        """Return the next integer in 1..60."""
        return 1 + int((self.next_unit() + 1.0) * 30.0)


def rows() -> list[str]:
    """Return all data rows."""
    out = []
    rng = Lcg(20261224)
    degrees = sorted({1, 2, 3, 4, 5, 60, *(rng.degree() for _ in range(14))})
    for n in degrees:
        c = rounded([rng.next_unit() for _ in range(n + 1)])
        note = "random coefficients in [-1, 1]"
        out.append(row(f"random.{n:02d}", note, c, mp_roots(c), [1] * n))
    for n in (10, 20):
        c = rounded(expand([mpf(k) for k in range(1, n + 1)]))
        note = "roots 1..n; coefficients rounded to binary64"
        out.append(row(f"wilkinson.{n}", note, c, mp_roots(c), [1] * n))
    unity = [mpmath.expjpi(mpf(2 * k) / 100) for k in range(100)]
    out.append(row("unity.100", "x^100 - 1", rounded([-1, *[0] * 99, 1]), unity, [1] * 100))
    roots: list[Num] = [mpf(1), mpf(1), mpf(3), mpf(-2)]
    note = "(x-1)^2 (x-3) (x+2): a double root"
    out.append(row("double.1", note, rounded(expand(roots)), roots, [2, 2, 1, 1]))
    roots = [mpf(0), mpf(0), mpf(1), mpf(-2), mpf(3)]
    note = "x^2 (x-1)(x+2)(x-3): a double root at 0"
    out.append(row("zero.2", note, rounded(expand(roots)), roots, [2, 2, 1, 1, 1]))
    wide: list[Num] = [mpf(10) ** e for e in (-100, -50, 0, 50, 100)]
    c = rounded(expand(wide))
    note = "roots 1e-100 .. 1e100; coefficients 1 to 1e150"
    out.append(row("wide.p150", note, c, [newton(c, r) for r in wide], [1] * 5))
    c = rounded([a * mpf(10) ** -150 for a in expand(wide)])
    note = "the same, times 1e-150; coefficients 1e-150 to 1"
    out.append(row("wide.m150", note, c, [newton(c, r) for r in wide], [1] * 5))
    return out


def sha(path: Path) -> str:
    """Return the SHA-256 digest of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write the fixture and its MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    here = Path(os.path.normpath(Path(__file__).absolute())).parent
    out = here.parent.parent / "tests" / "fixtures_polynomial"
    out.mkdir(parents=True, exist_ok=True)
    data = rows()
    head = HEADER.format(sys.version.split()[0], mpmath.__version__, args.date)
    cols = "id\tnote\tn\tcoefficients\troots\tkappa\tmult"
    path = out / "polynomial_roots.tsv"
    path.write_text("\n".join([head, cols, *data]) + "\n", encoding="utf-8", newline="\n")
    title = (
        "# sha256, data rows and path of the polynomial fixture and its generator. "
        "Written by tools/oracle/gen_polynomial.py."
    )
    man = [
        title,
        f"{sha(path)}  {len(data)}  tests/fixtures_polynomial/polynomial_roots.tsv",
        f"{sha(here / 'gen_polynomial.py')}  0  tools/oracle/gen_polynomial.py",
    ]
    (out / "MANIFEST").write_text("\n".join(man) + "\n", encoding="utf-8", newline="\n")
    print(f"{path}: {len(data)} rows")


if __name__ == "__main__":
    main()
