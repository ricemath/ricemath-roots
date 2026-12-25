"""Write tests/fixtures_sturm/sturm.tsv: integer polynomials with a known count of real roots.

Run from the repository root:
    python3 -I tools/oracle/gen_sturm.py

Shares no code with the crate (Python integers, fractions.Fraction and decimal only). Each of
the 100 rows is built from chosen factors: linear factors (2x - k) (some repeated), irrational
factors (x^2 - m) with m not a square, and irreducible quadratics (x^2 + b x + c with
b^2 < 4c). The true number of DISTINCT real roots is known from the factors, in total and in
3 half-open intervals (a, b] with rational ends (exact comparison; irrational roots are
compared by squares). Degree 1 to 12, coefficients below 2^62. The seed is fixed.

Columns: id, degree, coefficients (comma list, constant term first), distinct real roots,
real roots (decimal, 30 digits, ';' list, rising), intervals ('an/ad,bn/bd:count' ';' list),
well_separated (1 when all roots are real and 1 or more apart).
"""

import hashlib
import itertools
import operator
from collections.abc import Sequence
from decimal import Context, Decimal, setcontext
from fractions import Fraction
from pathlib import Path
from typing import TypeVar

T = TypeVar("T")

setcontext(Context(prec=40))
NONSQ = [2, 3, 5, 6, 7, 8, 10]


class Rng:
    """A fixed linear congruential generator (64 bit), so the rows never change."""

    def __init__(self, seed: int) -> None:
        """Start with a seed."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return an integer in 0 .. n - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 33) % n

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in lo .. hi."""
        return lo + self.below(hi - lo + 1)

    def random(self) -> float:
        """Return a float in 0 .. 1."""
        return self.below(1_000_000) / 1_000_000

    def choice(self, items: Sequence[T]) -> T:
        """Return one item."""
        return items[self.below(len(items))]


Roots = dict[tuple[str, int, int], Decimal]


def polymul(a: list[int], b: list[int]) -> list[int]:
    """Multiply two integer polynomials (constant term first)."""
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return out


def root_le(key: tuple[str, int, int], r: Fraction) -> bool:
    """Tell if a root is at most r. Key (q, k, 2): root k/2. Key (s, sign, m): sign*sqrt(m)."""
    kind, x, y = key
    if kind == "q":
        return Fraction(x, y) <= r
    if x > 0:
        return r >= 0 and y <= r * r
    return r >= 0 or y >= r * r


def make(rng: Rng) -> tuple[list[int], Roots, bool]:
    """Build one polynomial, its distinct real roots and a flag for irreducible quadratics."""
    while True:
        poly = [1]
        deg_target = rng.randint(1, 12)
        if rng.random() < 0.5:
            deg_target = rng.randint(1, 7)
        has_quad = False
        roots: Roots = {}
        while len(poly) - 1 < deg_target:
            room = deg_target - (len(poly) - 1)
            choice = rng.choice(["lin", "lin", "rep", "irr", "quad"])
            if choice in ("lin", "rep"):
                k = rng.randint(-6, 6)
                poly = polymul(poly, [-k, 2])
                roots[("q", k, 2)] = Decimal(k) / 2
            elif choice == "irr" and room >= 2:
                m = rng.choice(NONSQ)
                poly = polymul(poly, [-m, 0, 1])
                for s in (1, -1):
                    roots[("s", s, m)] = s * Decimal(m).sqrt()
            elif choice == "quad" and room >= 2:
                b = rng.randint(-4, 4)
                c = rng.randint(b * b // 4 + 1, b * b // 4 + 6)
                poly = polymul(poly, [c, b, 1])
                has_quad = True
        if max(abs(x) for x in poly) < 2**62:
            return poly, roots, has_quad


def count_in(roots: Roots, a: Fraction, b: Fraction) -> int:
    """Count the distinct roots in (a, b]."""
    return sum(1 for key in roots if root_le(key, b) and not root_le(key, a))


def main() -> None:
    """Write the fixture file."""
    rng = Rng(20261225)
    rows = []
    for i in range(100):
        poly, roots, has_quad = make(rng)
        ordered = sorted(roots.items(), key=operator.itemgetter(1))
        ivs = []
        for _ in range(3):
            a = Fraction(rng.randint(-40, 39), rng.randint(1, 4))
            b = a + Fraction(rng.randint(1, 60), rng.randint(1, 4))
            n = count_in(roots, a, b)
            ivs.append(
                f"{a.numerator}/{a.denominator},{b.numerator}/{b.denominator}:{n}"
            )
        vals = [v for _, v in ordered]
        gaps_ok = all(y - x >= 1 for x, y in itertools.pairwise(vals))
        well = "1" if (gaps_ok and not has_quad) else "0"
        fields = [
            f"sturm-{i:03d}",
            str(len(poly) - 1),
            ",".join(map(str, poly)),
            str(len(roots)),
            ";".join(f"{v:.30f}" for v in vals),
            ";".join(ivs),
            well,
        ]
        rows.append("\t".join(fields))
    root = Path(__file__).resolve().parents[2]
    out = root / "tests" / "fixtures_sturm"
    out.mkdir(exist_ok=True)
    src = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    text = f"# generator: tools/oracle/gen_sturm.py 1.0; seed 20261225; generator sha256 {src}\n"
    text += "id\tdegree\tcoefficients\tdistinct_real_roots\treal_roots\tintervals"
    text += "\twell_separated\n" + "\n".join(rows) + "\n"
    (out / "sturm.tsv").write_text(text)


if __name__ == "__main__":
    main()
