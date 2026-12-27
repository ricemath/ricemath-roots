# Copyright (c) 2026 Kevin J. Rice
"""Check that each wheel in FOLDER holds the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each *.whl must have *.dist-info/licenses/<name> for LICENSE-MIT, LICENSE-APACHE and NOTICE, and
the text must equal the root file. Line ends are compared as LF, because Windows can change them.
Exits 1 at the first problem; exits 1 when FOLDER holds no wheel.
"""

import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends made LF."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel: Path) -> None:
    """Exit when the wheel lacks a licence file or holds one that differs from the root."""
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCE_FILES:
            want = normal((ROOT / name).read_bytes())
            matches = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
            if not matches:
                sys.exit(f"{wheel.name}: no *.dist-info/licenses/{name}")
            for member in matches:
                if normal(archive.read(member)) != want:
                    sys.exit(f"{wheel.name}: {member} differs from the repository root {name}")


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]."""
    if len(argv) != 2:
        sys.exit("usage: check_wheel_licences.py FOLDER")
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        sys.exit(f"no .whl file in {argv[1]}")
    for wheel in wheels:
        check_wheel(wheel)
    print(f"licence files OK in {len(wheels)} wheel(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
