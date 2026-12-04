#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given core catalog records, replay them through the pyo3 package with equal bits."""

import array
import ctypes as ct
import os
import struct
import sys
from pathlib import Path

import pytest
import ricemath_roots_pyo3 as native
from test_bisect import check

PROBLEM_COUNT, P_FIELDS, END_FIELDS, LIMIT_STATUS = 204, 8, 2, 4
R_FIELDS, E_FIELDS, REPORT_LIMIT = 12, 11, 10
METHODS = {"bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"}


def number(bits: str, precision: str = "f64") -> float:
    """Decode a big-endian hexadecimal bit pattern."""
    return struct.unpack(">d" if precision == "f64" else ">f", bytes.fromhex(bits))[0]


def bits(value: float, precision: str) -> str:
    """Encode a float as a big-endian hexadecimal bit pattern."""
    return struct.pack(">d" if precision == "f64" else ">f", value).hex()


def catalog() -> tuple[dict, list]:
    """Parse the P, R and E lines of the catalog file named by the environment."""
    path = os.environ.get("RICEMATH_ROOTS_CATALOG")
    if not path:
        pytest.fail("RICEMATH_ROOTS_CATALOG must name catalog_results.tsv")
    problems, records, end = {}, [], None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        fields = line.split("\t")
        if fields[0] == "P":
            check(condition=end is None and len(fields) == P_FIELDS and fields[1] not in problems)
            problems[fields[1]] = fields[2:]
        elif fields[0] == "END":
            check(condition=end is None and len(fields) == END_FIELDS)
            end = int(fields[1])
        else:
            check(condition=end is None and fields[0] in {"R", "E"})
            check(condition=fields[1] in {"f64", "f32"} and fields[2] in problems)
            check(condition=len(fields) == (R_FIELDS if fields[0] == "R" else E_FIELDS))
            check(condition=fields[0] == "E" or fields[3] in METHODS)
            records.append(fields)
    check(condition=len(problems) == PROBLEM_COUNT and end == len(records) and bool(records))
    return problems, records


def library() -> ct.CDLL:
    """Load the C library with the catalog callbacks."""
    path = os.environ.get("RICEMATH_ROOTS_LIB")
    if not path:
        pytest.fail("RICEMATH_ROOTS_LIB must name the catalog C library")
    return ct.CDLL(path)


def callbacks(suffix: str) -> tuple:
    """Return the f, fd1 and fd2 catalog callbacks of one precision."""
    lib = library()
    scalar = ct.c_float if suffix else ct.c_double
    out = ct.POINTER(scalar)
    kinds = (
        ("f", ct.CFUNCTYPE(scalar, scalar, ct.c_void_p)),
        ("fd1", ct.CFUNCTYPE(None, scalar, ct.c_void_p, out, out)),
        ("fd2", ct.CFUNCTYPE(None, scalar, ct.c_void_p, out, out, out)),
    )
    return scalar, *(kind(("rm_roots_catalog_" + name + suffix, lib)) for name, kind in kinds)


def python_callable(suffix: str, index: int, method: str) -> object:
    """Build a Python callable that calls the catalog callback through ctypes."""
    scalar, f, fd1, fd2 = callbacks(suffix)
    ctx = ct.c_uint32(index)

    def derivative(x: float) -> tuple:
        outs = [scalar() for _ in range(2 if method == "newton" else 3)]
        (fd1 if method == "newton" else fd2)(x, ct.byref(ctx), *(ct.byref(o) for o in outs))
        return tuple(o.value for o in outs)

    def plain(x: float) -> float:
        return f(x, ct.byref(ctx))

    return derivative if method in {"newton", "halley"} else plain


