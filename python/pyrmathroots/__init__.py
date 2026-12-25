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

<<<<<<< HEAD
from ._sturm import (
    count_negative_roots,
    count_positive_roots,
    count_real_roots,
    count_real_roots_in,
    count_real_roots_in_rational,
    count_real_roots_rational,
    has_multiple_root,
    isolate_real_roots,
    real_roots,
    refine_real_roots,
    root_bound,
    sign_changes,
=======
# The system solvers always use ctypes over the C library; the compiled module has no system
# functions yet (see docs/python.md).
from ._system import (
    SystemOptions,
    SystemRoot,
    SystemStop,
    default_system_options,
    default_system_options_f32,
    solve_system,
    solve_system_f32,
    solve_system_with_jacobian,
    solve_system_with_jacobian_f32,
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
)

__all__ = [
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
    "SystemOptions",
    "SystemRoot",
    "SystemStop",
    "bisect",
    "bisect_f32",
    "brent",
    "brent_f32",
    "chandrupatla",
    "chandrupatla_f32",
    "count_negative_roots",
    "count_positive_roots",
    "count_real_roots",
    "count_real_roots_in",
    "count_real_roots_in_rational",
    "count_real_roots_rational",
    "default_options",
    "default_options_f32",
    "default_system_options",
    "default_system_options_f32",
    "expand_bracket",
    "expand_bracket_f32",
    "halley",
    "halley_f32",
    "has_multiple_root",
    "isolate_real_roots",
    "itp",
    "itp_f32",
    "newton",
    "newton_f32",
    "real_roots",
    "refine_real_roots",
    "ridders",
    "ridders_f32",
<<<<<<< HEAD
    "root_bound",
    "sign_changes",
=======
    "solve_system",
    "solve_system_f32",
    "solve_system_with_jacobian",
    "solve_system_with_jacobian_f32",
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
    "toms748",
    "toms748_f32",
]
