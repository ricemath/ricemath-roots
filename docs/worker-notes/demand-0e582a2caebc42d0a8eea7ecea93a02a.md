Will add the remaining C solver and bracket-expansion exports in capi/src/lib.rs.
Read the repository plan, provenance rules, and existing ABI before changing code.
Add unit tests first and verify that the missing exports fail compilation.
Implement shared boundary wrappers, then run focused tests and tools/gate.sh.
