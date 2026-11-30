Before: 63 uncaught mutants; killed: pending final verification; equivalent: 0.

The tests in `tests/mutants_toms748.rs` use the public API only. Prescribed
ordinates are synthetic callback inputs, not oracle fixture values. Expectations
come from exact rational interpolation, binary rounding, midpoint placement,
next-float boundaries, and the documented iteration/evaluation accounting.
No surviving mutant is assumed equivalent merely because a scan misses it.

| Location | Mutation | Loop bound |
| --- | --- | --- |
| `src/toms748.rs:125:18` | `==` to `!=` | Unbounded: at phase 1 with width at most `old_halfwidth`, lines 126–127 keep phase 1 and continue before the iteration check without changing the bracket. |
| `src/toms748.rs:125:23` | `&&` to `||` | Unbounded: once phase 4 is reached the condition is true, and the unchanged contracted bracket can keep the disjunction true at phase 1, repeatedly bypassing the iteration check. |

Both timeout mutations can bypass `max_iter`; neither production line is changed.
The unmutated phase-4 continue changes phase to 1, making that guard false on the
next pass and allowing the iteration-limit check to run.
