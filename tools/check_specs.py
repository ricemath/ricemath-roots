"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names an existing solver module declared in src/lib.rs, has the keys below, a
`read:` value for each citation and the routes O, X and P with a test file. Each `pub fn`
of a solver module has a spec; a spec has status `implemented` exactly when its function
exists, and then its test files exist.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOLVER_MODULES = [
    "bisect",
    "brent",
    "toms748",
    "chandrupatla",
    "itp",
    "ridders",
    "newton",
    "bracket",
    "system",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "signature",
    "summary",
    "citations",
    "validation",
    "evaluations",
]
READ = {"direct", "via", "none"}


def solver_functions(errors: list[str]) -> dict[str, str]:
    """Collect public solver functions and report missing modules."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in SOLVER_MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"mod {mod};" not in lib:
            errors.append(
                f"solver module {mod}: src/{mod}.rs missing or not declared in src/lib.rs"
            )
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def check_spec(spec: pathlib.Path, fns: dict[str, str], errors: list[str]) -> str | None:
    """Check one spec and return its name when its required keys exist."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return None
    name, mod = top["name"], top["module"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in SOLVER_MODULES:
        errors.append(f"{where}: module {mod} is not a solver module")
    if f"pub fn {name}<" not in top["signature"]:
        errors.append(f"{where}: signature does not name pub fn {name}")
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    check_status(top, tests, where, fns, errors)
    return name


def check_status(
    top: dict[str, str],
    tests: list[str],
    where: pathlib.Path,
    fns: dict[str, str],
    errors: list[str],
) -> None:
    """Check implementation status and the test paths of an implemented spec."""
    name, mod, status = top["name"], top["module"], top["status"]
    exists = fns.get(name) == mod
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but pub fn {name} in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors += [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]


def check_helper_spec(errors: list[str]) -> None:
    """Check spec/implicit.yaml: the implicit-derivative helper is not a solver."""
    spec = ROOT / "spec" / "implicit.yaml"
    text = spec.read_text(encoding="utf-8")
    src = (ROOT / "src" / "implicit.rs").read_text(encoding="utf-8")
    if "pub fn attach_derivative<" not in src or "pub fn attach_derivative<" not in text:
        errors.append("spec/implicit.yaml: pub fn attach_derivative missing")
    if not (ROOT / "tests" / "implicit.rs").is_file() or "read: none" not in text:
        errors.append("spec/implicit.yaml: test file or citation read value missing")


def check_polynomial_spec(errors: list[str]) -> None:
    """Check spec/polynomial/polynomial.yaml: one spec for the functions of src/polynomial.rs."""
    text = (ROOT / "spec" / "polynomial" / "polynomial.yaml").read_text(encoding="utf-8")
    src = (ROOT / "src" / "polynomial.rs").read_text(encoding="utf-8")
    for name in (
        "quadratic_roots",
        "cubic_roots",
        "polynomial_roots",
        "polynomial_root_errors",
        "polynomial_roots_work_len",
    ):
        if f"pub fn {name}" not in src and f"pub const fn {name}" not in src:
            errors.append(f"src/polynomial.rs: pub fn {name} missing")
        if f"pub fn {name}" not in text and f"pub const fn {name}" not in text:
            errors.append(f"spec/polynomial/polynomial.yaml: signature of {name} missing")
    if not (ROOT / "tests" / "polynomial.rs").is_file() or "read: via" not in text:
        errors.append("spec/polynomial/polynomial.yaml: test file or citation read value missing")


def check_sturm_spec(errors: list[str]) -> None:
    """Check spec/sturm/sturm.yaml: one spec for the functions of src/sturm.rs."""
    text = (ROOT / "spec" / "sturm" / "sturm.yaml").read_text(encoding="utf-8")
    src = (ROOT / "src" / "sturm.rs").read_text(encoding="utf-8")
    listed = re.findall(r"^  - (\w+)$", text.split("signatures:")[0], re.MULTILINE)
    for name in sorted(set(re.findall(r"^pub fn (\w+)", src, re.MULTILINE))):
        if name not in listed:
            errors.append(f"spec/sturm/sturm.yaml: function {name} missing")
        if f"pub fn {name}(" not in text:
            errors.append(f"spec/sturm/sturm.yaml: signature of {name} missing")
    errors += [
        f"spec/sturm/sturm.yaml: key {key} missing"
        for key in ("formula", "range", "citations", "validation")
        if f"\n{key}:" not in text
    ]
    if not (ROOT / "tests" / "sturm.rs").is_file() or "read: none" not in text:
        errors.append("spec/sturm/sturm.yaml: test file or citation read value missing")


def main() -> None:
    """Report inconsistent specs and exit with a failing status if any exist."""
    errors: list[str] = []
    fns = solver_functions(errors)
    seen = set()
    check_helper_spec(errors)
    check_polynomial_spec(errors)
    check_sturm_spec(errors)
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        if spec.stem == "implicit":
            continue
        name = check_spec(spec, fns, errors)
        if name is not None:
            seen.add(name)
    errors += [
        f"src/{mod}.rs: pub fn {n} has no spec/{n}.yaml" for n, mod in fns.items() if n not in seen
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(seen)} specs, {len(fns)} public solvers implemented, all consistent")


if __name__ == "__main__":
    main()
