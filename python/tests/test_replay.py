#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay core catalog records through native and Python callbacks with equal bits."""

import ctypes as ct
import math
import os
import struct
import sys
from pathlib import Path
from typing import Any

import pyrmathroots as r
import pytest
from pyrmathroots import _native as native
from pyrmathroots._solvers import RootsError as SolverRootsError
from pyrmathroots._solvers import _run_native
from test_bisect import _check


def _divide(numerator: float, denominator: float) -> float:
    # Rust division returns signed infinity at poles; Python raises instead.
    if denominator == 0.0:
        return math.copysign(math.inf, numerator) * math.copysign(1.0, denominator)
    return numerator / denominator


# These families use only arithmetic and comparisons, with powers written as products.
ARITHMETIC = {
    "f1": lambda x, _n: x * (x - 1.0),
    "f2": lambda x, _n: x * x - 1.0,
    "f3": lambda x, _n: x * (x - 1.0) * (x - 2.0) * (x - 3.0),
    "f4": lambda x, _n: 1.0 + 0.1 * x if x > 1.0 else -1.0 + 0.1 * x if x < 1.0 else 0.0,
    "f5": lambda x, _n: 1.0 / (1.0 - x) if x != 1.0 else 0.0,
    "aps07": lambda x, n: (1.0 + (1.0 - n) * (1.0 - n)) * x - (1.0 - n * x) * (1.0 - n * x),
    "aps11": lambda x, n: _divide(n * x - 1.0, (n - 1.0) * x),
    "fun1": lambda x, _n: x * x * x - 2.0 * x - 5.0,
    "fun2": lambda x, _n: 1.0 - _divide(1.0, x * x),
    "fun3": lambda x, _n: (x - 3.0) * (x - 3.0) * (x - 3.0),
}
D1 = {
    "f1": lambda x, _n: 2.0 * x - 1.0,
    "f2": lambda x, _n: 2.0 * x,
    "f3": lambda x, _n: ((4.0 * x - 18.0) * x + 22.0) * x - 6.0,
    "aps07": lambda x, n: (1.0 + (1.0 - n) * (1.0 - n)) + 2.0 * n * (1.0 - n * x),
    "aps11": lambda x, n: _divide(1.0, (n - 1.0) * x * x),
}
D2 = {
    "f1": lambda _x, _n: 2.0,
    "f2": lambda _x, _n: 2.0,
    "f3": lambda x, _n: (12.0 * x - 36.0) * x + 22.0,
    "aps07": lambda _x, n: -2.0 * n * n,
    "aps11": lambda x, n: _divide(-2.0, (n - 1.0) * x * x * x),
}
PROBLEM_COUNT, P_FIELDS, END_FIELDS, LIMIT_STATUS = 204, 8, 2, 4
METHODS = {"bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"}


def _number(bits: str, precision: str = "f64") -> float:
    return struct.unpack(">d" if precision == "f64" else ">f", bytes.fromhex(bits))[0]


def _bits(value: float, precision: str) -> str:
    return struct.pack(">d" if precision == "f64" else ">f", value).hex()


def _catalog() -> tuple[dict, list]:
    path = os.environ.get("RICEMATH_ROOTS_CATALOG")
    if not path:
        pytest.fail("RICEMATH_ROOTS_CATALOG must name catalog_results.tsv")
    problems, records, end = {}, [], None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        fields = line.split("\t")
        if fields[0] == "P":
            _check(condition=end is None and len(fields) == P_FIELDS and fields[1] not in problems)
            problems[fields[1]] = fields[2:]
        elif fields[0] == "END":
            _check(condition=end is None and len(fields) == END_FIELDS)
            end = int(fields[1])
        else:
            _check(condition=end is None and fields[0] in {"R", "E"})
            _check(condition=fields[1] in {"f64", "f32"} and fields[2] in problems)
            _check(condition=len(fields) == (12 if fields[0] == "R" else 11))
            _check(condition=fields[0] == "E" or fields[3] in METHODS)
            records.append(fields)
    _check(condition=len(problems) == PROBLEM_COUNT and end == len(records) and bool(records))
    return problems, records


def _python_callback(problem: list, method: str) -> object:
    family = problem[1]
    n = 0.0 if problem[5] == "-" else _number(problem[5].split(",")[0])

    def callback(x: float) -> float | tuple:
        value = ARITHMETIC[family](x, n)
        if method == "newton":
            return value, D1[family](x, n)
        if method == "halley":
            return value, D1[family](x, n), D2[family](x, n)
        return value

    return callback


