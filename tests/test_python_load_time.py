"""Load-time check of python/pyrmathroots: no ctypes subscript in an annotation without the future.

ctypes._SimpleCData, Array and _Pointer are subscriptable at run time only from a later Python
(_SimpleCData from 3.14). An annotation is evaluated when the module loads, unless the module has
the future import of annotations. A file that subscripts one of these in an annotation and lacks
the future import fails to load on Python 3.11 to 3.13. Standard library only; runs on Python 3.11+.
"""

import ast
import unittest
from pathlib import Path

CTYPES_CLASSES = frozenset({"_SimpleCData", "Array", "_Pointer"})
PACKAGE = Path(__file__).resolve().parent.parent / "python" / "pyrmathroots"


def annotations(tree: ast.AST) -> list[ast.expr]:
    """Return every annotation expression: arguments, return types and annotated assignments."""
    found: list[ast.expr] = []
    for node in ast.walk(tree):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            args = [*node.args.posonlyargs, *node.args.args, *node.args.kwonlyargs]
            args += [a for a in (node.args.vararg, node.args.kwarg) if a is not None]
            found += [a.annotation for a in args if a.annotation is not None]
            if node.returns is not None:
                found.append(node.returns)
        elif isinstance(node, ast.AnnAssign):
            found.append(node.annotation)
    return found


def has_future_annotations(tree: ast.AST) -> bool:
    """Return True when the module imports annotations from __future__."""
    return any(
        isinstance(node, ast.ImportFrom)
        and node.module == "__future__"
        and any(alias.name == "annotations" for alias in node.names)
        for node in ast.walk(tree)
    )


def ctypes_subscripts(tree: ast.AST) -> list[int]:
    """Return the line numbers of subscripts of a ctypes class inside an annotation."""
    lines: list[int] = []
    for annotation in annotations(tree):
        for node in ast.walk(annotation):
            if not isinstance(node, ast.Subscript):
                continue
            value = node.value
            name = value.attr if isinstance(value, ast.Attribute) else getattr(value, "id", "")
            if name in CTYPES_CLASSES:
                lines.append(node.lineno)
    return lines


def load_time_faults(source: str) -> list[int]:
    """Return the lines that fail to load on Python 3.11 to 3.13; empty when the source is safe."""
    tree = ast.parse(source)
    if has_future_annotations(tree):
        return []
    return ctypes_subscripts(tree)


class LoadTimeAnnotationTest(unittest.TestCase):
    """Package files must not subscript a ctypes class in an annotation at load time."""

    def test_package_files_have_no_ctypes_subscript_at_load_time(self) -> None:
        """Every file in python/pyrmathroots passes the check."""
        faults = {}
        for path in sorted(PACKAGE.glob("*.py")):
            lines = load_time_faults(path.read_text(encoding="utf-8"))
            if lines:
                faults[path.name] = lines
        assert faults == {}, "ctypes subscript in an annotation without the future import"

    def test_detects_the_fault_in_a_module_without_the_future_import(self) -> None:
        """The check reports the line of the subscript when the future import is missing."""
        bad = "import ctypes as ct\ndef _array(s: type[ct._SimpleCData[float]]) -> None: ...\n"
        assert load_time_faults(bad) == [2]

    def test_passes_the_same_module_with_the_future_import(self) -> None:
        """The same signature passes once the future import is present."""
        good = (
            "from __future__ import annotations\nimport ctypes as ct\n"
            "def _array(s: type[ct._SimpleCData[float]]) -> None: ...\n"
        )
        assert load_time_faults(good) == []

    def test_detects_array_and_pointer_in_return_and_variable_annotations(self) -> None:
        """Array and _Pointer are flagged in return and variable annotations too."""
        bad = (
            "import ctypes as ct\n"
            "def f() -> tuple[ct.Array[ct.c_int64], int]: ...\n"
            "x: ct._Pointer[ct.c_int] = None\n"
        )
        assert load_time_faults(bad) == [2, 3]

    def test_plain_annotations_and_runtime_subscripts_are_not_flagged(self) -> None:
        """Bare ctypes names and subscripts outside annotations are not faults."""
        ok = (
            "import ctypes as ct\n"
            "ARR = ct.Array\n"
            "def f(a: ct.Array) -> list[int]:\n"
            "    return ct.Array[ct.c_int]\n"
        )
        assert load_time_faults(ok) == []


if __name__ == "__main__":
    unittest.main()
