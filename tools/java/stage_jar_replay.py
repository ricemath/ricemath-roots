#!/usr/bin/env python3
"""Stage the Java replay with callbacks from a separate catalog helper library."""
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[2]
source = (root / "java/src/test/java/com/ricemath/roots/ReplayTest.java").read_text(encoding="utf-8")
old = 'Roots.nativeFunction("catalog_fd2",'
new = """Linker.nativeLinker().downcallHandle(
            SymbolLookup.libraryLookup(Path.of(System.getProperty("ricemath.roots.catalog")),
                    Arena.global()).find("catalog_fd2").orElseThrow(),"""
if source.count(old) != 1:
    sys.exit("expected exactly one catalog callback lookup in ReplayTest.java")
out = Path(sys.argv[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(source.replace(old, new), encoding="utf-8")
