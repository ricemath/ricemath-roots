"""Write tests/fixtures_polynomial/polynomial_roots.tsv and its MANIFEST (mpmath, 60 digits).

Run from the repository root:  nice -n 10 python3 -I tools/oracle/gen_polynomial.py --date YYYY-MM-DD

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
import random
import sys
from pathlib import Path

import mpmath
from mpmath import mp, mpc, mpf

mp.dps = 60
HEADER = "# generator: tools/oracle/gen_polynomial.py 1.0; python {}; mpmath {}; date {}; precision 60 digits"


def expand(roots):
    """Coefficients (constant first) of the product of (x - r) in mpmath."""
    c = [mpf(1)]
    for r in roots:
        c = [(c[i - 1] if i > 0 else 0) - r * (c[i] if i < len(c) else 0) for i in range(len(c) + 1)]
    return c


def evalp(c, z):
    v = mpc(0)
    for a in reversed(c):
        v = v * z + a
    return v


def deriv(c, m):
    for _ in range(m):
        c = [i * c[i] for i in range(1, len(c))]
    return c


def mp_roots(c):
    return mpmath.polyroots(list(reversed(c)), maxsteps=4000, extraprec=400)


def newton(c, r0):
    z, dc = mpc(r0), deriv(c, 1)
    for _ in range(80):
        z = z - evalp(c, z) / evalp(dc, z)
    return z


def kappa(c, r, m):
    b = sum(abs(a) * abs(r) ** i for i, a in enumerate(c))
    d = abs(evalp(deriv(c, m), r))
    return mpf(0) if b == 0 else math.factorial(m) * b / d


def check_back(c, roots):
    back = expand(roots)
    lead = c[-1]
    scale = sum(abs(a) for a in c) / abs(lead)
    err = max(abs(back[i] - c[i] / lead) for i in range(len(c)))
    assert err <= mpf(10) ** -35 * scale, (err, scale)


def fmt(z):
    return f"{mpmath.nstr(z.real, 40)}:{mpmath.nstr(z.imag, 40)}"


def row(rid, note, c, roots, mults):
    n = len(c) - 1
    check_back(c, roots)
    ks = [kappa(c, r, m) for r, m in zip(roots, mults)]
    return "\t".join(
        [
            rid,
            note,
            str(n),
            ",".join(repr(float(a)) for a in c),
            ";".join(fmt(mpc(r)) for r in roots),
            ";".join(mpmath.nstr(k, 20) for k in ks),
            ";".join(str(m) for m in mults),
        ]
    )


def rounded(cs):
    return [mpf(float(a)) for a in cs]


def rows():
    out = []
    rng = random.Random(20261224)
    degrees = sorted({1, 2, 3, 4, 5, 60, *(rng.randint(1, 60) for _ in range(14))})
    for n in degrees:
        c = rounded([rng.uniform(-1, 1) for _ in range(n + 1)])
        out.append(row(f"random.{n:02d}", "random coefficients in [-1, 1]", c, mp_roots(c), [1] * n))
    for n in (10, 20):
        c = rounded(expand([mpf(k) for k in range(1, n + 1)]))
        out.append(row(f"wilkinson.{n}", "roots 1..n; coefficients rounded to binary64", c, mp_roots(c), [1] * n))
    c = rounded([-1] + [0] * 99 + [1])
    unity = [mpmath.expjpi(mpf(2 * k) / 100) for k in range(100)]
    out.append(row("unity.100", "x^100 - 1", c, unity, [1] * 100))
    roots = [mpf(1), mpf(1), mpf(3), mpf(-2)]
    out.append(row("double.1", "(x-1)^2 (x-3) (x+2): a double root", rounded(expand(roots)), roots, [2, 2, 1, 1]))
    roots = [mpf(0), mpf(0), mpf(1), mpf(-2), mpf(3)]
    out.append(row("zero.2", "x^2 (x-1)(x+2)(x-3): a double root at 0", rounded(expand(roots)), roots, [2, 2, 1, 1, 1]))
    wide = [mpf(10) ** e for e in (-100, -50, 0, 50, 100)]
    c = rounded(expand(wide))
    out.append(row("wide.p150", "roots 1e-100 .. 1e100; coefficients 1 to 1e150", c, [newton(c, r) for r in wide], [1] * 5))
    c = rounded([a * mpf(10) ** -150 for a in expand(wide)])
    out.append(row("wide.m150", "the same, times 1e-150; coefficients 1e-150 to 1", c, [newton(c, r) for r in wide], [1] * 5))
    return out


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    here = Path(os.path.normpath(Path(__file__).absolute())).parent
    root = here.parent.parent
    out = root / "tests" / "fixtures_polynomial"
    out.mkdir(parents=True, exist_ok=True)
    data = rows()
    head = HEADER.format(sys.version.split()[0], mpmath.__version__, args.date)
    cols = "id\tnote\tn\tcoefficients\troots\tkappa\tmult"
    path = out / "polynomial_roots.tsv"
    path.write_text("\n".join([head, cols, *data]) + "\n", encoding="utf-8", newline="\n")
    man = [
        "# sha256, data rows and path of the polynomial fixture and its generator. Written by tools/oracle/gen_polynomial.py.",
        f"{sha(path)}  {len(data)}  tests/fixtures_polynomial/polynomial_roots.tsv",
        f"{sha(here / 'gen_polynomial.py')}  0  tools/oracle/gen_polynomial.py",
    ]
    (out / "MANIFEST").write_text("\n".join(man) + "\n", encoding="utf-8", newline="\n")
    print(f"{path}: {len(data)} rows")


if __name__ == "__main__":
    main()
