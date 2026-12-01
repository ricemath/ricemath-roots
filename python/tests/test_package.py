#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the package, verify public typing, version and missing-library diagnostics."""

import ast
import importlib
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_roots as roots


def test_stub() -> None:
    """Given public exports, when parsing the stub, then resolve matching parameter names."""
    tree = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    signatures = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = [arg.arg for arg in node.args.args]
        elif isinstance(node, ast.ImportFrom) and node.level:
            module = importlib.import_module(f"ricemath_roots.{node.module}")
            for alias in node.names:
                signatures[alias.asname or alias.name] = list(
                    inspect.signature(
                        getattr(module, alias.name).__init__
                        if inspect.isclass(getattr(module, alias.name))
                        else getattr(module, alias.name),
                    ).parameters,
                )
    for name in roots.__all__:
        if (
            list(
                inspect.signature(
                    getattr(roots, name).__init__
                    if inspect.isclass(getattr(roots, name))
                    else getattr(roots, name),
                ).parameters,
            )
            != signatures[name]
        ):
            pytest.fail(f"Stub signature mismatch: {name}")


def test_version() -> None:
    """Given Cargo.toml, when importing, then expose the same version."""
    manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
    versions = [line for line in manifest.read_text().splitlines() if line.startswith("version = ")]
    if roots.__version__ != ast.literal_eval(versions[0].split("=", 1)[1].strip()):
        pytest.fail("Core and Python versions differ")


def test_missing_library() -> None:
    """Given an absent explicit library, when importing, then fail with both lookup locations."""
    missing = Path(__file__).resolve().parent / "absent-library.so"
    environment = dict(os.environ, RICEMATH_ROOTS_LIB=str(missing))
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_roots"],
        env=environment,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    if not result.returncode or not all(
        text in result.stderr for text in ("LibraryNotFoundError", str(missing), "target/release")
    ):
        pytest.fail(result.stderr)
