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


def parameters(value: object) -> list[str]:
    """Read callable parameters, including constructors inherited from builtins."""
    return list(inspect.signature(value.__init__ if inspect.isclass(value) else value).parameters)


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""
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
    version = next(
        line for line in manifest.read_text().splitlines() if line.startswith("version =")
    )
    if roots.__version__ != ast.literal_eval(version.split("=", 1)[1].strip()):
        pytest.fail("Core and Python versions differ")
    missing = str(manifest.parent / "absent-library.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_roots"],
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
        env=dict(os.environ, RICEMATH_ROOTS_LIB=missing),
    )
    if not result.returncode or not all(
        text in result.stderr for text in ("LibraryNotFoundError", missing, "target/release")
    ):
        pytest.fail(result.stderr)
