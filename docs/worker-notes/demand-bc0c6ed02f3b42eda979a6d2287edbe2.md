Port libm log2/log2f and Brent within the four Go files and provenance row.
Start with failing Go tests, generate reference bits using the pinned Rust libm.
Check fixture replay and edge cases, then run the configured full gate.
Read licence and added libm provenance before reading the source. CodeGraph has zero indexed files, so read named files directly. Initial Go tests now demonstrate the missing symbols.
Local Go cache needed: default cache is read-only. Building reference generator and implementing log2 with explicit rounding conversions.
