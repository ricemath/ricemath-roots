"""Stage the Java replay with callbacks from a separate catalog helper library."""

import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
source = (root / "java/src/test/java/com/ricemath/roots/ReplayTest.java").read_text(
    encoding="utf-8"
)
old = 'Roots.nativeFunction("catalog_fd2",'
# Reflection keeps the restricted calls in one adapter without a compiler lint exemption.
# The runtime still enforces --enable-native-access for the caller module.
new = "catalogHandle("
helper = """
    private static MethodHandle catalogHandle(FunctionDescriptor descriptor) {
        String property = System.getProperty("ricemath.roots.catalog");
        if (property == null) {
            throw new IllegalStateException("system property ricemath.roots.catalog is not set");
        }
        try {
            var lookup = (SymbolLookup) SymbolLookup.class
                    .getMethod("libraryLookup", Path.class, Arena.class)
                    .invoke(null, Path.of(System.getProperty("ricemath.roots.catalog")).toAbsolutePath(),
                            Arena.global());
            return (MethodHandle) Linker.class
                    .getMethod("downcallHandle", MemorySegment.class, FunctionDescriptor.class,
                            Linker.Option[].class)
                    .invoke(Linker.nativeLinker(),
                            lookup.find("rm_roots_catalog_fd2").orElseThrow(),
                            descriptor, new Linker.Option[0]);
        } catch (ReflectiveOperationException error) {
            throw new ExceptionInInitializerError(error);
        }
    }
"""
if source.count(old) != 1:
    sys.exit("expected exactly one catalog callback lookup in ReplayTest.java")
out = Path(sys.argv[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(
    source.replace(old, new).replace(
        "    private ReplayTest() {}", "    private ReplayTest() {}" + helper
    ),
    encoding="utf-8",
)
