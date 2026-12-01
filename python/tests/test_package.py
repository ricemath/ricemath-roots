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

import ricemath_roots as roots
from ricemath_roots import _native as native
from test_bisect import _check


def test_package() -> None:
    """Given exports and a missing library, when importing, then match stubs and fail clearly."""
    stub = ast.parse(Path(roots.__file__).with_suffix(".pyi").read_text())
    signatures = {
        name: list(ins.signature(kind.__init__).parameters)
        for name, kind in (("OSError", OSError), ("Exception", Exception), ("IntEnum", IntEnum))
    }
    for node in stub.body:
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = [arg.arg for arg in node.args.args]
        elif isinstance(node, ast.ClassDef):
            base = next((base.id for base in node.bases if isinstance(base, ast.Name)), "")
            signatures[node.name] = signatures.get(base, [])
            if node.decorator_list:
                fields = [item.target for item in node.body if isinstance(item, ast.AnnAssign)]
                signatures[node.name] = ["self", *(f.id for f in fields if isinstance(f, ast.Name))]
            for item in node.body:
                if isinstance(item, ast.FunctionDef) and item.args.kwarg is not None:
                    signatures[node.name] = [arg.arg for arg in item.args.args] + [
                        item.args.kwarg.arg,
                    ]
    for name in roots.__all__:
        value = getattr(roots, name)
        function = value.__init__ if ins.isclass(value) else value
        _check(condition=list(ins.signature(function).parameters) == signatures[name])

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
    _check(condition=result.returncode != 0)
    for text in ("LibraryNotFoundError", missing, "target/release"):
        _check(condition=text in result.stderr)


def test_native_signatures() -> None:
    """Given the loaded ABI, when calling C, then use the header types."""
    for name, count in (
        ("options_default", 1),
        ("bisect_detail", 7),
        ("status_name", 1),
        ("version", 0),
    ):
        for suffix in ("", "_f32") if name in {"options_default", "bisect_detail"} else ("",):
            function = getattr(native.LIB, f"rm_roots_{name}{suffix}")
            returns = (
                native.ct.c_char_p if name in {"status_name", "version"} else native.ct.c_int32
            )
            _check(condition=len(function.argtypes) == count and function.restype is returns)
