# Copyright (c) 2026 Kevin J. Rice
"""Load and declare the C ABI without third-party dependencies."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""

    def __init__(self, message: str) -> None:
        """Describe the configured and fallback lookup locations."""
        super().__init__(message)


def structure(name: str, scalar: type[ct.c_double] | type[ct.c_float]) -> type[ct.Structure]:
    """Mirror one header structure with the requested floating-point width."""
    fields = {
        "Options": [("xtol", scalar), ("rtol", scalar), ("max_iter", ct.c_uint32)],
        "Result": [(key, scalar) for key in ("root", "value", "lo", "hi")]
        + [("iterations", ct.c_uint32), ("evaluations", ct.c_uint32), ("stop", ct.c_int32)],
        "Error": [("status", ct.c_int32)]
        + [(key, scalar) for key in ("x", "value", "lo", "hi", "f_lo", "f_hi")]
        + [("reason", ct.c_char * 64)],
    }
    return type(name, (ct.Structure,), {"_fields_": fields[name]})


Options64, Result64, Error64 = (
    structure(name, ct.c_double) for name in ("Options", "Result", "Error")
)
Options32, Result32, Error32 = (
    structure(name, ct.c_float) for name in ("Options", "Result", "Error")
)
Fn64 = ct.CFUNCTYPE(ct.c_double, ct.c_double, ct.c_void_p)
Fn32 = ct.CFUNCTYPE(ct.c_float, ct.c_float, ct.c_void_p)


def load() -> ct.CDLL:
    """Find the configured library or the repository release build and declare its ABI."""
    filename = {"darwin": "libricemath_roots_capi.dylib", "win32": "ricemath_roots_capi.dll"}.get(
        sys.platform,
        "libricemath_roots_capi.so",
    )
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_ROOTS_LIB")
    try:
        library = ct.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"Cannot load RICEMATH_ROOTS_LIB={configured!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for suffix, scalar, options, result, detail, callback in (
        ("", ct.c_double, Options64, Result64, Error64, Fn64),
        ("_f32", ct.c_float, Options32, Result32, Error32, Fn32),
    ):
        defaults = getattr(library, f"rm_roots_options_default{suffix}")
        defaults.argtypes, defaults.restype = [ct.POINTER(options)], ct.c_int32
        solver = getattr(library, f"rm_roots_bisect_detail{suffix}")
        solver.argtypes = [
            callback,
            ct.c_void_p,
            scalar,
            scalar,
            ct.POINTER(options),
            ct.POINTER(result),
            ct.POINTER(detail),
        ]
        solver.restype = ct.c_int32
    library.rm_roots_status_name.argtypes = [ct.c_int32]
    library.rm_roots_status_name.restype = ct.c_char_p
    library.rm_roots_version.argtypes = []
    library.rm_roots_version.restype = ct.c_char_p
    return library


LIB = load()
