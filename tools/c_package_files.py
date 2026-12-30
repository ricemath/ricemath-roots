"""Write the pkg-config and CMake files of a C archive folder.

Standard library only. Usage:
    python3 -I tools/c_package_files.py PACKAGE_DIR [--system linux|macos|windows]

It fills the templates in capi/package/ with the version of capi/Cargo.toml and writes
PACKAGE_DIR/lib/pkgconfig/ricemath_roots.pc and
PACKAGE_DIR/lib/cmake/ricemath_roots/{ricemath_rootsConfig.cmake,ricemath_rootsConfigVersion.cmake}.
"""

import argparse
import platform
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# System libraries of the static library, as in the smoke test step of c-release.yml.
LIBS_PRIVATE = {"linux": "-lm -ldl -lpthread", "macos": "-lm", "windows": ""}
# Name of the shared library inside the binary, as build.rs sets it (SONAME, install name).
SONAME = {
    "linux": "libricemath_roots_capi.so",
    "macos": "@rpath/libricemath_roots_capi.dylib",
    "windows": "ricemath_roots_capi.dll",
}


def cargo_version(cargo_toml: Path) -> str:
    """Return the package version of a Cargo.toml."""
    match = re.search(r'^version = "([^"]+)"', cargo_toml.read_text(encoding="utf-8"), re.MULTILINE)
    if match is None:
        message = f"no version in {cargo_toml}"
        raise SystemExit(message)
    return match.group(1)


def version_file(version: str) -> str:
    """Return the text of ricemath_rootsConfigVersion.cmake: same major and minor version."""
    major, minor = version.split(".")[:2]
    return f"""set(PACKAGE_VERSION "{version}")
set(_ricemath_roots_major {major})
set(_ricemath_roots_minor {minor})
if(PACKAGE_FIND_VERSION_MAJOR EQUAL _ricemath_roots_major
   AND PACKAGE_FIND_VERSION_MINOR EQUAL _ricemath_roots_minor)
  set(PACKAGE_VERSION_COMPATIBLE TRUE)
else()
  set(PACKAGE_VERSION_COMPATIBLE FALSE)
endif()
if(PACKAGE_FIND_VERSION STREQUAL PACKAGE_VERSION)
  set(PACKAGE_VERSION_EXACT TRUE)
endif()
unset(_ricemath_roots_major)
unset(_ricemath_roots_minor)
"""


def write_files(package: Path, system: str, root: Path = ROOT) -> None:
    """Fill the templates and write the files below package/lib."""
    version = cargo_version(root / "capi" / "Cargo.toml")
    fill = {
        "@VERSION@": version,
        "@LIBS_PRIVATE@": LIBS_PRIVATE[system],
        "@SONAME@": SONAME[system],
    }
    pc_dir = package / "lib" / "pkgconfig"
    cmake_dir = package / "lib" / "cmake" / "ricemath_roots"
    pc_dir.mkdir(parents=True, exist_ok=True)
    cmake_dir.mkdir(parents=True, exist_ok=True)
    for template, target in (
        (root / "capi/package/ricemath_roots.pc.in", pc_dir / "ricemath_roots.pc"),
        (
            root / "capi/package/ricemath_rootsConfig.cmake.in",
            cmake_dir / "ricemath_rootsConfig.cmake",
        ),
    ):
        text = template.read_text(encoding="utf-8")
        for key, value in fill.items():
            text = text.replace(key, value)
        target.write_text(text, encoding="utf-8", newline="\n")
    (cmake_dir / "ricemath_rootsConfigVersion.cmake").write_text(
        version_file(version), encoding="utf-8", newline="\n"
    )


def main() -> int:
    """Parse the arguments and write the files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("package")
    names = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}
    default = names.get(platform.system(), "linux")
    parser.add_argument("--system", choices=sorted(LIBS_PRIVATE), default=default)
    args = parser.parse_args()
    write_files(Path(args.package), args.system)
    return 0


if __name__ == "__main__":
    sys.exit(main())
