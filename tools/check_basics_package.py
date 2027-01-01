"""Check the C parts list and run the repository example using a staged pkg-config file."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Stage the shared C package, generate its metadata and compile the example."""
    with tempfile.TemporaryDirectory() as folder:
        stage = Path(folder)
        subprocess.run(
            [
                sys.executable,
                "-I",
                "tools/make_sbom.py",
                "ricemath-roots-capi",
                str(stage / "capi.cdx.json"),
            ],
            cwd=ROOT,
            check=True,
        )
        sbom = json.loads((stage / "capi.cdx.json").read_text(encoding="utf-8"))
        if sbom["metadata"]["component"]["name"] != "ricemath-roots-capi":
            sys.exit("parts list: wrong root package")
        (stage / "include").mkdir()
        (stage / "lib").mkdir()
        shutil.copy2(ROOT / "capi/include/ricemath_roots.h", stage / "include")
        shutil.copy2(ROOT / "target/release/libricemath_roots_capi.so", stage / "lib")
        subprocess.run(
            [sys.executable, "-I", "tools/c_package_files.py", folder, "--system", "linux"],
            cwd=ROOT,
            check=True,
        )
        env = os.environ | {"PKG_CONFIG_PATH": str(stage / "lib/pkgconfig")}
        flags = subprocess.run(
            ["/usr/bin/env", "pkg-config", "--cflags", "--libs", "ricemath_roots"],
            env=env,
            capture_output=True,
            text=True,
            check=True,
        ).stdout.split()
        subprocess.run(
            [
                "/usr/bin/env",
                "cc",
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "capi/examples/example.c",
                *flags,
                "-lm",
                "-o",
                str(stage / "example"),
            ],
            cwd=ROOT,
            check=True,
        )
        subprocess.run(
            ["/usr/bin/env", str(stage / "example")],
            env=env | {"LD_LIBRARY_PATH": str(stage / "lib")},
            check=True,
        )
    print("C parts list and pkg-config example: ok")


if __name__ == "__main__":
    main()
