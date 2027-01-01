"""Check package imports preserve the interpreter's Python lock state."""

import json
import os
import subprocess
import sys
from pathlib import Path

import pyrmathroots
from gil_probe import compare


def test_import_preserves_gil_state() -> None:
    """Given a fresh interpreter, when imported, then the package preserves its lock state."""
    package_folder = str(Path(pyrmathroots.__file__).resolve().parent.parent)
    done = subprocess.run(
        [sys.executable, str(Path(__file__).with_name("gil_probe.py"))],
        env=os.environ | {"PYTHONPATH": package_folder},
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
    )
    assert done.returncode == 0, done.stderr
    states = json.loads(done.stdout)
    assert compare(states["before"], states["after"], free_threaded=states["free_threaded"])
    assert states["backend"] == pyrmathroots.BACKEND


def test_compare_rejects_wrong_pairs() -> None:
    """Given wrong lock states, when compared, then changes and free-threaded locks fail."""
    for free_threaded in (False, True):
        assert not compare(False, True, free_threaded=free_threaded)
        assert not compare(True, False, free_threaded=free_threaded)
    assert not compare(True, True, free_threaded=True)
    assert compare(True, True, free_threaded=False)
    assert compare(False, False, free_threaded=True)
    assert compare(False, False, free_threaded=False)
