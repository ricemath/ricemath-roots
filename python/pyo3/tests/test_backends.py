# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, verify the same names, signatures and errors."""

import importlib
import inspect
from collections.abc import Callable

import pyrmathroots
import pytest
from pyrmathroots import _native_pyo3 as compiled
from pyrmathroots import _solvers as ctypes_layer
from pyrmathroots import _sturm
from test_bisect import check

ERRORS = ("RootsError", "NoSignChangeError", "NonFiniteValueError")
ERRORS += ("InvalidInputError", "IterationLimitError")


def public_names() -> list[str]:
<<<<<<< HEAD
    """Return the public names that both backends serve (the Sturm functions use ctypes only)."""
    names = [name for name in pyrmathroots.__all__ if name != "LibraryNotFoundError"]
    return [
        n for n in names if getattr(getattr(pyrmathroots, n), "__module__", "") != _sturm.__name__
=======
    """Return the public names both backends serve (the system solvers are ctypes only)."""
    return [
        name
        for name in pyrmathroots.__all__
        if name != "LibraryNotFoundError" and "system" not in name.lower()
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
    ]


def parameters(value: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter of a callable or a constructor."""
    signature = inspect.signature(value)
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def test_installed_package_uses_the_pyo3_module() -> None:
    """Given the built package, when it is imported, then the pyo3 module is in use."""
    check(condition=pyrmathroots.BACKEND == "pyo3")
    for name in public_names():
        check(condition=getattr(pyrmathroots, name) is getattr(compiled, name))
    check(condition=pyrmathroots.__version__ == compiled.__version__)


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


def test_backend_switch_selects_ctypes(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given PYRMATHROOTS_BACKEND=ctypes, when the package is imported, then ctypes is in use."""
    monkeypatch.setenv("PYRMATHROOTS_BACKEND", "ctypes")
    try:
        importlib.reload(pyrmathroots)
        check(condition=pyrmathroots.BACKEND == "ctypes")
        check(condition=pyrmathroots.bisect is ctypes_layer.bisect)
    finally:
        monkeypatch.delenv("PYRMATHROOTS_BACKEND")
        importlib.reload(pyrmathroots)
    check(condition=pyrmathroots.BACKEND == "pyo3")
