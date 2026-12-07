# Copyright (c) 2026 Kevin J. Rice
"""Replay the catalog through an installed pyrmroots wheel, from a folder outside the checkout.

Usage: wheel_replay.py <repository root> <catalog_results.tsv>. The wheel workflow writes the
catalog with cargo first. A release wheel has no catalog callbacks, so this runs the
Python-callback replay; the gate runs the full file against a catalog-feature wheel.
"""

import os
import sys
from pathlib import Path

import pytest


def main() -> int:
    """Run test_replay.py in this process with the installed package and the given catalog."""
    root, catalog = (Path(arg).resolve() for arg in sys.argv[1:3])
    os.environ.pop("RICEMATH_ROOTS_LIB", None)
    os.environ |= {"RICEMATH_ROOTS_CATALOG": str(catalog), "PYTHONDONTWRITEBYTECODE": "1"}
    test = root / "python" / "tests" / "test_replay.py"
    selection = "python_callbacks or catalog_required"
    return int(pytest.main(["-q", "-p", "no:cacheprovider", str(test), "-k", selection]))


if __name__ == "__main__":
    sys.exit(main())
