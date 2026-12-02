#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the installed wheel, verify signatures and package metadata."""

import ast
import inspect
import tomllib
from pathlib import Path

import pytest
import ricemath_roots_pyo3 as native
from test_bisect import check

PACKAGE = Path(__file__).resolve().parents[1]


def test_package() -> None:
    """When inspecting public names, then the stub covers them and parameters agree."""
    tree = ast.parse((PACKAGE / "ricemath_roots_pyo3.pyi").read_text(encoding="utf-8"))
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in dir(native):
        if name.startswith("_"):
            continue
        check(condition=name in declarations)
        node = declarations[name]
        if isinstance(node, ast.ClassDef) and name in {"Options", "Root"}:
            node = next(item for item in node.body if isinstance(item, ast.FunctionDef))
        if isinstance(node, ast.FunctionDef):
            parameters = [arg.arg for arg in node.args.args if arg.arg != "self"]
            check(
                condition=parameters == list(inspect.signature(getattr(native, name)).parameters),
            )
    cargo = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    check(condition=native.__version__ == cargo["package"]["version"])


def test_records() -> None:
    """Given public records, when constructing copies, then fields and equality agree."""
    options = native.default_options()
    check(condition=options == native.Options(options.xtol, options.rtol, options.max_iter))
    check(condition=native.default_options_f32().rtol > options.rtol)
    root = native.bisect(f=lambda x: x - 1, a=0, b=2, options=options)
    check(
        condition=root
        == native.Root(
            root=root.root,
            value=root.value,
            lo=root.lo,
            hi=root.hi,
            iterations=root.iterations,
            evaluations=root.evaluations,
            stop=root.stop,
        )
    )
    check(condition=root.stop == native.Stop.EXACT_ZERO)
    check(condition=native.bisect_f32(lambda x: x - 1, 0, 2).root == root.root)
    check(
        condition=[
            int(stop)
            for stop in (
                native.Stop.NONE,
                native.Stop.EXACT_ZERO,
                native.Stop.TOLERANCE,
                native.Stop.NO_PROGRESS,
            )
        ]
        == [0, 1, 2, 3]
    )
    with pytest.raises(AttributeError):
        options.xtol = 0
    with pytest.raises(AttributeError):
        root.root = 0
