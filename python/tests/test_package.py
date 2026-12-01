#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a package import, verify stubs, version and missing-library diagnostics."""

import ast
import inspect as ins
import os
import subprocess
import sys
from enum import IntEnum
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
    signatures = {
        name: list(ins.signature(kind.__init__).parameters)
        for name, kind in (("OSError", OSError), ("Exception", Exception), ("IntEnum", IntEnum))
    }
    for node in stub.body:
        if isinstance(node, ast.ImportFrom) and node.level:
            pytest.fail("The stub must declare its API without implementation imports")
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = [arg.arg for arg in node.args.args]
        elif isinstance(node, ast.ClassDef):
            constructor = next(
                (item for item in node.body if isinstance(item, ast.FunctionDef)),
                None,
            )
            fields = [item.target.id for item in node.body if isinstance(item, ast.AnnAssign)]
            if node.decorator_list:
                signatures[node.name] = ["self", *fields]
            elif constructor is not None:
                signatures[node.name] = [arg.arg for arg in constructor.args.args] + [
                    constructor.args.kwarg.arg,
                ]
            else:
                signatures[node.name] = signatures[node.bases[0].id]
    if any(
        list(ins.signature(value.__init__ if ins.isclass(value) else value).parameters)
        != signatures[name]
        for name in roots.__all__
        for value in (getattr(roots, name),)
    ):
        pytest.fail("Stub signature mismatch")


def test_version_and_loader() -> None:
    """Given package metadata, when importing, then match the core and report missing libraries."""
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
