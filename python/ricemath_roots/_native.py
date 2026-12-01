# Copyright (c) 2026 Kevin J. Rice
"""Load and declare the C ABI without third-party dependencies."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""


ABI = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    fields = {
        "Options": [("xtol", scalar), ("rtol", scalar), ("max_iter", ct.c_uint32)],
        "Result": [(key, scalar) for key in ("root", "value", "lo", "hi")]
        + [("iterations", ct.c_uint32), ("evaluations", ct.c_uint32), ("stop", ct.c_int32)],
        "Error": [("status", ct.c_int32)]
        + [(key, scalar) for key in ("x", "value", "lo", "hi", "f_lo", "f_hi")]
        + [("reason", ct.c_char * 64)],
    }
    ABI[suffix] = (
        *(type(name, (ct.Structure,), {"_fields_": items}) for name, items in fields.items()),
        ct.CFUNCTYPE(scalar, scalar, ct.c_void_p),
    )


def load() -> ct.CDLL:
    """Find the configured library or the repository release build and declare its ABI."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_roots_capi" + suffix
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_ROOTS_LIB")
    try:
        library = ct.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_ROOTS_LIB={configured!r}; {fallback}"
        raise LibraryNotFoundError(message) from error
    for suffix, (options, result, detail, callback) in ABI.items():
        scalar = ct.c_float if suffix else ct.c_double
        defaults = getattr(library, f"rm_roots_options_default{suffix}")
        defaults.argtypes, defaults.restype = [ct.POINTER(options)], ct.c_int32
        solver = getattr(library, f"rm_roots_bisect_detail{suffix}")
        pointers = [ct.POINTER(kind) for kind in (options, result, detail)]
        solver.argtypes = [callback, ct.c_void_p, scalar, scalar, *pointers]
        solver.restype = ct.c_int32
    library.rm_roots_status_name.argtypes = [ct.c_int32]
    library.rm_roots_status_name.restype = ct.c_char_p
    library.rm_roots_version.argtypes = []
    library.rm_roots_version.restype = ct.c_char_p
    return library


LIB = load()


def defaults(suffix: str) -> tuple[float, float, int]:
    """Read either precision's default options from the C library."""
    options = ABI[suffix][0]()
    getattr(LIB, f"rm_roots_options_default{suffix}")(ct.byref(options))
    return options.xtol, options.rtol, options.max_iter
