#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, verify the same public names, signatures and errors."""

import inspect
import os
import subprocess
import sys

import pyrmroots
from pyrmroots import _native_pyo3 as compiled
from pyrmroots import _solvers as ctypes_layer
from test_bisect import check

ERRORS = ("RootsError", "NoSignChangeError", "NonFiniteValueError")
ERRORS += ("InvalidInputError", "IterationLimitError")


def public_names() -> list[str]:
    """Return the public names of the ctypes layer that both backends serve."""
    return [name for name in pyrmroots.__all__ if name != "LibraryNotFoundError"]


def parameters(value: object) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter of a callable or a constructor."""
    signature = inspect.signature(value)  # type: ignore[arg-type]
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def test_installed_package_uses_the_pyo3_module() -> None:
    """Given the built package, when it is imported, then the pyo3 module is in use."""
    check(condition=pyrmroots.BACKEND == "pyo3")
    for name in public_names():
        check(condition=getattr(pyrmroots, name) is getattr(compiled, name))
    check(condition=pyrmroots.__version__ == compiled.__version__)


def test_same_names_and_signatures() -> None:
    """When the public names are compared, then each exists in both with the same signature."""
    for name in public_names():
        check(condition=hasattr(ctypes_layer, name) and hasattr(compiled, name))
        mine, theirs = getattr(ctypes_layer, name), getattr(compiled, name)
        if name in ERRORS or name == "Stop":
            continue
        check(condition=parameters(mine) == parameters(theirs))


def test_same_error_classes() -> None:
    """When the error classes are compared, then the hierarchy is the same in both."""
    for layer in (ctypes_layer, compiled):
        base = layer.RootsError
        check(condition=issubclass(base, Exception))
        for name in ERRORS[1:]:
            check(condition=issubclass(getattr(layer, name), base))
    for name in ERRORS:
        check(condition=getattr(ctypes_layer, name).__name__ == getattr(compiled, name).__name__)
    for layer in (ctypes_layer, compiled):
        try:
            layer.bisect(lambda x: x * x + 1.0, 0.0, 1.0)
        except layer.NoSignChangeError as error:
            check(condition=(error.status, error.status_name) == (1, "no_sign_change"))
            check(condition=(error.lo, error.hi, error.f_lo, error.f_hi) == (0.0, 1.0, 1.0, 2.0))
        else:
            check(condition=False)


def test_same_stop_members() -> None:
    """When the Stop members are compared, then names and values agree."""
    names = ("NONE", "EXACT_ZERO", "TOLERANCE", "NO_PROGRESS")
    for value, name in enumerate(names):
        check(condition=getattr(ctypes_layer.Stop, name) == value)
        check(condition=getattr(compiled.Stop, name) == value)


def test_backend_switch_selects_ctypes() -> None:
    """Given PYRMROOTS_BACKEND=ctypes, when the package is imported, then ctypes is in use."""
    code = "import pyrmroots, pyrmroots._solvers as s; print(pyrmroots.BACKEND, pyrmroots.bisect is s.bisect)"
    result = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
        env=os.environ | {"PYRMROOTS_BACKEND": "ctypes"},
    )
    check(condition=result.returncode == 0 and result.stdout.split() == ["ctypes", "True"])
