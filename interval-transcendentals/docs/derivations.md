# Pad derivations: why every enclosure is conservative

Every bound this crate emits is `(libm or IEEE op) ± k neighbor steps`.
This note proves the `k`s. Notation: `RN(t)` = round-to-nearest of real
`t`; `next_down/next_up` = adjacent representables; `ulp(t)` = gap between
the two representables straddling `t` (for `t` beyond `MAX`, the gap of
`MAX`).

## §1 Rounding lemmas

**Lemma P0 (TwoSum is exact, with no underflow proviso).** For finite
doubles `a`, `b` with `s = RN(a + b)` finite, the rounding error
`e = (a + b) − s` is **itself exactly representable**, and Knuth's
six-operation TwoSum computes it exactly:
`bp = s − a; ap = s − bp; e = (a − ap) + (b − bp)`.
*Proof sketch (Knuth, *TAOCP* vol. 2 §4.2.2 Thm. B; Shewchuk 1997 Thm.
7).* `s` lies in the same binade as the larger operand or one above, so
`e` has magnitude `<= ulp(s)/2` and its trailing bits are a suffix of
the exact sum's bits, which the exponent range of binary64 accommodates
— **including when `a`, `b` or `e` are subnormal**, because addition on
the subnormal grid is exact (the grid is uniform and closed under
differences). The six operations are each exact by the same argument
applied to Sterbenz-representable differences. ∎

Consequences used by the code:
- the sign of `round.rs::two_sum_err` says *exactly* which way `a + b`
  was rounded (Lemma P4);
- **there is no validity floor for the addition witness.** This is the
  contrast with 2Prod (§3), whose residual can itself underflow below
  `2^-960` and make the witness LIE — which is why the multiplication,
  division and sqrt witnesses are magnitude-gated and addition's is not,
  and why `tests/review_fuzz_exact.rs` fuzzes those three and not
  `+ −`. Non-finite `s` yields a NaN error term, which compares
  neither way to `0.0` and therefore takes the padded path.

**Lemma P1 (1 step covers correct rounding).** If `c = RN(t)` then
`next_down(c) <= t <= next_up(c)`.
*Proof.* Suppose `next_down(c) > t`. Then `next_down(c)` is representable
and strictly between `t` and `c`, so `|next_down(c) − t| < |c − t|`,
contradicting `c` nearest. Symmetric for `next_up`. Overflow: `c = +inf`
implies `t > MAX` (RN overflows only beyond the midpoint above `MAX`), and
`next_down(+inf) = MAX <= t`. Underflow/subnormals need no special case:
RN onto the subnormal grid is still nearest-point. ∎

Applies to: `× ÷ sqrt fma`, and to `+ −` where Lemma P4 steps (IEEE 754
correctly rounded), hence every padded endpoint in `round.rs` and `sqrt`.

