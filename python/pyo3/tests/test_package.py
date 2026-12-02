#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the installed wheel, verify signatures and package metadata."""

import ast
import inspect
import tomllib
from pathlib import Path

import pytest
from ricemath_roots_pyo3 import ricemath_roots_pyo3 as native

PACKAGE = Path(__file__).resolve().parents[1]


def _check(*, condition: bool) -> None:
    if not condition:
        pytest.fail("Package contract mismatch")


def test_package() -> None:
    """When inspecting public names, then the stub covers them and parameters agree."""
    tree = ast.parse((PACKAGE / "ricemath_roots_pyo3.pyi").read_text(encoding="utf-8"))
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in dir(native):
        if name.startswith("_"):
            continue
        _check(condition=name in declarations)
        node = declarations[name]
        if isinstance(node, ast.ClassDef) and name in {"Options", "Root"}:
            node = next(item for item in node.body if isinstance(item, ast.FunctionDef))
        if isinstance(node, ast.FunctionDef):
            parameters = [arg.arg for arg in node.args.args if arg.arg != "self"]
            _check(
                condition=parameters == list(inspect.signature(getattr(native, name)).parameters),
            )
    cargo = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    _check(condition=native.__version__ == cargo["package"]["version"])
