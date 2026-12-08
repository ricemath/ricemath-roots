"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file and of the generator sources
(tools/oracle/problems.py, tools/oracle/gen_fixtures.py), and the number of data rows of
each fixture file. A hand edit of a fixture, or a change of a generator source without a new
run of the generator, changes a sha256 and fails this check. Every file in tests/fixtures/
must be listed, and each fixture file must start with the generator header line.
Committed fixtures must use the fixed base catalog, not dense stress output.
"""

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
HEADER = "# generator: tools/oracle/gen_fixtures.py "
SOURCES = ("tools/oracle/problems.py", "tools/oracle/gen_fixtures.py")


def check_fixture(data: bytes, rows: str, rel: str, errors: list[str]) -> None:
    """Check the header, catalog density and row count of one fixture."""
    text = data.decode("utf-8").splitlines()
    if not text or not text[0].startswith(HEADER):
        errors.append(f"{rel}: first line is not the generator header")
    if any(
        (t.startswith("# density:") and t != "# density: 1")
        or (not t.startswith("#") and ".dense" in t.partition("\t")[0])
        for t in text
    ):
        errors.append(
            f"{rel}: dense stress output is outside the fixed base catalog; "
            "regenerate it in a separate --out directory"
        )
    body = [t for t in text if not t.startswith("#")]
    if len(body) - 1 != int(rows):
        errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")


def main(root: pathlib.Path = ROOT) -> None:
    """Report fixture integrity errors of the checkout at root; exit 1 if any exist."""
    fix = root / "tests" / "fixtures"
    errors, listed = [], set()
    lines = (fix / "MANIFEST").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        path = root / rel
        listed.add(path)
        if path.parent != fix and rel not in SOURCES:
            # A manifest written with --out names its own folder; it does not belong here.
            errors.append(
                f"{rel}: MANIFEST names a file outside tests/fixtures; a manifest of a "
                "separate --out directory must not replace tests/fixtures/MANIFEST"
            )
        if not path.is_file():
            errors.append(f"{rel}: listed in MANIFEST but missing")
            continue
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != digest:
            errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
        if rel not in SOURCES:
            check_fixture(data, rows, rel, errors)
    errors.extend(
        f"{path.relative_to(root)}: not listed in tests/fixtures/MANIFEST"
        for path in sorted(fix.iterdir())
        if path.name != "MANIFEST" and path not in listed
    )
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")


if __name__ == "__main__":
    main()
