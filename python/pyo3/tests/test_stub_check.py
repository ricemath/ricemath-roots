# Copyright (c) 2026 Kevin J. Rice
"""Given the built package, when its stub is read with `ast`, then names, fields and members agree."""

import ast
from pathlib import Path

from pyrmathroots import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]
from test_bisect import check

STUB = Path(__file__).resolve().parents[2] / "pyrmathroots" / "_native_pyo3.pyi"


def stub_problems(source: str, module: object) -> list[str]:
    """Return the reasons the stub `source` does not match the compiled `module`."""
    problems: list[str] = []
    tree = ast.parse(source)
    for node in tree.body:
        # Imports of typing and enum names are not package names; only classes and functions are.
        if not isinstance(node, ast.ClassDef | ast.FunctionDef):
            continue
        names = [node.name]
        for name in names:
            if name.startswith("_"):
                continue
            if not hasattr(module, name):
                problems.append(f"public name {name} missing in the package")
            if isinstance(node, ast.ClassDef):
                problems.extend(class_problems(node, getattr(module, name, None)))
    return problems


def is_int_literal(node: ast.expr) -> bool:
    """Return True when the expression is a plain integer literal."""
    return isinstance(node, ast.Constant) and type(node.value) is int


def class_problems(node: ast.ClassDef, cls: object) -> list[str]:
    """Return the missing fields, methods or non-int enum members of a stub class."""
    problems: list[str] = []
    # Exceptions get their attributes at raise time, so skip them here.
    if isinstance(cls, type) and issubclass(cls, BaseException):
        return problems
    is_int_enum = any(isinstance(base, ast.Name) and base.id == "IntEnum" for base in node.bases)
    for item in node.body:
        if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name):
            member = item.target.id
        elif isinstance(item, ast.FunctionDef) and not item.name.startswith("__"):
            member = item.name
        elif isinstance(item, ast.Assign) and is_int_enum:
            problems.extend(
                f"enum member {node.name}.{target.id} is not an int"
                for target in item.targets
                if isinstance(target, ast.Name) and not is_int_literal(item.value)
            )
            continue
        else:
            continue
        if cls is None or not hasattr(cls, member):
            problems.append(f"field, property or method {node.name}.{member} missing")
    return problems


def test_stub_matches_the_compiled_package() -> None:
    """Given the built package, when the stub is read with ast, then nothing is missing."""
    problems = stub_problems(STUB.read_text(encoding="utf-8"), native)
    check(condition=problems == [])


def test_each_stub_problem_is_found(tmp_path: Path) -> None:
    """Given changed stub copies, when checked, then a missing name, field and non-int member are found."""
    source = STUB.read_text(encoding="utf-8")
    missing_name = source.replace("\ndef bisect(", "\ndef bisect_renamed_away(", 1)
    missing_field = source.replace("    stop: Stop\n", "    stop_missing: Stop\n", 1)
    bad_member = source.replace("    NONE = 0\n", '    NONE = "0"\n', 1)
    for changed in (missing_name, missing_field, bad_member):
        check(condition=changed != source)
    copies = {"name": missing_name, "field": missing_field, "member": bad_member}
    for label, changed in copies.items():
        path = tmp_path / f"{label}.pyi"
        path.write_text(changed, encoding="utf-8")
        problems = stub_problems(path.read_text(encoding="utf-8"), native)
        check(condition=problems != [])
    found = {label: stub_problems(text, native) for label, text in copies.items()}
    check(condition=any("bisect_renamed_away" in p for p in found["name"]))
    check(condition=any("Root.stop_missing" in p for p in found["field"]))
    check(condition=any("Stop.NONE is not an int" in p for p in found["member"]))
