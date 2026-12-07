# Copyright (c) 2026 Kevin J. Rice
"""Build the pyrmroots platform wheel with the C library of capi/ inside."""
# ruff: noqa: S603 - the only subprocess is a fixed cargo argument list

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_roots_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_roots_capi.dylib"
    return "libricemath_roots_capi.so"


def release_dir() -> Path:
    """Return the cargo release folder, with CARGO_TARGET_DIR and CARGO_BUILD_TARGET."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or "target")
    if not target_dir.is_absolute():
        target_dir = ROOT / target_dir
    triple = os.environ.get("CARGO_BUILD_TARGET", "").strip()
    return target_dir / triple / "release" if triple else target_dir / "release"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of `pyrmroots/_lib/`."""

    def run(self) -> None:
        """Run the normal build_py, then cargo, then copy the library."""
        super().run()
        cargo = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-roots-capi"]
        features = os.environ.get("PYRMROOTS_CARGO_FEATURES", "").strip()
        if features:
            command += ["--features", features]
        subprocess.run(command, cwd=ROOT, check=True)
        source = release_dir() / library_name()
        destination = Path(self.build_lib) / "pyrmroots" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: the library is loaded with ctypes, not as a module."""

    def finalize_options(self) -> None:
        """Mark the wheel root as platlib when the distribution reports a native part."""
        super().finalize_options()
        self.root_is_pure = not self.distribution.has_ext_modules()

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library in `_lib/`."""
        return True


for licence in LICENCES:
    if not (HERE / licence).is_file() and (ROOT / licence).is_file():
        shutil.copy2(ROOT / licence, HERE / licence)

setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
