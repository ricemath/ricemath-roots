# Copyright (c) 2026 Kevin J. Rice
"""Root finders for f64 and f32: the compiled pyo3 module, else ctypes over the C library.

The wheel holds the compiled module `pyrmathroots._native_pyo3`. Without it, or with
PYRMATHROOTS_BACKEND=ctypes, the package loads the C library through ctypes.
"""

import os
from importlib.util import find_spec

from ._errors import LibraryNotFoundError

if os.environ.get("PYRMATHROOTS_BACKEND") != "ctypes" and find_spec(f"{__name__}._native_pyo3"):
    from ._native_pyo3 import (
        Bracket,
        InvalidInputError,
        IterationLimitError,
        NonFiniteValueError,
        NoSignChangeError,
        Options,
        Root,
        RootsError,
        Stop,
        bisect,
        bisect_f32,
        brent,
        brent_f32,
        chandrupatla,
        chandrupatla_f32,
        default_options,
        default_options_f32,
        expand_bracket,
        expand_bracket_f32,
        halley,
        halley_f32,
        itp,
        itp_f32,
        newton,
        newton_f32,
        ridders,
        ridders_f32,
        toms748,
        toms748_f32,
    )
    from ._native_pyo3 import __version__ as __version__

    BACKEND = "pyo3"
else:
    from ._solvers import (
        Bracket,
        InvalidInputError,
        IterationLimitError,
        NonFiniteValueError,
        NoSignChangeError,
        Options,
        Root,
        RootsError,
        Stop,
        bisect,
        bisect_f32,
        brent,
        brent_f32,
        chandrupatla,
        chandrupatla_f32,
        default_options,
        default_options_f32,
        expand_bracket,
        expand_bracket_f32,
        halley,
        halley_f32,
        itp,
        itp_f32,
        newton,
        newton_f32,
        ridders,
        ridders_f32,
        toms748,
        toms748_f32,
    )
    from ._solvers import __version__ as __version__

    BACKEND = "ctypes"

# The system solvers always use ctypes over the C library; the compiled module has no system
# functions yet (see docs/python.md).
from ._system import (  # noqa: E402
    SystemOptions,
    SystemRoot,
    SystemStop,
    default_system_options,
    default_system_options_f32,
    solve_system,
    solve_system_f32,
    solve_system_with_jacobian,
    solve_system_with_jacobian_f32,
)

__all__ = [
    "SystemOptions",
    "SystemRoot",
    "SystemStop",
    "default_system_options",
    "default_system_options_f32",
    "solve_system",
    "solve_system_f32",
    "solve_system_with_jacobian",
    "solve_system_with_jacobian_f32",
    "Bracket",
    "InvalidInputError",
    "IterationLimitError",
    "LibraryNotFoundError",
    "NoSignChangeError",
    "NonFiniteValueError",
    "Options",
    "Root",
    "RootsError",
    "Stop",
    "bisect",
    "bisect_f32",
    "brent",
    "brent_f32",
    "chandrupatla",
    "chandrupatla_f32",
    "default_options",
    "default_options_f32",
    "expand_bracket",
    "expand_bracket_f32",
    "halley",
    "halley_f32",
    "itp",
    "itp_f32",
    "newton",
    "newton_f32",
    "ridders",
    "ridders_f32",
    "toms748",
    "toms748_f32",
]
