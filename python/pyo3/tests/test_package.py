#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the installed wheel, verify signatures and package metadata."""

import ast
import inspect
import tomllib
from pathlib import Path

import pytest
from pyrmathroots import _native_pyo3 as native
from test_bisect import check

PACKAGE = Path(__file__).resolve().parents[1]


def test_package() -> None:
    """When inspecting the package, then signatures, metadata and frozen records agree."""
    tree = ast.parse(
        (PACKAGE.parent / "pyrmathroots" / "_native_pyo3.pyi").read_text(encoding="utf-8")
    )
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    # `Stop` is the Python enum of the package, re-exported by the stub.
    declarations |= {
        alias.asname: node
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
        if alias.asname
    }
    for name in dir(native):
        if name.startswith("_") or inspect.ismodule(getattr(native, name)):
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
    options = native.default_options()
    check(condition=options == native.Options(options.xtol, options.rtol, options.max_iter))
    check(condition=native.default_options_f32().rtol > options.rtol)
    root = native.bisect(f=lambda x: x - 1, a=0, b=2, options=options)
    check(
        condition=root
        == native.Root(
            root.root,
            root.value,
            root.lo,
            root.hi,
            root.iterations,
            root.evaluations,
            root.stop,
        ),
    )
    check(condition=root.stop == native.Stop.EXACT_ZERO)
    check(condition=native.bisect_f32(lambda x: x - 1, 0, 2).root == root.root)
    check(
        condition=(
            native.Stop.NONE,
            native.Stop.EXACT_ZERO,
            native.Stop.TOLERANCE,
            native.Stop.NO_PROGRESS,
        )
        == (0, 1, 2, 3),
    )
    with pytest.raises(AttributeError):
        options.xtol = 0
    with pytest.raises(AttributeError):
        root.root = 0