def compare(fields: list, problem: list) -> list[str]:
    """Replay one record and list the differences from its recorded bits."""
    tag, precision, index = fields[:3]
    expansion = tag == "E"
    method = "expand_bracket" if expansion else fields[3]
    suffix = "_f32" if precision == "f32" else ""
    ends = (
        tuple(number(x, precision) for x in fields[3:5])
        if expansion
        else tuple(number(x) for x in problem[2:4])
    )
    extra = (number(problem[4]),) if method in {"newton", "halley"} else ()
    status, expected = int(fields[5 if expansion else 4]), fields[6 if expansion else 5 :]
    function = python_callable(suffix, int(index), method)
    try:
        result = getattr(native, method + suffix)(function, *ends, *extra)
        actual = ["0"]
        keys = ("lo", "hi", "f_lo", "f_hi") if expansion else ("root", "value", "lo", "hi")
        actual += [bits(getattr(result, key), precision) for key in keys]
        actual += (
            [str(result.evaluations)]
            if expansion
            else [str(result.iterations), str(result.evaluations), str(int(result.stop.value))]
        )
    except native.RootsError as error:
        actual = [str(error.status)]
        if error.status == LIMIT_STATUS and not expansion:
            actual += [
                bits(error.best, precision),
                "nan",
                bits(error.lo, precision),
                bits(error.hi, precision),
                str(error.iterations),
                str(error.evaluations),
                "0",
            ]
        else:
            actual += ["-"] * len(expected)
    wanted = [str(status), *expected]
    return [] if actual == wanted else [f"{problem[0]} {method} {precision}: {actual} != {wanted}"]


def test_catalog_lines_pyo3() -> None:
    """Given core records, when pyo3 solvers run, then every line has equal bits."""
    problems, records = catalog()
    differences, calls = [], set()
    for fields in records:
        differences.extend(compare(fields, problems[fields[2]]))
        calls.add((fields[1], "expand_bracket" if fields[0] == "E" else fields[3]))
    check(condition=calls == {(p, m) for p in ("f64", "f32") for m in METHODS | {"expand_bracket"}})
    if differences:
        pytest.fail("\n".join(differences[:REPORT_LIMIT]))
    sys.stdout.write(f"{len(records)} pyo3 catalog lines replayed with equal bits\n")


@pytest.mark.parametrize("method", ["bisect", "chandrupatla"])
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_catalog_batch(method: str, precision: str) -> None:
    """Given all problems as lanes, when batch solvers run, then roots and statuses match."""
    problems, records = catalog()
    suffix = "_f32" if precision == "f32" else ""
    code = "f" if suffix else "d"
    _scalar, f, _fd1, _fd2 = callbacks(suffix)
    lines = {int(r[2]): r for r in records if r[0] == "R" and r[1] == precision and r[3] == method}
    ids = sorted(int(key) for key in problems)
    check(condition=ids == list(range(PROBLEM_COUNT)) and len(lines) > 0)
    a = array.array(code, [number(problems[str(i)][2]) for i in ids])
    b = array.array(code, [number(problems[str(i)][3]) for i in ids])
    roots, statuses = array.array(code, [0] * len(ids)), array.array("i", [-1] * len(ids))

    def lanes(first: int, xs: list[float]) -> list[float]:
        return [f(x, ct.byref(ct.c_uint32(ids[first + j]))) for j, x in enumerate(xs)]

    getattr(native, method + "_batch" + suffix)(lanes, a, b, roots, statuses)
    differences = []
    for i, line in lines.items():
        wanted = int(line[4])
        if statuses[i] != wanted:
            differences.append(f"{problems[str(i)][0]} {method} {precision}: status")
        elif wanted == 0 and bits(roots[i], precision) != line[5]:
            differences.append(f"{problems[str(i)][0]} {method} {precision}: root")
    if differences:
        pytest.fail("\n".join(differences[:REPORT_LIMIT]))


def test_catalog_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no catalog path, when replay loads records, then fail naming the variable."""
    monkeypatch.delenv("RICEMATH_ROOTS_CATALOG", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_ROOTS_CATALOG"):
        catalog()
