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


def _check(*, condition: bool) -> None:
    if not condition:
        pytest.fail("Package contract mismatch")


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""
    stub = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    signatures = {
        name: list(ins.signature(kind.__init__).parameters)
        for name, kind in (("OSError", OSError), ("Exception", Exception), ("IntEnum", IntEnum))
    }
    for node in stub.body:
        _check(condition=not (isinstance(node, ast.ImportFrom) and node.level))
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
    for name in roots.__all__:
        value = getattr(roots, name)
        function = value.__init__ if ins.isclass(value) else value
        _check(condition=list(ins.signature(function).parameters) == signatures[name])


def test_version_and_loader() -> None:
    """Given package metadata, when importing, then match the core and report missing libraries."""
    manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
    version = manifest.read_text().split('version = "', 1)[1].split('"', 1)[0]
    _check(condition=roots.__version__ == version)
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
    _check(condition=result.returncode != 0)
    for text in expected:
        _check(condition=text in result.stderr)
