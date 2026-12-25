# Copyright (c) 2026 Kevin J. Rice
"""Given the shared reference file, verify the system solvers (also runs as a plain script)."""

from pathlib import Path

import pyrmathroots as r

DATA = Path(__file__).resolve().parents[2] / "tests" / "systems_data" / "systems.tsv"


def _case(name: str) -> tuple[list[float], list[float], list[float]]:
    for line in DATA.read_text().splitlines():
        cols = line.split("\t")
        if cols[0] == name:
            parts = [[float(t) for t in c.split(";") if t] for c in cols[2:5]]
            return parts[0], parts[1], parts[2]
    raise AssertionError(name)


def _rosenbrock(x: tuple[float, ...]) -> list[float]:
    return [10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]]


def _rosenbrock_jac(x: tuple[float, ...]) -> list[list[float]]:
    return [[-20.0 * x[0], 10.0], [-1.0, 0.0]]


def _close(a: tuple[float, ...], b: list[float], tol: float) -> bool:
    return all(abs(p - q) < tol for p, q in zip(a, b, strict=True))


def test_rosenbrock_matches_reference() -> None:
    """Given the Rosenbrock case, when solved both ways, then the root is within 1e-9."""
    x0, _, root = _case("rosenbrock")
    plain = r.solve_system(_rosenbrock, x0)
    with_jac = r.solve_system_with_jacobian(_rosenbrock, _rosenbrock_jac, x0)
    assert _close(plain.x, root, 1e-9)
    assert _close(with_jac.x, root, 1e-9)
    assert with_jac.jacobian_evaluations > 0
    assert plain.stop in (r.SystemStop.RESIDUAL, r.SystemStop.STEP)


def test_f32_circle_hyperbola() -> None:
    """Given the f32 variant, when solved, then the root is within 1e-3."""
    x0, _, root = _case("circle_hyperbola")

    def circle(x: tuple[float, ...]) -> list[float]:
        return [x[0] * x[0] + x[1] * x[1] - 4.0, x[0] * x[1] - 1.0]

    assert _close(r.solve_system_f32(circle, x0).x, root, 1e-3)


MSG_NONE = "no error"
MSG_REFUSAL = "refusal not reported"
MSG_LOST = "exception lost"


def test_invalid_input_and_callback_errors() -> None:
    """Given a refused point, a bad n or a raising callback, then the error is raised."""
    for bad in ([], [0.0] * 51):
        try:
            r.solve_system(_rosenbrock, bad)
        except r.InvalidInputError:
            continue
        raise AssertionError(MSG_NONE)
    try:
        r.solve_system(lambda _x: None, [1.0, 1.0])
    except r.InvalidInputError:
        pass
    else:
        raise AssertionError(MSG_REFUSAL)

    def boom(_x: tuple[float, ...]) -> list[float]:
        raise ZeroDivisionError

    try:
        r.solve_system(boom, [1.0, 1.0])
    except ZeroDivisionError:
        pass
    else:
        raise AssertionError(MSG_LOST)


if __name__ == "__main__":
    test_rosenbrock_matches_reference()
    test_f32_circle_hyperbola()
    test_invalid_input_and_callback_errors()
    print("ok")
