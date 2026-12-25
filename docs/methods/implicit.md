# Methods of src/implicit.rs

## attach_derivative

Calculates the derivative of a root with respect to the parameters, for the equation `r(x, p) = 0`
(`x` in U, parameters `p_i`). Inputs: the root `x*`, the residual `r` as a dual number whose value is
`r(x*, p)` and whose parts are `dr/dp_i`, and `slope = dr/dx` at `x*`.

Derivation: start from `r(x(p), p) = 0` for all `p` near the given point, with `x(p)` differentiable. The
chain rule gives `(dr/dx)(dx/dp_i) + dr/dp_i = 0`. When `dr/dx != 0` this gives
`dx/dp_i = -(dr/dp_i)/(dr/dx)`. This is the implicit function rule; the code forms exactly this quotient for
each part.

Steps that the code does: return `None` when the root, the residual value or the slope is not finite, or the
slope is 0. Otherwise return the dual number with value `x*` and parts `-part/slope`. It does not check that
`x*` is a root.
