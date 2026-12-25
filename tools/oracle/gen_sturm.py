"""Write tests/fixtures_sturm/sturm.tsv: integer polynomials with a known count of real roots.

Run from the repository root:
    python3 -I tools/oracle/gen_sturm.py

Shares no code with the crate (Python integers, fractions.Fraction and decimal only). Each of the
100 rows is built from chosen factors: linear factors (2x - k) (roots k/2, some repeated),
irrational factors (x^2 - m) with m not a square, and irreducible quadratics (x^2 + b x + c with
b^2 < 4c). The true number of DISTINCT real roots is known from the factors, in total and in
3 half-open intervals (a, b] with rational ends (exact comparison; irrational roots are
compared by squares). Degree 1 to 12, coefficients below 2^62. The seed is fixed.

Columns (the last: 1 when all roots are real and 1 or more apart): id, degree, coefficients (comma list, constant term first), distinct real roots,
real roots (decimal, 30 digits, ';' list, rising), intervals ('an/ad,bn/bd:count' ';' list).
"""

import hashlib
import random
from decimal import Decimal, getcontext
from fractions import Fraction
from pathlib import Path

getcontext().prec = 40
SQUARES = {i * i for i in range(0, 50)}
NONSQ = [2, 3, 5, 6, 7, 8, 10]


def polymul(a, b):
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return out


def root_le(kind, val, r):
    """True when the root is <= the Fraction r. kind: ('q', Fraction) or ('s', sign, m)."""
    if kind == "q":
        return val <= r
    sign, m = val
    if sign > 0:
        return r >= 0 and m <= r * r
    return r >= 0 or m >= r * r


def make(rng):
    while True:
        poly = [1]
        deg_target = rng.randint(1, 12)
        if rng.random() < 0.5:
            deg_target = rng.randint(1, 7)
        has_quad = False
        roots = {}  # key -> (kind, val, decimal)
        while len(poly) - 1 < deg_target:
            room = deg_target - (len(poly) - 1)
            choice = rng.choice(["lin", "lin", "rep", "irr", "quad"])
            if choice in ("lin", "rep"):
                k = rng.randint(-6, 6)
                poly = polymul(poly, [-k, 2])
                roots[("q", Fraction(k, 2))] = (Fraction(k, 2), Decimal(k) / 2)
            elif choice == "irr" and room >= 2:
                m = rng.choice(NONSQ)
                poly = polymul(poly, [-m, 0, 1])
                for s in (1, -1):
                    roots[("s", (s, m))] = (None, s * Decimal(m).sqrt())
            elif choice == "quad" and room >= 2:
                b = rng.randint(-4, 4)
                c = rng.randint(b * b // 4 + 1, b * b // 4 + 6)
                poly = polymul(poly, [c, b, 1])
                has_quad = True
        if max(abs(x) for x in poly) >= 2**62:
            continue
        return poly, roots, has_quad


def count_in(roots, a, b):
    n = 0
    for (kind, val), _ in roots.items():
        if root_le(kind, val, b) and not root_le(kind, val, a):
            n += 1
    return n


def main():
    rng = random.Random(20261225)
    rows = []
    for i in range(100):
        poly, roots, has_quad = make(rng)
        ordered = sorted(roots.items(), key=lambda kv: kv[1][1])
        ivs = []
        for _ in range(3):
            a = Fraction(rng.randint(-40, 39), rng.randint(1, 4))
            b = a + Fraction(rng.randint(1, 60), rng.randint(1, 4))
            ivs.append(f"{a.numerator}/{a.denominator},{b.numerator}/{b.denominator}:{count_in(roots, a, b)}")
        vals = [v[1][1] for _, v in ordered]
        gaps_ok = all(b - a >= 1 for a, b in zip(vals, vals[1:]))
        well = "1" if (gaps_ok and not has_quad) else "0"
        rows.append("\t".join([
            f"sturm-{i:03d}", str(len(poly) - 1), ",".join(map(str, poly)), str(len(roots)),
            ";".join(f"{v[1][1]:.30f}" for v in ordered), ";".join(ivs), well,
        ]))
    root = Path(__file__).resolve().parents[2]
    out = root / "tests" / "fixtures_sturm"
    out.mkdir(exist_ok=True)
    src = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    text = f"# generator: tools/oracle/gen_sturm.py 1.0; seed 20261225; generator sha256 {src}\n"
    text += "id\tdegree\tcoefficients\tdistinct_real_roots\treal_roots\tintervals\twell_separated\n" + "\n".join(rows) + "\n"
    (out / "sturm.tsv").write_text(text)


if __name__ == "__main__":
    main()
