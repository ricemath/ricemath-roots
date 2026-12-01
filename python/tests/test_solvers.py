#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the remaining C solvers, verify results and callback error handling."""

import math
import struct
from dataclasses import FrozenInstanceError
from unittest.mock import Mock

import pytest
import ricemath_roots as r
from ricemath_roots import _native as native
from test_bisect import _check

# Captured from one Rust core run; f32 callbacks use f64 arithmetic then round (R9).
EXPECTED = (
    "brent 4000c1a435081d9e 3d94d20000000000 4000c1a4350814d0 4000c1a435081d9e 17 19 2",
    "toms748 4000c1a4350819e4 3cf0000000000000 4000c1a435081116 4000c1a4350819e4 4 10 2",
    "chandrupatla 4000c1a435081c90 3d8ddc0000000000 4000c1a4350813c2 4000c1a435081c90 6 8 2",
    "itp 4000c1a4350819e3 bcd0000000000000 4000c1a4350819e3 4000c1a4350819e4 9 11 2",
    "ridders 4000c1a4350819e3 bcd0000000000000 4000c1a4350819e3 4000c1a4350826cc 39 47 2",
    "newton 4000c1a4350819e3 bcd0000000000000 4000c1a4350819e3 4000c1a435081c74 25 27 2",
    "halley 4000c1a4350819e3 bcd0000000000000 4000c1a4350819e3 4000c1a4350819e4 13 15 2",
    "expand_bracket 4000000000000000 4008000000000000 bff0000000000000 4030000000000000 2",
    "brent_f32 40060d22 3574d861 40060d20 40060d22 12 14 2",
    "toms748_f32 40060d21 b5eabe4e 40060d21 40060d23 3 8 2",
    "chandrupatla_f32 40060d22 3574d861 40060d20 40060d22 5 7 2",
    "itp_f32 40060d22 3574d861 40060d1e 40060d22 6 8 2",
    "ridders_f32 40060d22 3574d861 40060d21 40060d22 6 12 2",
    "newton_f32 40060d22 3574d861 40060d1f 40060d22 23 25 2",
    "halley_f32 40060d22 3574d861 40060d1f 40060d22 11 13 2",
    "expand_bracket_f32 40000000 40400000 bf800000 41800000 2",
)


def _cubic(x: float) -> float:
    return x * x * x - 2 * x - 5


def _function(name: str, f: object = _cubic) -> object:
    if name.startswith("newton"):
        return lambda x: (f(x), 3 * x * x - 2)
    if name.startswith("halley"):
        return lambda x: (f(x), 3 * x * x - 2, 6 * x)
    return f


def _args(name: str) -> tuple:
    return (2.5,) if name.startswith(("newton", "halley")) else ()


@pytest.mark.parametrize("row", EXPECTED)
def test_core_bits(row: str) -> None:
    """Given the cubic, when each solver runs, then match Rust bits, counts and stop."""
    name, *expected = row.split()
    suffix = "_f32" if name.endswith("_f32") else ""
    solve = getattr(r, name)
    result = solve(_function(name), 2, 3, *_args(name))
    fields = (
        ("lo", "hi", "f_lo", "f_hi")
        if name.startswith("expand")
        else (
            "root",
            "value",
            "lo",
            "hi",
        )
    )
    fmt = "f" if suffix else "d"
    bits = [struct.pack("<" + fmt, getattr(result, key)).hex() for key in fields]
    wanted = [int(text, 16).to_bytes(4 if suffix else 8, "little").hex() for text in expected[:4]]
    _check(condition=bits == wanted)
    counts = (
        [result.evaluations]
        if name.startswith("expand")
        else [
            result.iterations,
            result.evaluations,
            result.stop,
        ]
    )
    _check(condition=counts == [int(text) for text in expected[4:]])
    with pytest.raises(FrozenInstanceError):
        result.lo = 0
    if not name.startswith("expand"):
        options = r.default_options_f32() if suffix else r.default_options()
        _check(condition=solve(_function(name), 2, 3, *_args(name), options) == result)


