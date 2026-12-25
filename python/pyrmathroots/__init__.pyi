# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum
from typing import TypeAlias

Fn: TypeAlias = Callable[[float], float]
FnD1: TypeAlias = Callable[[float], tuple[float, float]]
FnD2: TypeAlias = Callable[[float], tuple[float, float, float]]

__all__ = [
    "InvalidInputError",
    "IterationLimitError",
    "LibraryNotFoundError",
    "NoSignChangeError",
]
__all__ += ["NonFiniteValueError", "Options", "Root", "RootsError"]
__all__ += ["Stop", "bisect", "bisect_f32", "brent"]
__all__ += ["brent_f32", "chandrupatla", "chandrupatla_f32", "expand_bracket"]
__all__ += ["expand_bracket_f32", "halley", "halley_f32", "itp"]
__all__ += ["itp_f32", "newton", "newton_f32", "ridders"]
__all__ += ["Bracket", "ridders_f32", "toms748", "toms748_f32"]
__all__ += ["default_options", "default_options_f32"]
__all__ += ["count_negative_roots", "count_positive_roots", "count_real_roots"]
__all__ += ["count_real_roots_in", "count_real_roots_in_rational", "count_real_roots_rational"]
__all__ += ["has_multiple_root", "isolate_real_roots", "real_roots", "refine_real_roots"]
__all__ += ["root_bound", "sign_changes"]

class LibraryNotFoundError(OSError): ...

class RootsError(Exception):
    status: int
    status_name: str
    def __init__(self, status: int, **fields: float | str) -> None: ...

class NoSignChangeError(RootsError):
    lo: float
    hi: float
    f_lo: float
    f_hi: float

class NonFiniteValueError(RootsError):
    x: float
    value: float

class InvalidInputError(RootsError):
    reason: str

class IterationLimitError(RootsError):
    best: float
    lo: float
    hi: float
    iterations: int
    evaluations: int

class Stop(IntEnum):
    NONE = 0
    EXACT_ZERO = 1
    TOLERANCE = 2
    NO_PROGRESS = 3

@dataclass(frozen=True)
class Options:
    xtol: float
    rtol: float
    max_iter: int

@dataclass(frozen=True)
class Root:
    root: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop

__version__: str
BACKEND: str  # "pyo3" when the compiled module loads, else "ctypes"

def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def bisect(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def bisect_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...

@dataclass(frozen=True)
class Bracket:
    lo: float
    hi: float
    f_lo: float
    f_hi: float
    evaluations: int

def brent(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def brent_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def toms748(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def toms748_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def chandrupatla(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def chandrupatla_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def itp(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def itp_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def ridders(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def ridders_f32(f: Fn, a: float, b: float, options: Options | None = None) -> Root: ...
def newton(f: FnD1, a: float, b: float, x0: float, options: Options | None = None) -> Root: ...
def newton_f32(f: FnD1, a: float, b: float, x0: float, options: Options | None = None) -> Root: ...
def halley(f: FnD2, a: float, b: float, x0: float, options: Options | None = None) -> Root: ...
def halley_f32(f: FnD2, a: float, b: float, x0: float, options: Options | None = None) -> Root: ...
def expand_bracket(
    f: Fn,
    a: float,
    b: float,
    factor: float = 2.0,
    max_steps: int = 60,
) -> Bracket: ...
def expand_bracket_f32(
    f: Fn,
    a: float,
    b: float,
    factor: float = 2.0,
    max_steps: int = 60,
) -> Bracket: ...
<<<<<<< HEAD
def count_real_roots(c: Sequence[int]) -> int: ...
def count_positive_roots(c: Sequence[int]) -> int: ...
def count_negative_roots(c: Sequence[int]) -> int: ...
def sign_changes(c: Sequence[int]) -> int: ...
def has_multiple_root(c: Sequence[int]) -> bool: ...
def root_bound(c: Sequence[int]) -> float: ...
def count_real_roots_rational(num: Sequence[int], den: Sequence[int]) -> int: ...
def count_real_roots_in(c: Sequence[int], a: tuple[int, int], b: tuple[int, int]) -> int: ...
def count_real_roots_in_rational(
    num: Sequence[int], den: Sequence[int], a: tuple[int, int], b: tuple[int, int]
) -> int: ...
def isolate_real_roots(c: Sequence[int]) -> list[tuple[float, float]]: ...
def refine_real_roots(
    c: Sequence[int], intervals: Sequence[tuple[float, float]], tolerance: float
) -> list[tuple[float, float]]: ...
def real_roots(c: Sequence[int]) -> list[tuple[float, float]]: ...
=======

class SystemStop(IntEnum):
    RESIDUAL = 1
    STEP = 2
    NO_PROGRESS = 3
    EVALUATION_LIMIT = 4

@dataclass(frozen=True)
class SystemOptions:
    f_tol: float
    x_tol: float
    max_evals: int
    scale: Sequence[float] | None = None
    step: Sequence[float] | None = None

@dataclass(frozen=True)
class SystemRoot:
    x: tuple[float, ...]
    f: tuple[float, ...]
    stop: SystemStop
    residual: float
    iterations: int
    evaluations: int
    jacobian_evaluations: int
    condition: float

def default_system_options() -> SystemOptions: ...
def default_system_options_f32() -> SystemOptions: ...
def solve_system(
    f: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot: ...
def solve_system_f32(
    f: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot: ...
def solve_system_with_jacobian(
    f: Callable,
    jac: Callable,
    x0: Sequence[float],
    options: SystemOptions | None = None,
) -> SystemRoot: ...
def solve_system_with_jacobian_f32(
    f: Callable,
    jac: Callable,
    x0: Sequence[float],
    options: SystemOptions | None = None,
) -> SystemRoot: ...
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9
