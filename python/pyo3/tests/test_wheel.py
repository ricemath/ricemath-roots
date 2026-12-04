#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the wheel built by the gate, verify its tag, files and version."""

import re
import zipfile
from pathlib import Path

import pytest
from test_bisect import check

ROOT = Path(__file__).resolve().parents[3]
WHEELS = ROOT / "target" / "pyo3" / "wheels"


def test_wheel_content() -> None:
    """Given the built wheel, then it has the abi3 tag, module, stub, marker and version."""
    wheels = sorted(WHEELS.glob("*.whl"))
    if len(wheels) != 1:
        pytest.fail(f"expected one wheel in {WHEELS}, found {len(wheels)}")
    wheel = wheels[0]
    check(condition="-cp311-abi3-" in wheel.name)
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
    package = [n for n in names if n.startswith("ricemath_roots_pyo3/")]
    modules = [n for n in package if re.search(r"ricemath_roots_pyo3\.abi3\.(so|pyd)$", n)]
    check(condition=len(modules) == 1)
    check(condition="ricemath_roots_pyo3/py.typed" in package)
    stubs = {"ricemath_roots_pyo3/__init__.pyi", "ricemath_roots_pyo3/ricemath_roots_pyo3.pyi"}
    check(condition=bool(stubs & set(package)) or "ricemath_roots_pyo3.pyi" in names)
    manifest = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', manifest, re.MULTILINE)
    check(condition=match is not None and wheel.name.split("-")[1] == match.group(1))