def _compare(fields: list, problem: list, *, python: bool) -> list[str]:
    tag, precision, index = fields[:3]
    expansion = tag == "E"
    method = "expand_bracket" if expansion else fields[3]
    suffix = "_f32" if precision == "f32" else ""
    ends = (
        tuple(_number(x, precision) for x in fields[3:5])
        if expansion
        else tuple(_number(x) for x in problem[2:4])
    )
    args = (2.0, 60) if expansion else (None,)
    if method in {"newton", "halley"}:
        args += (_number(problem[4]),)
    status, expected = int(fields[5 if expansion else 4]), fields[6 if expansion else 5 :]
    # Root results and bracket results have different attributes; the request picks the branch.
    result: Any
    try:
        if python:
            callback = _python_callback(problem, method)
            public_args = args if expansion else (*args[1:], args[0])
            result = getattr(r, method + suffix)(callback, *ends, *public_args)
        else:
            abi = native.ABI[suffix]
            cb_type = abi[5] if method == "newton" else abi[6] if method == "halley" else abi[3]
            symbol = {"newton": "fd1", "halley": "fd2"}.get(method, "f")
            callback = cb_type(("rm_roots_catalog_" + symbol + suffix, native.LIB))
            ctx = ct.c_uint32(int(index))
            result = _run_native(method, suffix, (callback, ct.byref(ctx)), ends, args)
        actual = ["0"]
        keys = ("lo", "hi", "f_lo", "f_hi") if expansion else ("root", "value", "lo", "hi")
        actual += [_bits(getattr(result, key), precision) for key in keys]
        actual += (
            # Branch on the request, not isinstance: the compiled module has its own Bracket class.
            [str(result.evaluations)]
            if expansion
            else [
                str(result.iterations),
                str(result.evaluations),
                str(int(result.stop)),
            ]
        )
    # An installed wheel has two RootsError class trees: the compiled module's, and the one of
    # _solvers, which _run_native raises. Both must be caught; no other class is caught here.
    except (r.RootsError, SolverRootsError) as error:
        actual = [str(error.status)]
        if error.status == LIMIT_STATUS and not expansion:
            detail = vars(error)
            actual += [
                _bits(detail["best"], precision),
                "nan",
                _bits(detail["lo"], precision),
                _bits(detail["hi"], precision),
                str(detail["iterations"]),
                str(detail["evaluations"]),
                "0",
            ]
        else:
            actual += ["-"] * len(expected)
    wanted = [str(status), *expected]
    return [] if actual == wanted else [f"{problem[0]} {method} {precision}: {actual} != {wanted}"]


def _replay(*, python: bool) -> None:
    problems, records = _catalog()
    differences, calls, families = [], set(), set()
    count = 0
    for fields in records:
        problem = problems[fields[2]]
        if python and problem[1] not in ARITHMETIC:
            continue
        differences.extend(_compare(fields, problem, python=python))
        calls.add((fields[1], "expand_bracket" if fields[0] == "E" else fields[3]))
        families.add(problem[1])
        count += 1
    _check(
        condition=calls == {(p, m) for p in ("f64", "f32") for m in METHODS | {"expand_bracket"}},
    )
    _check(condition=not python or families == ARITHMETIC.keys())
    if differences:
        pytest.fail("\n".join(differences[:10]))
    sys.stdout.write(
        f"{count} {'Python' if python else 'native'} catalog lines replayed with equal bits\n",
    )


def test_catalog_native_callbacks() -> None:
    """Given core records, when native callbacks run, then every result has equal bits."""
    length = ct.CFUNCTYPE(ct.c_uint32)(("rm_roots_catalog_len", native.LIB))
    _check(condition=length() == PROBLEM_COUNT)
    _replay(python=False)


def test_catalog_python_callbacks() -> None:
    """Given arithmetic families, when public solvers run, then match every core record."""
    _replay(python=True)


def test_catalog_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no catalog path, when replay loads records, then fail naming the variable."""
    monkeypatch.delenv("RICEMATH_ROOTS_CATALOG", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_ROOTS_CATALOG"):
        _catalog()


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_catalog_invalid_context(suffix: str) -> None:
    """Given null or invalid indices, when callbacks run, then all outputs are NaN."""
    scalar = ct.c_float if suffix else ct.c_double
    abi = native.ABI[suffix]
    bad_index = ct.c_uint32(2**32 - 1)
    past_end = ct.c_uint32(PROBLEM_COUNT)
    for ctx in (None, ct.byref(bad_index), ct.byref(past_end)):
        value = abi[3](("rm_roots_catalog_f" + suffix, native.LIB))(0.0, ctx)
        _check(condition=math.isnan(value))
        for symbol, cb_type, count in (("fd1", abi[5], 2), ("fd2", abi[6], 3)):
            outputs = [scalar() for _ in range(count)]
            cb_type(("rm_roots_catalog_" + symbol + suffix, native.LIB))(
                0.0,
                ctx,
                *(ct.byref(out) for out in outputs),
            )
            _check(condition=all(math.isnan(out.value) for out in outputs))
