# Methods of src/polynomial.rs

Coefficients are in ascending order: `c[0] + c[1] x + ... + c[n] x^n`.

## Complex::new

Definition: builds the complex number `re + im i` from its two parts. It does not check them.

## polynomial_roots_work_len

Definition: the length of the `work` slice that `polynomial_roots` needs for degree `n`: `3 (n + 1)`
numbers of the float type.

## quadratic_roots

Calculates the roots of `a x^2 + b x + c = 0`.

Derivation: complete the square, `a (x + b/(2a))^2 = (b^2 - 4ac)/(4a)`. With `D = b^2 - 4ac` the roots are
`(-b +- sqrt(D))/(2a)`. For `D < 0` they are `-b/(2a) +- i sqrt(-D)/(2|a|)`. For `D >= 0`, one of the two
signs adds magnitudes and the other subtracts them, which loses digits when `b^2 >> |4ac|`. Let
`q = -(b + sign(b) sqrt(D))/2`: no subtraction. Then `x1 = q/a` is a root, and from the sum and product of
the roots (`x1 x2 = c/a`) the other is `x2 = c/q`.

Steps that the code does: `InvalidInput` for a non-finite coefficient or `a = 0`. Scale the three
coefficients by a power of two so that the largest is near 1 (no overflow; `a` tiny against `b`, `c` gives
`InvalidInput`). `D` is computed as `b^2 - 4ac` with the rounding error of each product added back (fused
multiply-add). `D < 0` gives the complex pair (`im` positive first). Otherwise `q` as above (both roots 0
when `q = 0`), and the roots in ascending order.

## cubic_roots

Calculates the roots of `a x^3 + b x^2 + c x + d = 0`. The code does:

1. `InvalidInput` for a non-finite coefficient, `a = 0`, or a radius that overflows. Divide by `a`.
2. Bound: all real roots are inside `[-R, R]` with `R = 1 + max(|b|, |c|, |d|)`. Find a real root with
   `brent` on this interval (`xtol = 0`, `max_iter = 400`).
3. Polish it with two Newton steps, each kept only if `|f|` does not grow.
4. Deflate: `x^3 + b x^2 + c x + d = (x - r)(x^2 + q1 x + q0)` with `q1 = b + r` and `q0 = c + r q1`, or
   `q0 = -d/r` when `|r q1| > |c|`. The quadratic goes to `quadratic_roots`.
5. A complex pair is refined by two Newton steps on the whole cubic for one root; its conjugate is kept.

Source: none read for steps 2 to 5; the function is in the gap list.

## cubic_roots_u

Calculates the roots of `a x^3 + b x^2 + c x + d = 0` for inputs with a standard deviation.

Derivation: for independent inputs the first-order rule is `s_y^2 = sum_i (dy/dx_i s_i)^2`. Each slope
`dy/dx_i` is a central difference of `cubic_roots` (`src/numeric_slope.rs`), accepted only if the slopes from
the left and from the right and two step widths agree. The value is the plain result of `cubic_roots`, bit
for bit.

## polynomial_roots

Calculates all complex roots of a real polynomial by the Aberth-Ehrlich iteration. The code does:

1. Options and sizes are checked (`InvalidInput`). Leading zero coefficients (the roots at 0) are cut and
   the roots at 0 are written last. Degree 1 is `-c0/c1`.
2. Start values: the upper convex hull of the points `(k, ln |c_k|)` gives radii `exp(slope)`; the start
   points of each hull segment are spread by angle `2 pi (j/u + k0/(2m)) + 0.7`.
3. Sweeps (at most `max_iter`): a root is flagged done when `|p(z)| <= 4 n eps B` (`B` the running bound of
   the Horner sum); the Newton ratio `p/p'` is taken in the reversed polynomial when `|z| > 1`. For the
   others the Aberth step is `z - w` with `w = N/(1 - N S)` where `S = sum 1/(z_k - z_j)`; a step that is not
   finite is replaced by a small fixed step.
4. `IterationLimit` when roots are not done after `max_iter` sweeps.
5. Real snap: a root with an imaginary part is made real when the real part passes the stop test; then
   conjugate pairs are made exact.

Source: the Aberth article, taken from the task text, not read for the register; the function is in the
gap list.

## polynomial_root_errors

Calculates, for each given root `z`, the bound `n |p(z)/p'(z)|` of its distance to the nearest true root
(`n` the degree), using the same Newton ratio as `polynomial_roots`. A NaN ratio gives infinity. Errors:
`InvalidInput` for wrong lengths, a non-finite coefficient, or a zero last coefficient.

Source: none read for the bound; the function is in the gap list.
