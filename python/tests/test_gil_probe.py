"""Check package imports preserve the interpreter's Python lock state."""

import asyncio
import json
import os
import sys
from pathlib import Path

import pyrmathroots
from gil_probe import compare


def test_import_preserves_gil_state() -> None:
    """Given a fresh interpreter, when imported, then the package preserves its lock state."""
    package_folder = str(Path(pyrmathroots.__file__).resolve().parent.parent)

    async def probe() -> tuple[int, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            str(Path(__file__).with_name("gil_probe.py")),
            env=os.environ | {"PYTHONPATH": package_folder},
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        try:
            stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=20)
        except TimeoutError:
            process.kill()
            await process.wait()
            raise
        return await process.wait(), stdout, stderr

    code, stdout, stderr = asyncio.run(probe())
    assert code == 0, stderr.decode()
    states = json.loads(stdout)
    assert compare(
        before=states["before"], after=states["after"], free_threaded=states["free_threaded"]
    )
    assert states["backend"] == pyrmathroots.BACKEND


def test_compare_rejects_wrong_pairs() -> None:
    """Given wrong lock states, when compared, then changes and free-threaded locks fail."""
    for free_threaded in (False, True):
        assert not compare(before=False, after=True, free_threaded=free_threaded)
        assert not compare(before=True, after=False, free_threaded=free_threaded)
    assert not compare(before=True, after=True, free_threaded=True)
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
    assert compare(before=False, after=False, free_threaded=False)
