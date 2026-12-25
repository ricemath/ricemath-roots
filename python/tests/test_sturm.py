# Copyright (c) 2026 Kevin J. Rice
"""Replay tests/fixtures_sturm/sturm.tsv (read in place) through the ctypes functions."""

from collections.abc import Iterator
from contextlib import suppress
from pathlib import Path

import pyrmathroots as r
import pytest

TSV = Path(__file__).resolve().parents[2] / "tests" / "fixtures_sturm" / "sturm.tsv"


def _rows() -> Iterator[tuple]:
    lines = [x for x in TSV.read_text().splitlines() if not x.startswith("#")][1:]
    for line in lines:
        f = line.split("\t")
        ivs = []
        for part in f[5].split(";"):
            ends, n = part.split(":")
            (an, ad), (bn, bd) = (e.split("/") for e in ends.split(","))
            ivs.append(((int(an), int(ad)), (int(bn), int(bd)), int(n)))
        roots = [float(x) for x in f[4].split(";") if x]
        yield f[0], [int(x) for x in f[2].split(",")], int(f[3]), roots, ivs


def test_replay_counts_and_roots() -> None:
    """Replay the reference rows: exact counts or Overflow, roots within tolerance."""
    exact = 0
    for name, c, count, roots, ivs in _rows():
        try:
            assert r.count_real_roots(c) == count, name
            exact += 1
        except OverflowError:
            pass
        for a, b, n in ivs:
            with suppress(OverflowError):
                assert r.count_real_roots_in(c, a, b) == n, name
        try:
            got = r.real_roots(c)
        except OverflowError:
            continue
        assert len(got) == len(roots), name
        for (x, _), want in zip(got, roots, strict=True):
            assert abs(x - want) <= 1e-6 * max(abs(want), 1.0), name
    assert exact >= 80


def test_hand_cases() -> None:
    """Check each function on small polynomials."""
    assert r.count_real_roots([1, -3, 0, 1]) == 3
    assert r.count_real_roots_in([-2, 0, 1], (0, 1), (2, 1)) == 1
    assert r.has_multiple_root([2, -3, 0, 1]) is True
    assert r.root_bound([1, -3, 0, 1]) == 4.0
    assert r.count_real_roots_rational([-1, 0, 1], [4, 1, 1]) == 2
    assert r.count_real_roots_in_rational([-1, 0, 1], [4, 1, 1], (0, 1), (1, 1)) == 1
    assert (r.count_positive_roots([1, -3, 0, 1]), r.count_negative_roots([1, -3, 0, 1])) == (2, 1)
    assert r.sign_changes([1, -3, 0, 1]) == 2
    ivs = r.isolate_real_roots([1, -3, 0, 1])
    assert len(ivs) == 3
    refined = r.refine_real_roots([1, -3, 0, 1], ivs, 1e-12)
    assert abs(refined[0][0] + 1.879385241571817) < 1e-9


def test_invalid_input() -> None:
    """Check the documented errors."""
    with pytest.raises(r.InvalidInputError):
        r.count_real_roots([1] * 33)
    with pytest.raises(OverflowError):
        r.count_real_roots([1 << 70, 1])
    with pytest.raises(r.InvalidInputError):
        r.isolate_real_roots([])
