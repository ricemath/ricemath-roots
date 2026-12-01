#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a package import, verify stubs, version and missing-library diagnostics."""

import ast
import importlib
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_roots as roots
from ricemath_roots import _native


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""
    with pytest.raises(roots.NoSignChangeError) as sign:
        roots.bisect(lambda x: x * x + 1, 2, 3)
    with pytest.raises(roots.IterationLimitError) as limit:
        roots.bisect(lambda x: x * x * x - 2 * x - 5, 2, 3, roots.Options(0, 0, 1))
    checks = [
        (
            (roots.Stop.NONE, roots.Stop.EXACT_ZERO, roots.Stop.TOLERANCE, roots.Stop.NO_PROGRESS),
            (0, 1, 2, 3),
        ),
        ((sign.value.f_lo, sign.value.f_hi), (5, 10)),
        (limit.value.best, 2),
    ]
    for suffix in _native.ABI:
        defaults = getattr(_native.LIB, f"rm_roots_options_default{suffix}")
        checks.extend([(len(defaults.argtypes), 1), (defaults.restype, _native.ct.c_int32)])
    if any(actual != expected for actual, expected in checks):
        pytest.fail("Public fields or native defaults differ")
    stub = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    signatures = {}
    for node in stub.body:
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = [arg.arg for arg in node.args.args]
        elif isinstance(node, ast.ImportFrom) and node.level:
            module = importlib.import_module(f"ricemath_roots.{node.module}")
            signatures.update(
                {
                    alias.asname: list(
                        inspect.signature(getattr(module, alias.name).__init__).parameters
                    )
                    for alias in node.names
                },
            )
    if any(
        list(inspect.signature(value.__init__ if inspect.isclass(value) else value).parameters)
        != signatures[name]
        for name in roots.__all__
        for value in (getattr(roots, name),)
    ):
        pytest.fail("Stub signature mismatch")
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
