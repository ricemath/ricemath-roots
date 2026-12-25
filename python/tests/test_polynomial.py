# Copyright (c) 2026 Kevin J. Rice
"""Given the polynomial fixture, replay it through the ctypes binding with the Rust tolerance."""

import math
import sys
from operator import itemgetter
from pathlib import Path

import pytest

from pyrmathroots import polynomial as p

FIXTURE = (
    Path(__file__).resolve().parents[2]
    / "tests/fixtures_polynomial/polynomial_roots.tsv"
)
EPS = sys.float_info.epsilon


def _rows() -> list[dict]:
    lines = [x for x in FIXTURE.read_text().splitlines() if not x.startswith("#")]
    rows = []
    for line in lines[1:]:
        f = line.split("\t")
        roots = [complex(*map(float, s.split(":"))) for s in f[4].split(";")]
        rows.append(
            {
                "id": f[0],
                "c": [float(x) for x in f[3].split(",")],
                "roots": roots,
                "kappa": [float(x) for x in f[5].split(";")],
                "mult": [int(x) for x in f[6].split(";")],
            }
        )
    return rows


def _tolerance(row: dict, k: int) -> float:
    n = len(row["c"]) - 1
    size = abs(row["roots"][k])
    return (
        16.0 * (4.0 * n * EPS * row["kappa"][k]) ** (1.0 / row["mult"][k])
        + 4.0 * EPS * size
    )


def _match(row: dict, got: list[complex]) -> None:
    used: set[int] = set()
    for k, want in enumerate(row["roots"]):
        j, d = min(
            ((j, abs(z - want)) for j, z in enumerate(got) if j not in used),
            key=itemgetter(1),
        )
        used.add(j)
        assert d <= _tolerance(row, k), (row["id"], k, d)


@pytest.mark.parametrize("row", _rows(), ids=itemgetter("id"))
def test_fixture_rows(row: dict) -> None:
    """Given a fixture row, when the roots are computed, then each is within the tolerance."""
    c = row["c"]
    got = p.polynomial_roots(c)
    _match(row, got)
    bounds = p.polynomial_root_errors(c, got)
    assert len(bounds) == len(c) - 1
    assert all(math.isfinite(b) and b >= 0 for b in bounds)
    if len(c) == 3:
        _match(row, p.quadratic_roots(c[2], c[1], c[0]))
    if len(c) == 4:
        _match(row, p.cubic_roots(c[3], c[2], c[1], c[0]))


def test_invalid_input() -> None:
    """Given invalid input, when called, then InvalidInputError carries a reason."""
    with pytest.raises(p.InvalidInputError) as error:
        p.quadratic_roots(0.0, 1.0, 1.0)
    assert error.value.args[1]["reason"]
    with pytest.raises(p.InvalidInputError):
        p.polynomial_roots([1.0, math.nan, 1.0])
    with pytest.raises(p.InvalidInputError):
        p.polynomial_roots([1.0, 1.0], max_iter=0)
    with pytest.raises(p.InvalidInputError):
        p.polynomial_root_errors([1.0, 2.0, 1.0], [1j])


def test_f32_and_work_len() -> None:
    """Given x^2 - 3x + 2, when solved in f32, then the roots are 1 and 2."""
    assert p.polynomial_roots_work_len(4) == 15
    got = sorted(z.real for z in p.polynomial_roots_f32([2.0, -3.0, 1.0]))
    assert got == pytest.approx([1.0, 2.0], rel=1e-5)
    assert sorted(
        z.real for z in p.quadratic_roots_f32(1.0, -3.0, 2.0)
    ) == pytest.approx([1.0, 2.0])
    assert len(p.cubic_roots_f32(1.0, 0.0, 0.0, -1.0)) == 3
    assert (
        len(p.polynomial_root_errors_f32([2.0, -3.0, 1.0], [1.0 + 0j, 2.0 + 0j])) == 2
    )