**Lemma P4 (a sum's bounds are the sum rounded down and up).** With
`s = RN(a + b)` and `e = (a + b) − s` (Lemma P0), `add_lo` is `s` where
`e >= 0` and `next_down(s)` where not, and `add_hi` is `s` where `e <= 0`
and `next_up(s)` where not. These are `RD(a + b)` and `RU(a + b)`.
*Proof (lower side; upper is mirrored).* `e >= 0` says `s <= a + b`, and
no representable lies strictly between them, or it would be nearer, so `s`
is the greatest one not over the sum. `e < 0` says `a + b < s`, and
`next_down(s) <= a + b` by Lemma P1, so `next_down(s)` is. Where finite `a`
and `b` have an infinite `s`, `e` is NaN, which is neither, and both sides
step: `next_down(+inf) = MAX` is `RD` of a sum past `MAX`, and
`next_up(+inf) = +inf` is its `RU`. An infinite operand is a lower bound's
`-inf` or an upper one's `+inf`, which its own side's step keeps. ∎

**Lemma P5 (a sum is isotone).** If `[a] ⊆ [b]` then `[a] + [t] ⊆ [b] +
[t]`, and so for a difference on either side.
*Proof.* `RD` and `RU` are monotone, and by Lemma P4 the sum's ends are
`RD` and `RU` of the ends' sums, which are ordered as the ends are. ∎

A step at every inexact sum encloses and is not isotone, one box's end
sum being exact and the other's not: `0 + τ` was `τ`, and `6e-17 + τ`,
which rounds to `τ` too, was `next_down(τ)`, outside the shift of a box
that held it. **Products, quotients and roots do step at every inexact
one**, and promise only to enclose: neither lemma is claimed of them.

**Lemma P2 (2k steps cover a k-ulp error).** For `k <= 2^50`: if
`|c − t| <= k·ulp(t)`, then `step_down(c, 2k) <= t <= step_up(c, 2k)`.
*Proof (lower side; upper is mirrored).* If `c <= t`, stepping down only
helps. So assume `t < c`. It suffices that **at most `2k` representables
lie strictly between `t` and `c`**: then `2k` steps down from `c` land
at or below the largest representable `<= t`.

`[t, c]` cannot cross 0: that would need `t < 0 <= c`, hence
`|c − t| > |t| >= 2^52·ulp(t) > k·ulp(t)` for normal `t` (for subnormal
`t`, `ulp(t)` is already the minimum positive gap and every gap in
`[t, c]` is `>= ulp(t)`; the count below then even gives `k`).
So `t` and `c` share a sign. Since `|c − t| <= k·2^−51·|t|`, every point
of `[t, c]` has magnitude `>= |t|·(1 − k·2^−51) >= |t|/2`, i.e. the
segment reaches at most ONE binade below `t`'s: **every gap inside
`[t, c]` is `>= ulp(t)/2`**. If `2k + 1` or more representables sat
strictly between `t` and `c`, the `>= 2k + 1` gaps separating `t` from
`c` would sum to `> 2k·(ulp(t)/2) = k·ulp(t)` — contradiction. ∎

The factor 2 is not paranoia — it is exactly the binade-boundary case
(gaps halve one binade toward zero), and a 1-ulp error straddling a
boundary genuinely needs 2 steps. The libm pads in §2 rest on the
sharper P3 below, which counts in the metric libm's CI measures.

**Lemma P3 (bit-distance from a correctly rounded reference).** Let
`expected = RN(t)` and let the returned value `c` satisfy
`bitdist(c, expected) <= k`, where `bitdist(x, y) =
|(bits(x) as i64) − (bits(y) as i64)|` (libm-test's metric). Within
each sign class this encoding is a unit-step isometry: one
`next_up`/`next_down` step changes the encoded integer by exactly 1
(subnormals and binade boundaries included), order-preserving on
positives and order-REVERSING on negatives — either way, absolute
encoded distance = neighbor-step count. Then
`step_down(c, k + 1) <= t <= step_up(c, k + 1)`.
*Proof.* For small `k` the hypothesis forces `c` and `expected` to
share a sign bit: opposite-sign bit patterns differ by ≥ 2^63 under the
signed encoding (e.g. `+0.0 ↦ 0`, `−0.0 ↦ i64::MIN`), so a passing
small bound implies same sign, where `bitdist` counts neighbor steps
exactly. Hence `c` is within `k` neighbor steps of
`expected` in the total order: `step_down(c, k) <= expected <=
step_up(c, k)`. Lemma P1 gives `next_down(expected) <= t <=
next_up(expected)`. Composing (both `next_down` and `next_up` are
monotone): `step_down(c, k + 1) = next_down(step_down(c, k)) <=
next_down(expected) <= t`, mirrored above. Infinities: a finite/
infinite mismatch is rejected by the CI harness outright, and if both
are `+inf` the lower chain still holds through `next_down(+inf) = MAX
<= t` (P1's overflow case). ∎

Note what P3 buys over the P2 route: no ulp-unit conversion is needed
at all, because the CI metric already counts representables — the
binade factor 2 never enters.

## §2 libm accuracy assumption (per function)

Rust `libm` 0.2.16 is the musl-derived pure-Rust port. Source facts,
verified at tag `libm-v0.2.16` (rust-lang/compiler-builtins), which the
pads rest on:

1. **The CI metric is integer bit-distance, not an ulp quotient**:
   `libm-test/src/test_traits.rs` computes
   `act_bits.checked_sub(exp_bits).unwrap().abs()` on the sign-extended
   bit patterns — exactly `bitdist` of Lemma P3.
2. **The reference is the correctly rounded value**: the MPFR oracle
   runs at 53-bit precision, `Round::Nearest`, with
   `subnormalize_ieee_round` (`libm-test/src/mpfloat.rs`) — a single
   rounding, so `expected = RN(t)` exactly (no double-rounding gap).
3. **Per-function allowed distance** (`libm-test/src/precision.rs`):
   `sin cos tan asin acos atan` ⇒ **1**; **`atan2` ⇒ 2**. (Musl provenance; trig uses full Payne–Hanek
   argument reduction, so the bound is enforced across the sampled
   sweeps at all magnitudes, huge arguments included.)

Assumption A (the one non-derived ingredient, stated plainly): the
shipped binaries meet their CI distance bounds on ALL inputs, not just
the CI's sampled ones. This is trust in musl's documented accuracy +
libm's enforcement, hedged by this crate's own differential sweeps
(millions of cases incl. subnormal/huge windows; one violation fails
the build).

The proof is then Lemma P3, per function:

| function | CI bitdist k | steps needed (k+1) | PAD_ULPS | margin |
|---|---|---|---|---|
| sin, cos, tan | 1 | 2 | 4 | 2 |
| asin, acos, atan | 1 | 2 | 4 | 2 |
| atan2 | **2** | **3** | 4 | **1** |

`PAD_ULPS = 4` therefore covers every inventoried transcendental, with
margin 2 everywhere except atan2 (margin 1 — adequate, but any future
function added with a CI bound above 3 must raise its own pad).

Typical real-world libm error is < 0.7 ulp, so the 4-step pads are
~5× looser than observed reality — the price of "proven, not
measured" (≈ 9·10^−16 relative on O(1) values; three orders below the
kernel's tolerance scales).

## §3 sqrt exactness witness

`f64::sqrt` is IEEE-correctly-rounded: 1 step (Lemma P1), except when
`s = sqrt(a)` is *provably exact*, witnessed by `fma(s, s, −a) == 0` —
valid because the rounding error of a product is exactly representable
when the product does not underflow (2Prod validity condition,
Ogita–Rump–Oishi, *Accurate Sum and Dot Product*, SIAM J. Sci. Comput.
2005; floor ≈ `2^−969` for binary64). We gate BOTH the sqrt witness and
`round.rs::mul_exact` at `2^−960` — nine spare binades over the
literature floor — so the residual can never be flushed to an
untruthful zero. Below the gate: always pad, with one exception. An
upper endpoint of exactly zero (`sqrt_hi(0) = 0`) is exact by
inspection: `√0 = 0`, and no witness is needed. This is the same
argument as the zero-factor corner of `mul_lo`/`mul_hi`. The lower end
needs no exception, because its pad is clamped at zero.

**The gate is on magnitude, not on `is_normal()`.** `is_normal()` of the
ROUNDED product is not the 2Prod validity condition: a barely-normal
product of a subnormal factor can have a residual that underflows, so
the witness returns "exact" for an inexact product and the unpadded
corner falls outside the true hull.

## §4 Extremum / pole localization (trig) and atan2 corners

Grid test (`consts.rs`): "might `{c + k·p}` meet `[a, b]`?" is decided by
whether the OUTWARD-rounded interval `K = ([a,b] − C)/P` contains an
integer, with `C ⊇ c`, `P ⊇ p` one-ulp enclosures. Outward rounding only
widens `K`; a wider `K` can only turn "no integer" into "integer", so
`false` is a PROOF of absence and `true` is merely "possibly". Most
ranges get that answer without `K`, off two plain quotients proved to
give the same bit (below). Uses:

- `sin`: maxima exactly on `π/2 + 2πk`, minima on `−π/2 + 2πk`; interior
  extrema of `sin` on `[a,b]` occur only at those grid points, so if the
  min-grid is provably absent, `inf sin = min(sin a, sin b)` (padded),
  and a possible max-grid hit pins `sup <= 1` with the exactly
  representable `1.0`. Clipping to `[-1, 1]` is sound (true image is a
  subset) and makes extremum bounds exact. `cos`: same with grids `2πk`
  and `π + 2πk`.
- `tan`: poles exactly on `π/2 + πk`; provable absence makes `[a,b]` a
  subset of one open monotone branch (endpoint values bound the image);
  possible presence returns the whole line with `Trv` (1788 permits any
  decoration weaker than the tightest correct one — over-poisoning is
  sound, and it is the documented huge-argument refusal).
- `atan2` corner sufficiency (case 3 of `invtrig.rs`): on a box avoiding
  the origin and not meeting the open negative-x ray from both y-signs,
  atan2 is continuous and every box edge is monotone (horizontal edges:
  monotone in `x` for fixed `y ≠ 0`, constant `π` on a `y = 0` edge with
  `x < 0`; vertical edges: monotone in `y` on each side), and the
  gradient never vanishes — so extrema lie at corners. Zero `y`
  endpoints are normalized to `+0.0` before corner evaluation because
  the real number 0 against `x < 0` must evaluate on the `+π` branch
  (the `−0.0` corner would UNSOUNDLY miss `π`; regression-tested).
  IEEE atan2 infinity conventions supply correct one-sided limits for
  unbounded boxes; double-infinite corners (`±π/4`-type values) lie
  between the single-infinite limits and cannot shrink the hull.

**Two plain quotients (`grid_by_quotients`).** For a finite range
`[lo, hi]` and `C = [c.lo, c.hi]`, `P = [p.lo, p.hi]`, let
`a = (lo − c.lo) / p.lo` and `b = (hi − c.lo) / p.lo` be computed in
`f64`. They are used only where `|a|, |b| < 2^16` and each stands `2^-30`
or more from every integer; every other range takes the division. Then
"`K` contains an integer" is `⌊b⌋ > ⌊a⌋`.
*Proof.* Let `u = 2^-53`. The grids have `|C| < 4`, `P > 3`, and `C` and
`P` each a point or one ulp wide.

1. *`|K.lo − a| < 2^-33`.* Let `t = lo − c.lo` exactly; `a` is two
   roundings of `t / p.lo`, so within `2.1u·|t / p.lo|` of it, and
   `|t / p.lo| < 2^16·(1 + 3u)`. `K.lo` is the least of the quotients of
   the numerator's low end `lo − c.hi` by `p.lo` and `p.hi`. An outward
   operation is one rounding and at most one step out (P1), `3u`
   relative; there are two. `p.hi` for `p.lo` moves a quotient by under
   `2u` relative, and `c.hi` for `c.lo` by at most `ulp(c) / 3 < 2u`
   absolute. In all, under `10.2u·2^16 + 2u < 2^-33`. A result below the
   normal range is off by up to `1.5·2^-1074` where the relative bounds
   do not hold, which the slack covers.
2. *`|K.hi − b| < 2^-33`*, by the same count less one term: `K.hi`'s
   numerator is `hi − c.lo`, the offset `b` itself uses.
3. *The floors settle it.* `2^-30` is eight times that gap, so no integer
   lies between `a` and `K.lo`, or between `b` and `K.hi`; hence
   `⌈K.lo⌉ = ⌊a⌋ + 1` and `⌊K.hi⌋ = ⌊b⌋`, and `⌊K.hi⌋ ≥ ⌈K.lo⌉` is
   `⌊b⌋ > ⌊a⌋`. The test for "`2^-30` from an integer" takes `a − ⌊a⌋`
   with one more rounding, of at most `u`, which the eightfold gap also
   holds. A zero numerator, whose quotient may step out to `−2^-1074`,
   has `a` within `2^-33` of the integer `0` and is never used. ∎

The width of the range does not enter: one of many periods has `⌊b⌋` far
past `⌊a⌋`. The magnitude does, through `2^16`: at `2^40` periods the
gap would be about `2^-9`, far past the clearance.

## §5 powi

Directed binary exponentiation: products of same-sign directed bounds,
each padded by Lemma P1 (or exact via the §3 witness), stay directed
bounds inductively; underflow saturates the lower bound at `0` (sound:
true powers of nonnegative reals are `>= 0`), overflow saturates the
upper bound at `+inf`. Even powers of zero-straddling intervals return
lower bound EXACTLY `0.0` (the infimum is attained at `0 ∈ x`) — the
tight-square contract that keeps `sqrt(x² + …)` from seeing spurious
negatives. Negative exponents are
the reciprocal of the positive power; division supplies pole semantics
(`Trv`, unbounded) when the base encloses 0.

## §6 Constants

`f64::consts::PI/TAU/FRAC_PI_2` are each the round-to-nearest of the
true constant and are known to land BELOW it (the 54th bit of π's binary
expansion is 1, and scaling by 2 is exact), so `[const, next_up(const)]`
encloses. The harness cross-checks against inari's constants at startup
of the certification suite.
