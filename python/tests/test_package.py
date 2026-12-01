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
        match node:
            case ast.FunctionDef(name=name, args=args):
                signatures[name] = [arg.arg for arg in args.args]
            case ast.ClassDef(
                name=name, body=body, bases=[ast.Name(id=base)], decorator_list=decorators
            ):
                signatures[name] = signatures.get(base, [])
                if decorators:
                    signatures[name] = [
                        "self",
                        *(
                            item.target.id
                            for item in body
                            if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name)
                        ),
                    ]
                for item in body:
                    if isinstance(item, ast.FunctionDef) and item.args.kwarg is not None:
                        signatures[name] = [arg.arg for arg in item.args.args] + [
                            item.args.kwarg.arg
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
    for suffix, (options, result, detail, callback) in native.ABI.items():
        scalar = native.ct.c_float if suffix else native.ct.c_double
        for name, args, returns in (
            (f"options_default{suffix}", [native.ct.POINTER(options)], native.ct.c_int32),
            (
                f"bisect_detail{suffix}",
                [
                    callback,
                    native.ct.c_void_p,
                    scalar,
                    scalar,
                    *(native.ct.POINTER(kind) for kind in (options, result, detail)),
                ],
                native.ct.c_int32,
            ),
            ("status_name", [native.ct.c_int32], native.ct.c_char_p),
            ("version", [], native.ct.c_char_p),
        ):
            function = getattr(native.LIB, f"rm_roots_{name}")
            _check(condition=(function.argtypes, function.restype) == (args, returns))
