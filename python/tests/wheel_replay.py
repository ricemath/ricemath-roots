# Copyright (c) 2026 Kevin J. Rice
"""Replay the catalog through an installed pyrmroots wheel, from a folder outside the checkout.

Usage: wheel_replay.py <repository root>. A release wheel has no catalog callbacks, so this
runs the Python-callback replay; the gate runs the full file against a catalog-feature wheel.
"""
# ruff: noqa: S603 - the subprocesses are fixed cargo and pytest argument lists

import os
import subprocess
import sys
import tempfile
from pathlib import Path


def main() -> int:
    """Write the catalog with cargo, then run test_replay.py with the installed package."""
    root = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as folder:
        catalog = Path(folder) / "catalog_results.tsv"
        command = ["cargo", "run", "--locked", "--quiet", "-p", "ricemath-roots-wasm"]
        command += ["--features", "catalog", "--example", "catalog_results"]
        with catalog.open("w", encoding="utf-8") as output:
            subprocess.run(command, cwd=root, stdout=output, check=True)
        env = {k: v for k, v in os.environ.items() if k not in {"RICEMATH_ROOTS_LIB", "PYTHONPATH"}}
        env |= {"RICEMATH_ROOTS_CATALOG": str(catalog), "PYTHONDONTWRITEBYTECODE": "1"}
        test = root / "python" / "tests" / "test_replay.py"
        pytest = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", str(test)]
        pytest += ["-k", "python_callbacks or catalog_required"]
        return subprocess.run(pytest, cwd=folder, env=env, check=False).returncode


if __name__ == "__main__":
    sys.exit(main())
