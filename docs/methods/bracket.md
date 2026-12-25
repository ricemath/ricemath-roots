# Methods of src/bracket.rs

## expand_bracket

Definition: given `a`, `b` without a sign change, it grows the interval about its midpoint `c0` by the
factor `k > 1` until the ends have a sign change or a zero. After step `n` the ends are
`lo_n = c0 - k^n (c0 - lo)` and `hi_n = c0 + k^n (hi - c0)`, in the unit of `x`.

Steps that the code does:

1. `factor` must be finite and greater than one, or `InvalidInput`.
2. The ends go through `start` with default options. A sign change or a zero at the start returns the
   input bracket at once (a zero returns `lo = hi = root`).
3. For each of `max_steps` passes: grow both ends from the original midpoint (each pass multiplies the
   distance by `factor`, it does not compound on the last end), return `InvalidInput` when an end is not
   finite, evaluate `f` at both new ends, and return when one value is zero or the signs differ.
4. After `max_steps` passes it returns `NoSignChange` with the last ends and values.

A function value that is not finite gives `NonFiniteValue`. The scipy text (`_bracket.py`) is a behaviour
reference only; the growth rule above is the code's own.
