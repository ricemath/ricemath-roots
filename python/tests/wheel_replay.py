# Copyright (c) 2026 Kevin J. Rice
"""Replay the catalog through an installed pyrmathroots wheel, from a folder outside the checkout.

Usage: wheel_replay.py <repository root> <catalog_results.tsv> <C library with catalog>. The
wheel workflow writes the catalog and builds the catalog C library with cargo first. The
installed wheel must use its pyo3 module; the replay runs through it with equal bits.
"""

import os
import sys
from pathlib import Path

import pytest


def main() -> int:
    """Run the pyo3 replay and parity tests in this process with the installed package."""
    root, catalog, library = (Path(arg).resolve() for arg in sys.argv[1:4])
    os.environ.pop("PYRMATHROOTS_BACKEND", None)
    os.environ |= {
        "RICEMATH_ROOTS_CATALOG": str(catalog),
        "RICEMATH_ROOTS_LIB": str(library),
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    tests = root / "python" / "pyo3" / "tests"
    files = [str(tests / "test_replay.py"), str(tests / "test_backends.py")]
    return int(pytest.main(["-q", "-p", "no:cacheprovider", *files]))


if __name__ == "__main__":
    sys.exit(main())
