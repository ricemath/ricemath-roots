# Copyright (c) 2026 Kevin J. Rice
"""Given the compiled module, `Stop` behaves as an IntEnum, and the README examples run on it."""

import copy
import pickle
import re
import runpy
from pathlib import Path

import pyrmathroots
import pytest
from pyrmathroots import _native_pyo3 as compiled  # pyright: ignore[reportMissingModuleSource]
from pyrmathroots import _solvers as ctypes_layer

README = (Path(__file__).resolve().parents[2] / "README.md").read_text(encoding="utf-8")
PAIR = re.compile(r"```python\n([^`]*)```\n\nThe output is:\n\n```text\n([^`]*)```\n")


def test_result_stop_has_name_and_value() -> None:
    """Given the compiled module, when result.stop is read, then name and value work."""
    result = compiled.bisect(lambda x: x * x - 2.0, 0.0, 2.0)
    assert pyrmathroots.BACKEND == "pyo3"
    assert isinstance(result.stop, compiled.Stop)
    assert result.stop.name == compiled.Stop(int(result.stop)).name
    assert result.stop.value == int(result.stop)


def test_both_forms_agree() -> None:
    """Given both forms, when the enums are compared, then the results are equal."""
    assert compiled.Stop is ctypes_layer.Stop
    assert [(m.name, m.value) for m in compiled.Stop] == [
        ("NONE", 0),
        ("EXACT_ZERO", 1),
        ("TOLERANCE", 2),
        ("NO_PROGRESS", 3),
    ]
    assert compiled.Stop(1) is ctypes_layer.Stop.EXACT_ZERO
    assert isinstance(compiled.Stop.TOLERANCE, int)
    assert compiled.Stop.TOLERANCE == 2
    assert hash(compiled.Stop.TOLERANCE) == hash(2)
    for member in compiled.Stop:
        assert pickle.dumps(member)
        rebuild, args = member.__reduce_ex__(2)[:2]
        assert rebuild(*args) is member
    root = compiled.Root(1.0, 0.0, 0.0, 2.0, 3, 4, compiled.Stop.NO_PROGRESS)
    assert root.stop is compiled.Stop.NO_PROGRESS
    assert compiled.Root(1.0, 0.0, 0.0, 2.0, 3, 4, 3) == root  # pyright: ignore[reportArgumentType]


def test_readme_examples_run_on_the_compiled_module(
    capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """Given python/README.md, when its examples run on the compiled module, then all pass."""
    assert pyrmathroots.BACKEND == "pyo3"
    pairs = PAIR.findall(README)
    assert pairs
    for index, (code, expected) in enumerate(pairs):
        program = tmp_path / f"example_{index}.py"
        program.write_text(code, encoding="utf-8")
        runpy.run_path(str(program))
        assert capsys.readouterr().out == expected, code


def test_wrong_integer_gives_the_same_error_in_both_layers() -> None:
    """Given a non-member integer, when used as a stop, then both layers raise one ValueError text."""
    texts = []
    for layer in (ctypes_layer, compiled):
        try:
            layer.Root(1.0, 0.0, 0.0, 2.0, 3, 4, 9)  # pyright: ignore[reportArgumentType]
            root_stop = None
        except ValueError as error:
            texts.append(str(error))
            continue
        try:
            root_stop = layer.Root(1.0, 0.0, 0.0, 2.0, 3, 4, 9).stop  # pyright: ignore[reportArgumentType]
        except ValueError as error:
            texts.append(str(error))
        assert root_stop is None
    assert texts == ["9 is not a valid Stop", "9 is not a valid Stop"]


def test_member_copy_and_pickle_keep_the_member() -> None:
    """Given a member, when it is copied or pickled, then the result is the same member."""
    member = compiled.Stop.TOLERANCE
    assert copy.copy(member) is member
    assert copy.deepcopy(member) is member
    rebuild, args = member.__reduce_ex__(2)[:2]
    assert rebuild(*args) is member
