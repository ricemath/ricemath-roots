# Copyright (c) 2026 Kevin J. Rice
"""Load and declare the C ABI without third-party dependencies."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._errors import LibraryNotFoundError

ABI = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    fields = {
        "Options": [("xtol", scalar), ("rtol", scalar), ("max_iter", ct.c_uint32)],
        "Result": [(key, scalar) for key in ("root", "value", "lo", "hi")]
        + [("iterations", ct.c_uint32), ("evaluations", ct.c_uint32), ("stop", ct.c_int32)],
        "Error": [("status", ct.c_int32)]
        + [(key, scalar) for key in ("x", "value", "lo", "hi", "f_lo", "f_hi")]
        + [("reason", ct.c_char * 64)],
        "Bracket": [(key, scalar) for key in ("lo", "hi", "f_lo", "f_hi")]
        + [("evaluations", ct.c_uint32)],
    }
    ABI[suffix] = (
        *(
            type(name, (ct.Structure,), {"_fields_": fields[name]})
            for name in ("Options", "Result", "Error")
        ),
        ct.CFUNCTYPE(scalar, scalar, ct.c_void_p),
        type("Bracket", (ct.Structure,), {"_fields_": fields["Bracket"]}),
        *(
            ct.CFUNCTYPE(None, scalar, ct.c_void_p, *([ct.POINTER(scalar)] * count))
            for count in (2, 3)
        ),
    )


def load() -> ct.CDLL:
    """Find the configured, installed or repository library and declare its ABI.

    The order is RICEMATH_ROOTS_LIB, then `_lib/` of an installed wheel, then
    `target/release/` of the repository, then the pyo3 module file, which holds the C exports.
    """
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_roots_capi" + suffix
    here = Path(__file__).resolve()
    installed = here.parent / "_lib" / filename
    fallback = here.parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_ROOTS_LIB")
    # find_spec reads the file name of the module and does not import it.
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module = spec.origin if spec is not None and spec.origin else None
    if configured is not None:
        candidate = configured
    elif installed.is_file():
        candidate = str(installed)
    elif fallback.is_file() or module is None:
        candidate = str(fallback)
    else:
        candidate = module
    try:
        library = ct.CDLL(candidate)
    except OSError as error:
        message = f"RICEMATH_ROOTS_LIB={configured!r}; {installed}; {fallback}; module {module}"
        raise LibraryNotFoundError(message) from error
    for suffix, (options, result, detail, callback, bracket, d1, d2) in ABI.items():
        scalar = ct.c_float if suffix else ct.c_double
        defaults = getattr(library, f"rm_roots_options_default{suffix}")
        defaults.argtypes, defaults.restype = [ct.POINTER(options)], ct.c_int32
        bracketing = ("bisect", "brent", "toms748", "chandrupatla", "itp", "ridders")
        methods: dict[str, object] = dict.fromkeys(bracketing, callback)
        methods |= {"newton": d1, "halley": d2, "expand_bracket": callback}
        for name, cb in methods.items():
            solver = getattr(library, f"rm_roots_{name}_detail{suffix}")
            extra = [scalar] if name in ("newton", "halley") else []
            tail = [*extra, ct.POINTER(options), ct.POINTER(result), ct.POINTER(detail)]
            if name == "expand_bracket":
                tail = [scalar, ct.c_uint32, ct.POINTER(bracket), ct.POINTER(detail)]
            solver.argtypes = [cb, ct.c_void_p, scalar, scalar, *tail]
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
