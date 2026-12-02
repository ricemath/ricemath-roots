Will inspect the merged pyo3 package and repository rules, then complete the packet within its file scope.
Will verify callback and error compatibility against ctypes, package stubs, and the offline package build.
Will run focused checks and tools/gate.sh, record timings and any host limitations; no git writes.
Initial compatibility test cannot collect until the native libraries are built. Added the test first; now implementing the excluded package and its independent lockfile.
