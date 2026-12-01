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


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""

    def parameters(v: object) -> list[str]:
        target = v.__init__ if inspect.isclass(v) else v
        if not callable(target):
            pytest.fail("Public export is not callable")
        return list(inspect.signature(target).parameters)

    stub = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    signatures = {}
    for node in stub.body:
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = [arg.arg for arg in node.args.args]
        elif isinstance(node, ast.ImportFrom) and node.level:
            module = importlib.import_module(f"ricemath_roots.{node.module}")
            signatures.update(
                {alias.asname: parameters(getattr(module, alias.name)) for alias in node.names},
            )
    if any(parameters(getattr(roots, name)) != signatures[name] for name in roots.__all__):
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
