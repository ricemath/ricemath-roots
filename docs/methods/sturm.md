# Methods of src/sturm.rs

Coefficients are integers in ascending order: `c[0] + c[1] x + ... + c[n] x^n`, `n <= 30`. All work is in
`i128` with checked operations; an overflow is `Overflow`, never a wrong count. The roots and the interval
ends have the unit of `x`; the counts have no unit.

The proofs of this page start from these facts only: the intermediate value theorem, Rolle's theorem, the
product rule for derivatives, and the division of polynomials with remainder. The names Sturm, Descartes and
Cauchy are the historical names of the results; the article "Sturm's theorem" of Wikipedia was read for the
statement only (see the register).

Notation: `rem(A, B)` is the remainder of the division of `A` by `B` (degree below that of `B`), so
`A = Q B + rem(A, B)`. `V(x)` is the number of sign changes in the list `P0(x), P1(x), ...` with the zeros
left out.

## Lemma 1: the sign of the pseudo-remainder

Derivation: let `B` have degree `m` and leading coefficient `lc`, and let `A` have degree `n >= m`. One
reduction step replaces `r` (it starts as `A`) by `lc r - coef x^(i-m) B`, where `coef x^i` is the leading
term of `r`; the term of degree `i` cancels, so the degree falls. Every step multiplies `r` by `lc` and
subtracts a multiple of `B`. After `k` steps (the steps for which the leading term is nonzero) the code has
`r = lc^k A / g - Q' B`, where `g` is the product of the positive contents that the code divided out (the
function `primitive` divides by the gcd of the coefficients, a positive number). Put `lambda = lc^k / g`. Then
`r = lambda A - Q' B`, hence `A = (Q'/lambda) B + r/lambda`. Because the degree of `r` is below `m`, the
uniqueness of the division gives `rem(A, B) = r/lambda`. The code keeps the sign `s = sign(lc)^k` (it
multiplies `s` by `sign(lc)` for each step) and negates `r` when `s < 0`. The result is `r s = |lambda|
rem(A, B)`, a positive multiple of the true remainder. For `n < m` the remainder is `A` itself and the code
only divides by the positive content. So `prem(A, B) = kappa rem(A, B)` with `kappa > 0` in all cases.

## sturm_sequence

Calculates the Sturm sequence of the square-free part of `c`. Unit: none. The code does:

1. `load_i64` checks the length (1 to 31 coefficients, at least one nonzero) and widens to `i128`.
2. `sqfree` finds the square-free part `S`: the content is divided out, `D = S'` is formed (and made
   primitive), and Euclid's algorithm with `prem` runs on `(c, c')` until the remainder is zero. The last
   nonzero member `g` is the gcd up to a nonzero factor. The code makes the sign of the leading coefficient of
   `g` positive and divides `c` by `g` exactly (`exact_div`); a remainder that does not divide is `Overflow`.
   The quotient is made primitive.
3. `build` sets `P0 = S`, `P1 = S'` (primitive), and `P(i+1) = -prem(P(i-1), P(i))` until the remainder is
   zero. A constant `S` gives a sequence of one member.
4. The first `count` members are written to `seq_out`; the rest of `seq_out` is as it was.

Valid range and errors: `InvalidInput` for an empty or zero `c`, degree above 30; `Overflow`.

