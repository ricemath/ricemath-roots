Before: 63 uncaught mutants; killed by this row: 63; equivalent: 0.

The tests in `tests/mutants_toms748.rs` use the public API with synthetic callback inputs and expectations from exact rational interpolation, binary rounding, midpoint placement, next-float boundaries, and documented accounting; no survivor is assumed equivalent merely because a scan misses it.

| Location | Mutation | Loop bound |
| --- | --- | --- |
| `src/toms748.rs:125:18` | `==` to `!=` | Unbounded: at phase 1 with width at most `old_halfwidth`, lines 126–127 keep phase 1 and continue before the iteration check without changing the bracket. |
| `src/toms748.rs:125:23` | `&&` to `||` | Unbounded: once phase 4 is reached the condition is true, and the unchanged contracted bracket can keep the disjunction true at phase 1, repeatedly bypassing the iteration check. |

Both timeout mutations can bypass `max_iter`; neither production line is changed. The unmutated phase-4 continue sets phase 1, making that guard false on the next pass and allowing the iteration-limit check to run.

Verification with cargo-mutants 27.1.0: 81 mutations, 79 caught, zero missed, and the two timeouts listed above; all 63 originally missed mutations are caught.