@pytest.mark.parametrize(
    "name",
    [row.split()[0] for row in EXPECTED if not row.startswith("expand")],
)
@pytest.mark.parametrize("case", ["sign", "invalid", "nan", "limit"])
def test_errors(name: str, case: str) -> None:
    """Given each solver family, when inputs fail, then expose the C detail fields."""
    suffix = "_f32" if name.endswith("_f32") else ""
    opts, out, err, cb, _bracket, d1, d2 = native.ABI[suffix]
    options = r.default_options_f32() if suffix else r.default_options()
    budget = {"invalid": 0, "limit": 1}.get(case, options.max_iter)
    f = _function(name, {"sign": lambda x: x * x + 1, "nan": lambda _x: math.nan}.get(case, _cubic))
    kind = {
        "sign": r.NoSignChangeError,
        "invalid": r.InvalidInputError,
        "nan": r.NonFiniteValueError,
        "limit": r.IterationLimitError,
    }[case]
    with pytest.raises(kind) as caught:
        getattr(r, name)(f, 2, 3, *_args(name), r.Options(options.xtol, options.rtol, budget))

    def callback(x: float, _ctx: object, *outputs: object) -> float | None:
        values = f(x)
        if not outputs:
            return values
        for pointer, value in zip(outputs, values, strict=True):
            pointer[0] = value
        return None

    cb = d1 if name.startswith("newton") else d2 if name.startswith("halley") else cb
    native_options, detail, result = opts(options.xtol, options.rtol, budget), err(), out()
    method = name.removesuffix("_f32")
    status = getattr(native.LIB, f"rm_roots_{method}_detail{suffix}")(
        cb(callback),
        None,
        2,
        3,
        *_args(name),
        native.ct.byref(native_options),
        native.ct.byref(result),
        native.ct.byref(detail),
    )
    _check(condition=caught.value.status == status == detail.status)
    keys = {1: ("lo", "hi", "f_lo", "f_hi"), 2: ("x", "value"), 4: ("lo", "hi")}
    for key in keys.get(status, ()):
        actual, expected = getattr(caught.value, key), getattr(detail, key)
        _check(condition=actual == expected or (math.isnan(actual) and math.isnan(expected)))
    if caught.value.status_name == "invalid_input":
        _check(condition=caught.value.reason == detail.reason.decode())
    if caught.value.status_name == "iteration_limit":
        _check(
            condition=(caught.value.best, caught.value.iterations, caught.value.evaluations)
            == (detail.x, result.iterations, result.evaluations),
        )


@pytest.mark.parametrize("name", ["newton", "newton_f32", "halley", "halley_f32"])
def test_derivative_failures(name: str) -> None:
    """Given failed or malformed derivative callbacks, when called, then raise safely."""
    error = ValueError("derivative failed")
    solve = getattr(r, name)
    with pytest.raises(ValueError, match="derivative failed") as caught:
        solve(Mock(side_effect=error), 2, 3, 2.5)
    _check(condition=caught.value is error)
    for value in (None, (), (1,), (1, 2, 3, 4), (1, object()), [1, 2]):
        with pytest.raises(TypeError):
            solve(Mock(return_value=value), 2, 3, 2.5)


def test_c_example() -> None:
    """Given C example arithmetic, when solving, then reproduce its documented text."""
    result = r.brent(_cubic, 2, 3)
    _check(
        condition=f"{result.root:.15g} {result.evaluations} {result.stop.value}"
        == "2.09455148154275 19 2",
    )

    def f32(x: float) -> float:
        return native.ct.c_float(x).value

    result = r.itp_f32(lambda x: f32(f32(f32(x * x) * x) - f32(2 * x)) - 5, 2, 3)
    _check(condition=f"{result.root:g} {result.evaluations} {result.stop.value}" == "2.09455 9 2")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_expansion(suffix: str) -> None:
    """Given a narrow interval, when expanding, then return a bracket or detailed error."""
    solve = getattr(r, "expand_bracket" + suffix)
    result = solve(lambda x: x - 3, -0.1, 0.1)
    scale = native.ct.c_float(0.1).value if suffix else 0.1
    _check(
        condition=result
        == r.Bracket(
            -32 * scale,
            32 * scale,
            native.ct.c_float(-32 * scale - 3).value if suffix else -32 * scale - 3,
            native.ct.c_float(32 * scale - 3).value if suffix else 32 * scale - 3,
            12,
        ),
    )
    with pytest.raises(r.NoSignChangeError) as caught:
        solve(lambda x: x - 3, -0.1, 0.1, max_steps=0)
    _check(condition=(caught.value.lo, caught.value.hi) == (-scale, scale))
    for steps in (-1, 2**32):
        with pytest.raises(r.InvalidInputError, match="max_steps"):
            solve(_cubic, 2, 3, max_steps=steps)
    with pytest.raises(r.InvalidInputError):
        solve(_cubic, 2, 3, factor=1)
    with pytest.raises(r.NonFiniteValueError):
        solve(lambda _x: math.nan, 2, 3)
