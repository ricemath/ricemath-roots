#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a package import, verify stubs, version and missing-library diagnostics."""

import ast
import inspect as ins
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_roots as roots
from ricemath_roots import _native


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""
    stops = (roots.Stop.NONE, roots.Stop.EXACT_ZERO, roots.Stop.TOLERANCE, roots.Stop.NO_PROGRESS)
    checks: list[tuple[object, object]] = [(stops, (0, 1, 2, 3))]
    for suffix in _native.ABI:
        defaults = getattr(_native.LIB, f"rm_roots_options_default{suffix}")
        checks.extend([(len(defaults.argtypes), 1), (defaults.restype, _native.ct.c_int32)])
    if any(actual != expected for actual, expected in checks):
        pytest.fail("Public fields or native defaults differ")
    stub = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    assert not any(isinstance(node, ast.ImportFrom) and node.level for node in stub.body), (
        "The public stub must declare its API without importing implementation modules"
    )
    namespace: dict[str, object] = {}
    eval(compile(stub, "__init__.pyi", "exec"), namespace)
    assert all(
        list(ins.signature(value.__init__ if ins.isclass(value) else value).parameters)
        == list(ins.signature(other.__init__ if ins.isclass(other) else other).parameters)
        for name in roots.__all__
        for value, other in ((getattr(roots, name), namespace[name]),)
    )
    manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
    version = manifest.read_text().split('version = "', 1)[1].split('"', 1)[0]
    if roots.__version__ != version:
        pytest.fail("Core and Python versions differ")
    missing = str(manifest.parent / "absent-library.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_roots"],
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
        env=os.environ | {"RICEMATH_ROOTS_LIB": missing},
    )
    expected = ("LibraryNotFoundError", missing, "target/release")
    if not result.returncode or any(text not in result.stderr for text in expected):
        pytest.fail(result.stderr)
