Will add the remaining C solver and bracket-expansion exports in capi/src/lib.rs.
Read the repository plan, provenance rules, and existing ABI before changing code.
Add unit tests first and verify that the missing exports fail compilation.
Implement shared boundary wrappers, then run focused tests and tools/gate.sh.
Added f64/f32 comparison and boundary tests; corrected a test macro variable collision, then confirmed compilation fails for exactly the 16 missing exports. Next implement the wrappers.
Implemented all 16 exports with shared result/error handling and NaN-initialized derivative outputs. Focused C API tests pass for both precisions, including exact field bits, null pointers, invalid factor, untouched outputs, and missing derivatives. Next run the full gate.