Derivation of the property that the counts use (Sturm's theorem). Let `S` be square-free of degree
`d >= 1` and let `P0, ..., Pm` be the sequence of step 3. By Lemma 1, `P(i-1) = Q(i) P(i) - c(i) P(i+1)` with
`c(i) > 0` and `Q(i)` a polynomial (the primitive step divides by a positive number, which changes
`c(i)` but keeps it positive).

(a) `Pm` is a nonzero constant. The last member is a nonzero multiple of the gcd of `S` and `S'` (the
recurrence is Euclid's algorithm up to nonzero factors). `S` is square-free, so this gcd has degree 0: a
common nonconstant factor would be a repeated factor of `S`.

(b) Two neighbours do not vanish together. If `P(i)(x0) = P(i+1)(x0) = 0`, the recurrence
`P(i-1) = Q(i) P(i) - c(i) P(i+1)` gives `P(i-1)(x0) = 0`; repeating this down gives
`P0(x0) = P1(x0) = 0`, that is `S(x0) = S'(x0) = 0`, a repeated root of `S`. This contradicts that `S` is
square-free.

(c) At a zero of an inner member, the neighbours have opposite signs. If `P(i)(x0) = 0` with `0 < i < m`, the
recurrence gives `P(i-1)(x0) = -c(i) P(i+1)(x0)`, and by (b) both are nonzero.

(d) At a root of `P0`. Let `S(x0) = 0`. The root is simple, so `S'(x0) = P1(x0) != 0`, and near `x0` we have
`S(x) = P1(x0)(x - x0) + o(x - x0)`. So `P0` has the sign of `-P1(x0)` just left of `x0` and the sign of
`P1(x0)` just right of it.

Now let `x0` be any point and look at the sequence at `x0 - e`, `x0` and `x0 + e` for a small `e > 0`, small
enough that no member has a zero in `[x0 - e, x0 + e]` other than at `x0`, which is possible because a
polynomial that is not zero has finitely many roots and `Pm` is a nonzero constant. Members that are nonzero
at `x0` keep their sign on the whole interval by continuity.

- Inner member `P(i)` with `P(i)(x0) = 0`, `0 < i < m`. By (b), (c) the members `P(i-1)` and `P(i+1)` are nonzero
  at `x0` and have opposite signs there and so on the whole interval. The three signs are `(s, ?, -s)`; the
  number of changes in this part of the list is exactly one for each sign of `?` and when `?` is dropped (zero).
  Two vanishing members are never neighbours by (b), so the parts between nonvanishing members are
  independent. Hence a zero of an inner member does not change `V`: `V(x0 - e) = V(x0) = V(x0 + e)` as far as
  these members go.
- `P0` with `P0(x0) = 0`. By (d) the list starts `(-t, t, ...)` at `x0 - e`, `(t, ...)` at `x0` (the zero is
  dropped) and `(t, t, ...)` at `x0 + e`, with `t = sign(P1(x0))`. So `V(x0 - e) = V(x0) + 1` and
  `V(x0) = V(x0 + e)`.
- No member vanishes: nothing changes.

So `V` is a step function that falls by exactly 1 when `x` passes a root of `S` from left to right, and the
value at the root is the value to its right. For `a < b` this gives `V(a) - V(b) =` the number of roots of
`S` in the half-open interval `(a, b]`. At `+infinity` the sign of a polynomial is the sign of its leading
coefficient; at `-infinity` it is that sign times `(-1)^degree`; with these values `V(-infinity) - V(+infinity)`
is the number of roots on the whole line (take `a` below and `b` above all roots). The roots of `S` are the
distinct roots of `c`, because `S` is `c` divided by `gcd(c, c')`, which removes only the multiplicity.
For a constant `S` the list has one member and `V = 0` everywhere: no roots.

## square_free_part

Calculates `c / gcd(c, c')`, primitive, with the sign of the leading coefficient kept.

Derivation: write `c = Π (x - r_j)^(m_j) h(x)` over the distinct complex roots `r_j`. Then `c'` has the factor
`(x - r_j)^(m_j - 1)` for each `j` and no other common factor with `c` (the product rule gives
`c' = Σ m_j (x - r_j)^(m_j-1) Π_{k != j} (x - r_k)^(m_k) h + ...`, and the term of the root `r_j` is the only
one without the factor `(x - r_j)^(m_j)`). So `gcd(c, c') = Π (x - r_j)^(m_j - 1)` up to a constant, and
`c / gcd(c, c')` has each root once. The code finds the gcd by Euclid's algorithm with `prem` (Lemma 1: the
sequence of remainders is the Euclid sequence up to nonzero factors), divides exactly (`exact_div`, which
returns `Overflow` when a division is not exact), makes the quotient primitive, and returns its degree.

The code does: `InvalidInput` for an empty, zero or too long `c`, or an `out` shorter than `c`. `out` receives
the coefficients and entries beyond the first 31 are zeroed. The result is the degree `d - deg(gcd)`.

## has_multiple_root

Calculates whether some root of `c` has multiplicity 2 or more. Result: `bool`.

Derivation: by the derivation of `square_free_part`, `deg gcd(c, c') = Σ (m_j - 1)`. This is at least 1 exactly
when some `m_j >= 2`. The code returns `deg gcd >= 1` from `sqfree`. A constant `c` gives `false`.

## count_real_roots

Calculates the number of distinct real roots, `V(-infinity) - V(+infinity)`.

Derivation: by the derivation under `sturm_sequence`, this is the number of real roots of the square-free
part, which are the distinct real roots of `c`. The code builds the sequence (`build`), evaluates the signs at
the infinities (the sign of the leading coefficient, times `(-1)^degree` at `-infinity`), counts the changes
with zeros dropped (`variations`) and subtracts, with `saturating_sub`. Range: degree 1 to 30 (a nonzero
constant gives 0); `InvalidInput` for an empty or zero `c`; `Overflow`.

## count_real_roots_rational

Same-as `count_real_roots`: the code multiplies the coefficients `num[i]/den[i]` by the lcm of the
denominators (`clear_denominators`, checked) and calls the same routine. A positive factor does not change
the roots. Errors also: lengths differ, zero denominator.

## count_real_roots_in

Calculates the number of distinct real roots in `(a, b]` with `a = a_num/a_den`, `b = b_num/b_den`.

Derivation: the result is `V(a) - V(b)`, the number of roots of the square-free part in `(a, b]` by the
derivation under `sturm_sequence`. The sign of a member `p` of degree `d` at `num/den` (`den > 0` after
`rat` moves a negative sign to the numerator) is the sign of `den^d p(num/den) = Σ c_k num^k den^(d-k)`,
because `den^d > 0`. The code computes this sum by a homogeneous Horner scheme with checked products. The
code returns `InvalidInput` when `a >= b` (compared by cross multiplication) or a denominator is zero, and
`Overflow` when a product does not fit in `i128`.

## count_real_roots_in_rational

Same-as `count_real_roots_in`: the coefficients are cleared of denominators first, as in
`count_real_roots_rational`.

## count_positive_roots

Calculates the number of distinct real roots in `(0, +infinity)`.

Derivation: it is `V(0) - V(+infinity)`, the case `a = 0`, `b = +infinity` of the interval count (by the
derivation under `sturm_sequence`, which holds for a half-open interval with an infinite right end). The code
uses the point `0/1` and the sign of the leading coefficient at `+infinity`. A root at 0 is not counted
because the interval is open at 0.

## count_negative_roots

Calculates the number of distinct real roots in `(-infinity, 0)`.

Derivation: `V(-infinity) - V(0)` is the number of roots in `(-infinity, 0]`, by the derivation under
`sturm_sequence`. The roots in `(-infinity, 0)` are these, less one when 0 is a root. The code tests whether the
constant coefficient of the square-free part `P0` is zero (0 is a root of `c` exactly when it is a root of
`P0`) and subtracts 1 in that case.

## sign_changes

Calculates the number of sign changes in the list of coefficients with zeros left out; it is an upper bound
for the number of positive roots (the historical name is Descartes' rule of signs). It never fails; an empty
list gives 0.

Derivation: let `p(x) = Σ c_k x^k` with real coefficients, `Z(p)` the number of positive roots counted with
multiplicity and `V(p)` the number of sign changes in `c_0, c_1, ...` (zeros left out). Claim: `Z(p) <= V(p)`
and `V(p) - Z(p)` is even. Division of `p` by a power of `x` moves no positive root and no sign change, so let
`c_0 != 0` and let `c_n` be the last nonzero coefficient.

*Parity.* On `(0, +infinity)` the sign of `p` changes exactly at the roots of odd multiplicity (a factor
`(x - r)^m` changes sign at `r` exactly when `m` is odd, and the rest of `p` has a constant sign near a simple
change). So `p(0+) p(+infinity)` has the sign `(-1)^Z`. The sign of `p(0+)` is the sign of `c_0` and that of
`p(+infinity)` is the sign of `c_n`. A list that starts with the sign of `c_0` and ends with the sign of `c_n`
has an even number of sign changes exactly when the two signs are equal. So `V` and `Z` have the same parity.

*Bound.* Induction on `n`. For `n = 0`, `Z = V = 0`. Let `n >= 1` and assume the claim for degrees below `n`.
The derivative `p' = Σ k c_k x^(k-1)` has the coefficient list `c_1, ..., c_n` times positive numbers, so
`V(p') = V(c_1, ..., c_n)`, and this is `V(p)` or `V(p) - 1` (it is the list without `c_0`). By Rolle's
theorem there is a root of `p'` between two neighbouring distinct positive roots of `p`, and a root of
multiplicity `m` of `p` is a root of multiplicity `m - 1` of `p'`. With `r` distinct positive roots of
multiplicities `m_i` the derivative has at least `Σ (m_i - 1) + (r - 1) = Z(p) - 1` positive roots, so
`Z(p) - 1 <= Z(p') <= V(p') <= V(p)` (the induction step). So `Z(p) <= V(p) + 1`. With the parity, `V(p) - Z(p)`
is even and `>= -1`, so it is `>= 0`: `Z(p) <= V(p)`. Because `sign_changes` counts the list as given, its
result is `V`.

The function does not claim an exact count: the exact count is `count_positive_roots`.

## root_bound

Calculates `B = 1 + max_{k<n} |c_k / c_n|` as an `f64` (the unit of `x`), with `n` the degree; every root `x`
has `|x| < B` (the historical name is the Cauchy bound).

Derivation: let `M = max_{k<n} |c_k / c_n|`, `c_n != 0` and `p(x) = 0`. If `|x| <= 1` then `|x| <= 1 <= 1 + M`;
if `M = 0` then `p = c_n x^n`, the only root is 0, and `0 < 1`; if `M > 0` then `|x| <= 1 < 1 + M`. Let
`|x| > 1`. From `p(x) = 0`, `c_n x^n = -Σ_{k<n} c_k x^k`, so
`|x|^n <= Σ_{k<n} |c_k/c_n| |x|^k <= M Σ_{k<n} |x|^k = M (|x|^n - 1)/(|x| - 1) < M |x|^n/(|x| - 1)`.
Dividing by `|x|^n > 0` gives `1 < M/(|x| - 1)`, that is `|x| < 1 + M`.

Steps that the code does: `load_i64`, take the degree `d` (the leading zeros are dropped by `degree`), convert
`|c_d|` and each `|c_k|` to `f64` (`to_f64`, with the rounding of four 32 bit limbs), divide, take the
largest, add 1. The conversion and the division round, so the stored `f64` can differ from `B` by a few
units in the last place; the proof is for the exact `B`. `isolate_real_roots` uses a power of two above the
`f64` value.

## isolate_real_roots

Calculates isolating intervals, one for each distinct real root, in rising order. Each is `(lo, hi]`, or the
point `(x, x)` when the root is exactly at the dyadic end.

Derivation: let `B` be the smallest power of two above the `f64` `root_bound` (the code doubles `b` from 1
while `b <= bound`; a bound of `1e30` or more is `Overflow`). By `root_bound` all roots are in `(-B, B)`, so the
interval `(-B, B]` holds `k` = `count_real_roots` roots. The routine `run(lo, hi, s, k)` works on dyadic ends
`lo/2^s`, `hi/2^s` that hold `k` roots in `(lo, hi]`. For `k = 0` it stops. For `k = 1` it writes the
interval; when the square-free part is zero at `hi`, the interval is `(hi, hi)`. Otherwise it splits at
`mid = (lo + hi)/2` (in the integers at the scale `s + 1`), counts `left` roots in `(lo, mid]` with the
Sturm count (the derivation under `sturm_sequence`), and recurses with `left` for `(lo, mid]` and `k - left`
for `(mid, hi]`. These two halves partition `(lo, hi]`, so every root is in exactly one interval. The
recursion ends because distinct roots are a positive distance `delta` apart and a dyadic interval of width
below `delta` holds at most one. The order of the calls gives the rising order.

Range and errors: `intervals_out` must hold as many entries as roots (`InvalidInput` otherwise); a depth of
more than 100 halvings, or an `i128` product that does not fit (close roots of a high degree), is
`Overflow`. The ends are converted to `f64` by `to_f64(p)/2^s`, exact when `p` fits 53 bits.

## refine_real_roots

Calculates a root and a width for each interval by `brent` on the `f64` Horner value of the square-free part.

Derivation: for an interval `(lo, hi]` with one simple root of the square-free part `S`, `S` has opposite signs
at `lo` and `hi` (a simple root is a sign change, and there is no other root inside), so by the intermediate
value theorem a bracket exists for Brent's method (`docs/methods/brent.md`). The code does: check `roots_out` and `tolerance` (NaN or negative is
`InvalidInput`), take `S` by `sqfree`, convert it to `f64`, and set the options `xtol = tolerance`,
`rtol = 2 eps`, `max_iter = 200`. For each interval: `lo > hi` or NaN is `InvalidInput`; a point interval or a
zero at `hi` gives the root `hi` with width 0. A zero of the Horner value at `lo` (the root of the neighbour
interval) moves `lo` inward by halving: a zero at a midpoint is the root with width 0, and a midpoint with the
other sign is the new `lo`. Then `brent` runs. On `Tolerance` the result is the root and the final bracket
width. On `IterationLimit` the best point and its bracket width are reported (the `f64` Horner value cannot
go below that width). `NoSignChange` is `InvalidInput`. The result counts the intervals.

The `f64` Horner value has rounding error, so the root is the root of the rounded polynomial; the interval
from `isolate_real_roots` is exact, and the width reports what was reached.

## real_roots

Calculates the distinct real roots as pairs (root, width) in rising order.

Derivation: the result is `refine_real_roots` applied to the output of `isolate_real_roots` with the tolerance 0
(the relative tolerance `2 eps` applies); the correctness is the sum of the derivations of the two functions.
The code writes the intervals to a stack array of 30, checks that `roots_out` holds the number of roots
(`InvalidInput` otherwise) and refines them.
