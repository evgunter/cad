//! **The certified real roots of a depressed monic quartic**: the sign
//! ladder [`depressed_quartic_roots`] (the half-angle ladder,
//! [`crate::half_angle`], is one caller), the cancellation-free
//! [`quadratic_roots`] its factors (and every quadratic arm) are solved by,
//! and the `sqrt`-chain cube root its Ferrari resolvent is built on.

pub use crate::rows::QuarticRows;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Sign};

use crate::roots::{RootRefusal, Roots, Unsettled};

/// **The two roots of `a·t² + 2b·t + c`**, `[(−b − √disc)/a,
/// (−b + √disc)/a]` with `disc = b² − a·c` decided positive and `a`
/// decided nonzero by the caller, each spelled so that no sum in it
/// cancels.
///
/// Of the two numerators `−b ∓ √disc`, one adds magnitudes and the
/// other cancels when `a·c` is small beside `b²`; divided by a lead `a`
/// that is only decided nonzero, the cancelled one is wrong by
/// `≈ ulp·|b|/a`, far above the band on a line all but parallel to a
/// wall's axis. Since `(−b − √disc)(−b + √disc) = a·c`, that root is
/// also `c` over the other numerator, which adds magnitudes, and that is
/// the spelling taken for it. Which numerator adds magnitudes is the
/// sign of `b`, read by [`geom_core::Real::select_le_zero`] as a value
/// selection, not a decision, and each arm reads `b` clamped to its own
/// side of zero (`min(b, 0)` where `b ≤ 0` is read, `max(b, 0)` where
/// `b > 0` is), so each divisor is at least `√disc` in magnitude
/// wherever its arm is read.
///
/// - `f64`: the arm `b`'s sign picks, and `b` is its own clamp there, so
///   each root is the plain spelling's bits.
/// - `Interval`: where `b` is decided, that arm over the whole box;
///   where it straddles zero, the hull of the two arms, each over its
///   own half of `b`. With `disc`'s enclosure positive, each divisor is
///   bounded away from zero by `√disc`'s lower end, so both roots are
///   finite wherever the inputs are, and each is an enclosure of its root
///   over the box. Where `disc`'s enclosure reaches zero, the divisor of
///   the arm `c` is read over can contain zero and that root is the
///   whole line. The reading is no wider than the plain spelling's where
///   that is bounded; against the members' own spread it is as wide as
///   `disc`, an independent input, makes it (up to 58 times where `b`
///   touches zero).
/// - `Dual<T>`: the value channel is the scalar's; the tangent follows
///   `b`'s at a tie (`min` and `max` keep `self`).
/// - `Sym<T>`: the value channel is `T`'s, the same arms recorded. A
///   caller whose `disc` the symbolic tier decides positive over a value
///   channel that straddles zero gets `Interval`'s reading of that
///   straddling `disc`: possibly a whole-line root. The wall's and the
///   sphere's discriminant rung never answered so over the tour's first
///   drive (every straddling reading there ended undecided).
pub fn quadratic_roots<T: Decide>(a: T, b: T, c: T, disc: T) -> [T; 2] {
    let root = disc.max(T::zero()).sqrt();
    let (b_le, b_gt) = (b.min(T::zero()), b.max(T::zero()));
    // `√disc − b` adds magnitudes for `b ≤ 0`, `−b − √disc` for `b > 0`.
    let (plus, minus) = (root - b_le, T::zero() - b_gt - root);
    [
        b.select_le_zero(c / plus, minus / a),
        b.select_le_zero(plus / a, c / minus),
    ]
}

/// What [`depressed_quartic_roots`] answers: a certified count of zero,
/// or a certified count (2 or 4) and that many roots, unordered, in the
/// `y` variable. A monic quartic is never a zero constant, so it has no
/// [`Roots::On`] arm.
pub type QuarticRoots<T> = Roots<T, 4>;

/// A real cube root, built from `sqrt` alone — and a TRUNCATED one, with
/// the truncation covered by a magnitude argument rather than by
/// containment.
///
/// The scalar trait has no `cbrt`, and this arm needs one for exactly
/// one branch (below). Rather than reach for an iteration the `Interval`
/// scalar cannot follow — a Newton step seeded from a float returns a
/// tight interval that need not contain the answer — take the identity
/// `1/3 = Σ_{k≥1} 4^{-k}`: `x^{1/3} = Π_{k≥1} x^{4^{-k}}`, and each
/// factor is two more square roots of the last one.
///
/// # What the enclosure covers, and what it does not
///
/// Truncating at `n` terms computes `x^{(1−4^{-n})/3}`. The
/// construction is a FIXED composition of `sqrt` — monotone, total —
/// so the interval instantiation encloses **that** power by composition
/// of containments. It does not enclose `x^{1/3}`: the gap between the
/// two is a systematic BIAS, identical on every run, and no interval
/// arithmetic will widen to cover it.
///
/// So the gap is bounded by magnitude instead. At `n = 27` the exponent
/// is short of a third by `4^{-27}/3 ≈ 1.8e-17`, and the relative gap is
/// `|x^{-4^{-27}/3} − 1| ≈ 1.8e-17·|ln x|`. The resolvent's argument is
/// a length⁶, so `|ln x| ≤ 83` even at the extreme `x = 1e36` a
/// kilometre-scale torus could reach — a relative gap under `1.5e-15`,
/// which `cbrt_rows::the_truncation_is_a_bias_not_a_containment`
/// reports directly (a printed census, not a gate: the bound above is
/// held by `cbrt_rows::the_chain_tracks_the_true_cube_root`). Against the ε-scale margins every
/// decision here is metered at, that is fifteen orders of headroom at
/// the coarsest shipped row and six at the finest.
///
/// **And the certified COUNT never touches this function.** The count is
/// read off `Δ`, `p` and `D` — sign algebra on the coefficients, read
/// exactly —
/// before any root is constructed, so the truncation can perturb a root
/// VALUE and can never move the count the arm answers on. What a
/// perturbed root value can do is shift a hit by that relative gap,
/// which the trim and incidence predicates then decide with their own
/// margins.
fn cbrt<T: geom_core::Real>(x: T) -> T {
    let mut u = x.abs();
    let mut acc = T::one();
    for _ in 0..27 {
        u = u.sqrt().sqrt();
        acc = acc * u;
    }
    acc.copysign(x)
}

/// The LARGEST real root of `z³ + c2·z² + c1·z + c0`, given whether the
/// cubic has three real roots.
///
/// Which branch to take is not decided here: the caller has already
/// decided the QUARTIC's discriminant, and the Ferrari resolvent shares
/// it, so `three_real` is that sign rather than a second decision on the
/// same quantity.
///
/// * three real roots — Viète's trigonometric form, whose `−P/3` is
///   positive exactly when three real roots exist, so the square root is
///   real by the branch's own premise, and whose `k = 0` member is the
///   largest. The caller reaches it only with four real quartic roots,
///   where the resolvent's roots are squares of real sums, so none is
///   negative and the largest is at least a third of their sum `−c2`:
///   removing the shift `c2/3` then adds magnitudes rather than
///   cancelling them;
/// * one real root — Cardano's, on [`cbrt`], assembled so that no
///   cancellation reaches the root's RELATIVE accuracy (below).
///
/// # The one-real-root branch keeps the root's relative accuracy
///
/// With `x³ + P x + Q` the depressed cubic and `s = c2/3` its shift, the
/// real root is `z = x − s` with `x = a + b`, where `a³`, `b³` are
/// Cardano's two radicands `−Q/2 ± √(Q²/4 + P³/27)` and `ab = −P/3`. Two
/// subtractions in that form can lose every digit, and the resolvent
/// reaches both:
///
/// * **Inside a radicand.** One of the two cancels whenever `P³/27` is
///   small beside `Q²/4`. Only `|Q|/2 + √(…)`, whose terms are both
///   non-negative, goes through [`cbrt`], as `A`; its partner's
///   magnitude comes from `|ab| = |P|/3`, as `B = P/(3A)`, and
///   `x = −sgn Q·(A − B)`.
/// * **Against the shift.** When the real root is small beside the other
///   two, `x` and `s` agree in their leading digits and `x − s` keeps
///   only their rounding. That is the resolvent of every ray whose odd
///   coefficient `q̂` is small but decided nonzero (a ray all but
///   perpendicular to the axis, or passing near the midplane): its real
///   root is `≈ q̂²/c1`, and `x − s` would multiply the relative error of
///   `x` by `|s|/z` — a factor the [`cbrt`] magnitude argument does not
///   cover.
///
/// # Where `Q`'s sign goes, and why its zero is harmless
///
/// `Q = 0` is not a degenerate pose: it is a codimension-one surface of
/// GENERIC rays (there the real root is simply `z = −s`), and at the
/// `Interval` scalar its neighbourhood is where an enclosure of `Q`
/// straddles zero and `copysign` answers with the hull of both signs.
/// So the sign is transferred only onto `A − B`, which VANISHES at
/// `Q = 0` — there `A³ = √(P³/27)`, so `A = √(P/3) = B` — making
/// `x = (A − B)·sgn(−Q)` continuous across the surface, and its
/// straddling enclosure `[−|A − B|, |A − B|]` as narrow as `x` itself
/// (`≈ |Q|/P`). The textbook stable form transfers it onto `√(…)`
/// instead, which does not vanish there: the radicand straddles zero,
/// `P/(3A)` becomes the whole line, and the arm escalates a ray it has
/// every digit for (`r1_the_q_zero_surface_certifies_on_both_sides`). The
/// quadratic arms escape the same hazard by selecting, per root, between
/// two spellings of that one root ([`quadratic_roots`]).
///
/// `A − B` itself cancels when `x` is small beside `A`, which costs an
/// ABSOLUTE error `≈ ulp·A`, and only for `P > 0`: for `P < 0`, `B < 0`
/// and `A − B` is a sum of magnitudes. Where `x − s` carries weight
/// below (`|z| ≥ |w|`), that absolute error is a relative one of the
/// root: `B > 0` makes `|w|² ≥ ¾(A + B)² ≥ ¾A²`, so `|z| ≥ (√3/2)·A`.
///
/// # The shift, by a fraction rather than a blend
///
/// The product of the three roots is `−c0`, and the complex pair `w, w̄`
/// has `|w|² = (x/2 + s)² + ¾(A + B)²` — a sum of squares, whose
/// `x/2 + s` cancels only when the real root is LARGE (`z ≈ −3s`). So
/// `−c0/|w|²` is accurate exactly where `d = x − s` is not, and
/// `z + 2·Re w = −3s` makes at least one of `|z|`, `|w|` as large as
/// `|s|`. The two are weighted by `τ = d²/(d² + |w|²)`, small precisely
/// when `z` is, and since `(−c0/|w|²)·|w|² = −c0`,
///
/// ```text
/// τ·d + (1 − τ)·(−c0/|w|²) = (d³ − c0) / (d² + |w|²)
/// ```
///
/// which takes the well-conditioned form without branching on a value
/// (this scalar cannot) and without an interval weight: spelled as a
/// blend, `τ`'s enclosure is as wide as `d`'s relative width even at
/// `τ ≈ 1`, and multiplies `|z|` twice. The denominator is positive,
/// `|w|² ≥ ¾(A + B)²`.
///
/// # What the `Interval` instantiation encloses
///
/// Not the root. Every step after [`cbrt`] is a fixed composition, so
/// the enclosure holds the value this function takes with `cbrt`'s
/// truncated power `x^{(1−4^{-27})/3}` in place of the cube root — a
/// bias of relative size `δ ≤ 1.5e-15` in `A` (`cbrt`'s own doc) that no
/// interval widens to cover. The construction's job is that `δ` reaches
/// `z` as a RELATIVE error of its own order rather than multiplied by
/// `|s|/z`: through `d` it moves `x` by `δ·(A + B)`, which the weight
/// `d²/(d² + |w|²)` scales to at most `δ·|z|/√3`; through `|w|²` it
/// moves a sum of squares by `≤ 2δ` relative. That is what
/// `r1_the_near_perpendicular_ray_keeps_its_roots` checks against the
/// pose's exact roots — a biased enclosure that missed them would fail
/// it — and at 1e-15 against the 1e-9 width that row allows, the bias is
/// not what an enclosure's width is made of.
///
/// # `P = Q = 0`
///
/// There the radicand `|Q|/2 + √(…)` is exactly zero, `A = 0`, and
/// `B = P/(3A)` is `0/0`: the f64 result is NaN. It is not reached: the
/// cubic then has a TRIPLE root, i.e. a zero discriminant, which this
/// branch's caller has decided definitely negative. And if a rounding
/// ever did produce it, the NaN is loud where it lands: the caller's
/// `line_quadric_torus_split_lead` reads a NaN margin as `Invalid` and
/// escalates, rather than returning a plausible root.
fn cubic_largest_real_root<T: geom_core::Real>(c2: T, c1: T, c0: T, three_real: bool) -> T {
    let three = T::from_f64(3.0);
    let two = T::from_f64(2.0);
    let shift = c2 / three;
    let p = c1 - c2.powi(2) / three;
    let q = c2.powi(3) * two / T::from_f64(27.0) - c2 * c1 / three + c0;
    if three_real {
        let scale = (T::zero() - p / three).max(T::zero()).sqrt();
        let arg = (three * q) / (two * p) * (T::zero() - three / p).max(T::zero()).sqrt();
        // The argument is a cosine by construction; clamping is the
        // rounding guard, not a decision (an out-of-range value here
        // would be a rounding artefact of the branch's own premise).
        let arg = arg.max(T::zero() - T::one()).min(T::one());
        return two * scale * (arg.acos() / three).cos() - shift;
    }
    let inner = (q.powi(2) / T::from_f64(4.0) + p.powi(3) / T::from_f64(27.0))
        .max(T::zero())
        .sqrt();
    // Both terms non-negative: the sum does not cancel, and needs no sign.
    let big_a = cbrt(q.abs() / two + inner);
    let big_b = p / (three * big_a);
    // `A − B` vanishes at `Q = 0`, so its sign transfer is continuous
    // there (the doc above).
    let x = (big_a - big_b).copysign(T::zero() - q);
    let d = x - shift;
    let pair = (x / two + shift).powi(2) + T::from_f64(0.75) * (big_a + big_b).powi(2);
    (d.powi(3) - c0) / (d.powi(2) + pair)
}

/// **The certified real roots of the depressed monic quartic**
/// `y⁴ + p y² + q̂ y + s`: the count read off sign algebra (`Δ`,
/// then `p` and `D = 64s − 16p²` on the positive branch), the
/// biquadratic arm when `q̂` is in band, Ferrari's factorization
/// otherwise, and the constructed count checked against the certified
/// one.
///
/// `y` is a LENGTH and `lever` the length scale its roots spread over:
/// every margin is metered as `coefficient / lever^k` so that it is a
/// length (`Δ` over `lever¹¹`, `p` over `lever`, `D` over `lever³`,
/// `q̂` over `lever²`, the factors' discriminants over `lever`), which
/// is what makes the ladder's band a statement in metres. The roots
/// come back unordered in `ts[..count]`, in the `y` variable.
///
/// # The certified count, and what it costs
///
/// The count is read off sign algebra, never off the roots: with
/// `Δ` the quartic's discriminant,
///
/// * `Δ` Negative ⇒ exactly **2** real roots;
/// * `Δ` Positive ⇒ **4** real when `p` and `D` are both Negative, and
///   **0** otherwise;
/// * `Δ` Zero, or a Zero on `p`/`D` inside the positive branch ⇒ the
///   count is NOT certain, and the ladder answers only on a certain one.
///
/// `Δ` is metered over `lever¹¹` because for a monic quartic
/// `Δ = Π_{i<j}(y_i − y_j)²`: two roots a distance `δ` apart, with the
/// rest spread over the lever, put `Δ ≈ δ²·lever¹⁰` and the margin at
/// `δ²/lever`. **So the ladder refuses over a BAND around a repeated
/// root, not at one**, and the band is as wide as `√(K·ε·lever)` in root
/// separation.
///
/// **`Δ` and `D` are read to their own digits**
/// ([`geom_core::Real::quartic_sign_algebra`]): near a repeated root
/// `Δ`'s terms are orders larger than it, and on a kilometre-scale lever
/// the plain formula's rounding alone is past the band, so a sign read
/// off it would be the rounding's. Read exactly, the count a definite
/// sign certifies is the coefficients' own; where their digits do not
/// fit an exact expansion `Δ` is poison and rung 1 escalates. What the
/// coefficients'
/// formation lost is the caller's
/// (`work/inside/line-torus-coefficients-lose-a-shallow-crossing-to-their-formation.md`).
///
/// # The ladder, rung by rung
///
/// The leading coefficient is the literal `1`: the degree cannot drop,
/// and nothing here divides by a lead. What a degenerate quartic
/// degrades is its ROOT STRUCTURE, and each rung of that is typed, by
/// its row in [`QuarticRows`]:
///
/// 1. **`disc` Zero**: the quartic has a repeated real root.
///    [`Unsettled::Tangency`].
/// 2. **`odd` Zero**: `q̂` is in band and the quartic is BIQUADRATIC.
///    Not a degeneracy but a different closed form: `y²` solves a
///    quadratic and the roots come out of two square roots, which is also
///    the only form the resolvent below cannot be used for (its `α = √z`
///    would be zero and `q̂/α` poison).
///    **This arm has a band, and it costs root accuracy rather than a
///    count.** It is taken whenever `q̂/lever²` is in band, i.e. for a
///    `q̂` that is small rather than zero, and it then solves the quartic
///    with `q̂` SET to zero: the nearby quartic, not the posed one. The
///    root error that buys is first order in the dropped term,
///    `≈ q̂/lever²`, so it is bounded by the band itself. The count is
///    unaffected: it was certified from `Δ` before this branch was
///    chosen.
/// 3. **`split_lead` non-Positive**: the resolvent's largest real root
///    is not positive, which contradicts its own constant term `−q̂² < 0`
///    on the branch that computed it. [`Unsettled::Resolvent`]. It is
///    NOT only a rounding-scale contradiction: a `q̂` small enough that
///    the root `≈ q̂²/c1` falls inside the band, but large enough to clear
///    rung 2, reaches it too, a legitimate root refused on its size
///    (`work/inside/torus-split-lead-escalates-a-legitimately-small-resolvent-root.md`).
/// 4. **`split` Zero**: one of the two quadratic factors has a zero
///    discriminant, i.e. a double root, which contradicts the definite
///    discriminant of rung 1. [`Unsettled::Tangency`].
/// 5. **[`Unsettled::CountDisagrees`]**: the roots CONSTRUCTED
///    disagree in number with the count CERTIFIED by rung 1. The count
///    is the coefficients' own wherever their digits fit an exact
///    expansion (elsewhere `Δ` is poison and rung 1 escalates); the
///    construction rounds again (the resolvent's root, the factors'
///    coefficients and discriminants), so this is the one place the two
///    are made to agree.
///
/// # Errors
///
/// [`RootRefusal::Escalated`], an in-band classifying sign, and
/// [`RootRefusal::Unsettled`], the rungs above that certify no count:
/// each is a reading legal input reaches.
#[allow(clippy::too_many_lines)] // one closed form and its ladder
pub fn depressed_quartic_roots<T: Decide>(
    p: T,
    q_hat: T,
    s: T,
    lever: T,
    rows: &QuarticRows,
    band: Band,
) -> Result<QuarticRoots<T>, RootRefusal> {
    let two = T::from_f64(2.0);
    let four = T::from_f64(4.0);
    let [disc, depth] = T::quartic_sign_algebra(p, q_hat, s);
    // `p² − 4s` is `−D/16` and cancels as `D` does, so it is read from
    // `D`: the biquadratic arm's split and the resolvent's linear term.
    let p2_less_4s = T::zero() - depth / T::from_f64(16.0);
    let disc_sign = decide(rows.disc(), Margin::over_lever(disc, lever.powi(11)), band)?;
    let count = match disc_sign {
        Sign::Negative => 2usize,
        Sign::Zero => return Err(Unsettled::Tangency.into()),
        Sign::Positive => {
            let shape = decide(rows.shape(), Margin::over_lever(p, lever), band)?;
            let depth_sign = decide(rows.depth(), Margin::over_lever(depth, lever.powi(3)), band)?;
            match (shape, depth_sign) {
                (Sign::Negative, Sign::Negative) => 4,
                (Sign::Positive, _) | (_, Sign::Positive) => 0,
                // One of the two is on its own zero while the other does
                // not settle the question: the count is not certain.
                _ => return Err(Unsettled::Tangency.into()),
            }
        }
    };
    if count == 0 {
        return Ok(Roots::Miss);
    }
    // The two quadratic factors of the depressed quartic, as
    // `(y² + α y + β)(y² − α y + γ)`. The biquadratic arm is the
    // `α = 0` one and is taken on its own closed form.
    let (f0, f1) =
        if decide(rows.odd(), Margin::over_lever(q_hat, lever.powi(2)), band)? == Sign::Zero {
            // `y⁴ + p y² + s`: with `α = 0` the factorization's own
            // relations collapse to `β + γ = p` and `βγ = s`, so the two
            // factors are `y² + β` and `y² + γ` with `β`, `γ` the roots of
            // `X² − pX + s`. Those are the NEGATIVES of the roots of the
            // quadratic in `y²`, which is the sign this arm is easy to get
            // backwards and which no in-band case would have caught.
            let inner = p2_less_4s;
            let split = Margin::over_lever(inner, lever.powi(3));
            match decide(rows.split(), split, band)? {
                Sign::Positive => {}
                // A repeated `y²`, or none at all with a count that says
                // otherwise: neither is a certified pair of factors.
                Sign::Zero | Sign::Negative => return Err(Unsettled::Tangency.into()),
            }
            let [lo, hi] = quadratic_roots(T::one(), T::zero() - p / two, s, inner / four);
            ((T::zero(), hi), (T::zero(), lo))
        } else {
            // Ferrari: `z = α²` is a root of `z³ + 2p z² + (p² − 4s) z − q̂²`,
            // whose constant term is negative, so its LARGEST real root is
            // positive — the one root whose square root splits the quartic
            // over the reals. On four real quartic roots the resolvent has
            // three and the largest is at least a third of their sum; on two
            // it has exactly ONE, and that one can be as small as `≈ q̂²/c1`
            // (a ray all but perpendicular to the axis), which is where
            // `cubic_largest_real_root`'s conditioning has to come from its
            // own construction rather than from the choice. The resolvent
            // shares the quartic's discriminant, so the branch is the sign
            // already decided above rather than a second decision.
            let z = cubic_largest_real_root(
                two * p,
                p2_less_4s,
                T::zero() - q_hat.powi(2),
                disc_sign == Sign::Positive,
            );
            match decide(rows.split_lead(), Margin::over_lever(z, lever), band)? {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => return Err(Unsettled::Resolvent.into()),
            }
            let alpha = z.max(T::zero()).sqrt();
            let half_gap = q_hat / alpha;
            (
                (alpha, (p + z - half_gap) / two),
                (T::zero() - alpha, (p + z + half_gap) / two),
            )
        };
    // Each factor `y² + a y + c` contributes its own two roots when its
    // discriminant is definitely positive, none when definitely
    // negative. A ZERO discriminant is a double root, which contradicts
    // the definite quartic discriminant above — uncertain, not answered.
    let mut ts = [T::zero(); 4];
    let mut found = 0usize;
    for (a, c) in [f0, f1] {
        let inner = a.powi(2) - four * c;
        match decide(rows.split(), Margin::over_lever(inner, lever), band)? {
            Sign::Negative => continue,
            Sign::Zero => return Err(Unsettled::Tangency.into()),
            Sign::Positive => {}
        }
        for y in quadratic_roots(T::one(), a / two, c, inner / four) {
            ts[found] = y;
            found += 1;
        }
    }
    // **Rung 5.** Two factors contribute two roots each, so `found` is
    // 0, 2 or 4 by construction and the array cannot overflow; what this
    // compares is the CONSTRUCTED count against the CERTIFIED one, the
    // one place the sign ladder and the factorization are made to agree.
    if found != count {
        return Err(Unsettled::CountDisagrees {
            certified: count,
            constructed: found,
        }
        .into());
    }
    Ok(Roots::of(&ts[..found])
        .unwrap_or_else(|| unreachable!("two factors make at most four roots")))
}

/// **The exact real-root count of `y⁴ + p y² + q̂ y + s`** on its `f64`
/// coefficients, by the rule [`depressed_quartic_roots`] certifies on
/// (its docs) read on the exact `Δ` and `D`
/// ([`geom_core::exact::quartic_sign_algebra`]): `None` where `Δ` is
/// exactly zero, `p` or `D` is on the positive branch, or the
/// coefficients do not fit an exact expansion.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn exact_root_count(p: f64, q_hat: f64, s: f64) -> Option<usize> {
    let [disc, depth] = geom_core::exact::quartic_sign_algebra(p, q_hat, s)?;
    let (disc, depth) = (disc.estimate(), depth.estimate());
    if disc < 0.0 {
        Some(2)
    } else if disc == 0.0 || p == 0.0 || depth == 0.0 {
        None
    } else if p < 0.0 && depth < 0.0 {
        Some(4)
    } else {
        Some(0)
    }
}

#[cfg(test)]
mod cbrt_rows {
    //! The `sqrt`-chain cube root against `f64::cbrt`, and its truncation
    //! registered as a systematic bias rather than an enclosure — the
    //! magnitude argument [`super::cbrt`]'s docs rest on.

    use super::cbrt;

    /// Compared against `f64::cbrt` over 12 decades either side of 1 and
    /// both signs.
    #[test]
    fn the_chain_tracks_the_true_cube_root() {
        let mut worst = 0.0f64;
        let mut worst_x = 0.0f64;
        for e in -30..=30 {
            for mant in [1.0, 1.7, 3.3, 6.1, 9.4] {
                for sgn in [1.0, -1.0] {
                    let x = sgn * mant * 10f64.powi(e);
                    let got = cbrt(x);
                    let want = x.cbrt();
                    let rel = ((got - want) / want).abs();
                    if rel > worst {
                        worst = rel;
                        worst_x = x;
                    }
                }
            }
        }
        println!("cbrt: worst relative error {worst:e} at x = {worst_x:e}");
        assert_eq!(cbrt(0.0), 0.0, "cbrt(0) must be 0");
        assert!(
            worst < 1e-12,
            "the sqrt-chain cube root drifts from the true one by {worst:e} at {worst_x:e}"
        );
    }

    /// The truncation is a SYSTEMATIC offset, not an enclosure: the chain
    /// computes `x^((1−4^-27)/3)`, and this measures how far that is from
    /// `x^(1/3)` at the magnitudes the resolvent actually feeds it.
    #[test]
    #[ignore = "a printed census, asserting nothing: cargo nextest run -p geom-brep --run-ignored only the_truncation_is_a_bias"]
    fn the_truncation_is_a_bias_not_a_containment() {
        for x in [1e-18f64, 1e-6, 1.0, 1e6, 1e18, 1e36] {
            let exact = x.powf((1.0 - 4f64.powi(-27)) / 3.0);
            let truth = x.cbrt();
            println!(
                "cbrt truncation: x={x:e} chain-exponent value={exact:e} true={truth:e} rel={:e}",
                ((exact - truth) / truth).abs()
            );
        }
    }
}

#[cfg(test)]
mod quadratic_rows {
    //! [`super::quadratic_roots`] over an enclosure whose `b` straddles
    //! zero by more than `√disc`: a lead decided nonzero and a
    //! discriminant decided positive bound both roots, at every scalar.

    use super::quadratic_roots;
    use geom_core::{Bounds, Interval, Real};

    /// **A wall's crossing over a box whose `b` straddles zero wider than
    /// `√disc` is bounded, and holds every point's roots.** The traced
    /// case of a ray on a hole's cylinder wall over a parameter box
    /// (`a = 0.0301537`, `b = [-9.48e-5, 1.10e-4]`,
    /// `c = [-1.638e-6, -1.47e-7]`): `√disc − b` and `−b − √disc` both
    /// contain zero there, so `c` over either is the whole line.
    #[test]
    fn a_straddling_b_wider_than_the_root_reads_bounded_roots() {
        let a = Interval::from_f64(0.030_153_7);
        let b = Interval::from_bounds(-9.48e-5, 1.10e-4);
        let c = Interval::from_bounds(-1.638e-6, -1.47e-7);
        let [r0, r1] = quadratic_roots(a, b, c, b.powi(2) - a * c);
        let mut off = Vec::new();
        for (i, r) in [r0, r1].into_iter().enumerate() {
            if !(r.lo().is_finite() && r.hi().is_finite()) {
                off.push(format!("root {i} is unbounded: [{}, {}]", r.lo(), r.hi()));
            }
        }
        // Every point of the box has its two roots inside the reading,
        // and the reading is no wider than a few times their spread.
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for i in 0..=16 {
            for j in 0..=16 {
                let bp = b.lo() + (b.hi() - b.lo()) * f64::from(i) / 16.0;
                let cp = c.lo() + (c.hi() - c.lo()) * f64::from(j) / 16.0;
                let ap = a.lo();
                let root = (bp * bp - ap * cp).sqrt();
                let want = [(-bp - root) / ap, (-bp + root) / ap];
                for k in 0..2 {
                    lo[k] = lo[k].min(want[k]);
                    hi[k] = hi[k].max(want[k]);
                }
                let got = quadratic_roots(ap, bp, cp, bp * bp - ap * cp);
                for (k, (r, w)) in [r0, r1].iter().zip(want).enumerate() {
                    if !(r.lo() <= w && w <= r.hi()) {
                        off.push(format!("root {k} misses {w:e} at b = {bp:e}, c = {cp:e}"));
                    }
                    if (got[k] - w).abs() > 1e-12 * w.abs().max(1e-3) {
                        off.push(format!(
                            "f64 root {k} at b = {bp:e}: {} against {w:e}",
                            got[k]
                        ));
                    }
                }
            }
        }
        for (k, r) in [r0, r1].iter().enumerate() {
            let (width, spread) = (r.hi() - r.lo(), hi[k] - lo[k]);
            println!(
                "root {k}: [{:e}, {:e}], the points' spread {spread:e}",
                r.lo(),
                r.hi()
            );
            if width.is_nan() || width > 4.0 * spread {
                off.push(format!(
                    "root {k} reads {width:e} wide over a spread of {spread:e}"
                ));
            }
        }
        assert!(off.is_empty(), "the straddling quadratic's roots: {off:#?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
mod review_wall_roots_probes {
    //! Reviewer probes (review of `boxfinish/wall-roots`): the roots over
    //! a box at `Interval` against an exact oracle, and `f64` bit-identity
    //! against the merge base's spelling. Each writes its cases to the
    //! file `REVIEW_PROBE_OUT` names, for `probe/review-wall-roots/oracle.py`.

    use super::quadratic_roots;
    use geom_core::{Bounds, Decide, Interval, Real};
    use std::io::Write;

    /// The merge base's spelling, verbatim.
    fn old_roots<T: Decide>(a: T, b: T, c: T, disc: T) -> [T; 2] {
        let root = disc.max(T::zero()).sqrt();
        let (minus, plus) = (T::zero() - b - root, root - b);
        [
            b.select_le_zero(c / plus, minus / a),
            b.select_le_zero(plus / a, c / minus),
        ]
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
        fn logu(&mut self, lo: f64, hi: f64) -> f64 {
            (lo.ln() + (hi.ln() - lo.ln()) * self.unit()).exp()
        }
        fn sign(&mut self) -> f64 {
            if self.next() & 1 == 0 { 1.0 } else { -1.0 }
        }
    }

    fn out() -> Option<std::fs::File> {
        std::env::var("REVIEW_PROBE_OUT")
            .ok()
            .map(|p| std::fs::File::create(p).unwrap())
    }

    fn hx(x: f64) -> String {
        format!("{:016x}", x.to_bits())
    }

    /// Claim 1: random quadratics over boxes whose `b` straddles,
    /// touches or misses zero; every case whose `disc` enclosure is
    /// positive and whose `a` is decided nonzero is written with its
    /// enclosures and 24 members; the oracle checks containment.
    #[test]
    fn probe_interval_roots_enclose_members() {
        let seed: u64 = std::env::var("REVIEW_SEED").map_or(0x5eed_0001, |s| s.parse().unwrap());
        let n: usize = std::env::var("REVIEW_N").map_or(20_000, |s| s.parse().unwrap());
        let mut rng = Rng(seed);
        let mut f = out();
        let (mut kept, mut straddle, mut unbounded_new, mut unbounded_old, mut divisor0) =
            (0, 0, 0, 0, 0);
        let mut worst_ratio: f64 = 0.0;
        let (mut wider, mut widest) = (0, 1.0f64);
        let mut worst_case = String::new();
        for _ in 0..n {
            let scale = rng.logu(1e-6, 1e3);
            let a0 = rng.sign() * rng.logu(1e-4, 1e2);
            let aw = a0.abs() * rng.unit() * 0.1 * f64::from(u8::from(rng.next() % 3 == 0));
            let a = Interval::from_bounds(a0 - aw, a0 + aw);
            // b: centre and half-width in units of `scale`, so that it
            // straddles, touches or misses zero.
            let kind = rng.next() % 4;
            let bw = scale * rng.unit();
            let bc = match kind {
                0 => scale * (rng.unit() - 0.5) * 0.5, // straddles
                1 => rng.sign() * bw,                  // touches zero
                2 => rng.sign() * (bw + scale * rng.unit()), // misses
                _ => 0.0,
            };
            let b = Interval::from_bounds(bc - bw, bc + bw);
            // c with sign opposite a (so a·c < 0, disc > b²) or small.
            let cm = rng.logu(1e-3, 10.0) * scale * scale / a0.abs();
            let cc = if rng.next() % 3 == 0 { a0.signum() * cm * 0.01 } else { -a0.signum() * cm };
            let cw = cc.abs() * rng.unit() * 0.5;
            let c = Interval::from_bounds(cc - cw, cc + cw);
            let disc = b.powi(2) - a * c;
            if !(disc.lo() > 0.0 && (a.lo() > 0.0 || a.hi() < 0.0)) {
                continue;
            }
            kept += 1;
            if b.lo() < 0.0 && b.hi() > 0.0 {
                straddle += 1;
            }
            let new = quadratic_roots(a, b, c, disc);
            let old = old_roots(a, b, c, disc);
            let fin = |r: &[Interval; 2]| r.iter().all(|r| r.lo().is_finite() && r.hi().is_finite());
            if !fin(&new) {
                unbounded_new += 1;
            }
            if !fin(&old) {
                unbounded_old += 1;
            } else {
                for k in 0..2 {
                    let (wn, wo) = (new[k].hi() - new[k].lo(), old[k].hi() - old[k].lo());
                    if wn > wo * (1.0 + 1e-12) {
                        wider += 1;
                        widest = widest.max(wn / wo);
                    }
                }
            }
            // The divisors of each arm as the function reads them.
            let root = disc.max(Interval::from_f64(0.0)).sqrt();
            let plus = root - b.min(Interval::from_f64(0.0));
            let minus = Interval::from_f64(0.0) - b.max(Interval::from_f64(0.0)) - root;
            if plus.lo() <= 0.0 || minus.hi() >= 0.0 {
                divisor0 += 1;
            }
            // Members: corners and random points.
            let mut members = Vec::new();
            for i in 0..24 {
                let pick = |rng: &mut Rng, x: Interval, k: usize| match k {
                    0 => x.lo(),
                    1 => x.hi(),
                    _ => x.lo() + (x.hi() - x.lo()) * rng.unit(),
                };
                let ka = if i < 8 { i & 1 } else { 2 };
                let kb = if i < 8 { (i >> 1) & 1 } else { 2 };
                let kc = if i < 8 { (i >> 2) & 1 } else { 2 };
                members.push((pick(&mut rng, a, ka), pick(&mut rng, b, kb), pick(&mut rng, c, kc)));
            }
            // width ratio against the sampled spread (f64 roots).
            for k in 0..2 {
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for &(am, bm, cm) in &members {
                    let r = quadratic_roots(am, bm, cm, bm * bm - am * cm)[k];
                    lo = lo.min(r);
                    hi = hi.max(r);
                }
                let spread = (hi - lo).max(f64::MIN_POSITIVE);
                let ratio = (new[k].hi() - new[k].lo()) / spread;
                if ratio.is_finite() && ratio > worst_ratio {
                    worst_ratio = ratio;
                    worst_case = format!(
                        "a [{:e},{:e}] b [{:e},{:e}] c [{:e},{:e}] root {k} [{:e},{:e}] old [{:e},{:e}]",
                        a.lo(), a.hi(), b.lo(), b.hi(), c.lo(), c.hi(), new[k].lo(), new[k].hi(), old[k].lo(), old[k].hi()
                    );
                }
            }
            if let Some(f) = f.as_mut() {
                let mut line = format!(
                    "Q {} {} {} {} {} {} {} {} {} {}",
                    hx(a.lo()), hx(a.hi()), hx(b.lo()), hx(b.hi()), hx(c.lo()), hx(c.hi()),
                    hx(new[0].lo()), hx(new[0].hi()), hx(new[1].lo()), hx(new[1].hi())
                );
                for (am, bm, cm) in members {
                    line.push_str(&format!(" {} {} {}", hx(am), hx(bm), hx(cm)));
                }
                writeln!(f, "{line}").unwrap();
            }
        }
        println!(
            "seed {seed:#x}: kept {kept}, b straddling {straddle}, unbounded new {unbounded_new}, \
             unbounded old {unbounded_old}, a divisor reaching zero {divisor0}, worst width/spread {worst_ratio:.3}; new wider than a bounded old in {wider} roots (worst x{widest:.3}); worst case {worst_case}"
        );
    }

    /// Claim 2: the old and new spellings agree to the bit at `f64`,
    /// over a large random sample and the edge values.
    #[test]
    fn probe_f64_bits_match_the_base() {
        let mut rng = Rng(0x00b1_7b17);
        let edges = [
            0.0, -0.0, 1.0, -1.0, f64::MIN_POSITIVE, -f64::MIN_POSITIVE, 5e-324, -5e-324,
            f64::MAX, -f64::MAX, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 1e-300, -1e-300,
            1e300, 3.0,
        ];
        let same = |x: f64, y: f64| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan());
        let mut off = Vec::new();
        let mut count = 0u64;
        let mut check = |a: f64, b: f64, c: f64, disc: f64| {
            count += 1;
            let (n, o) = (quadratic_roots(a, b, c, disc), old_roots(a, b, c, disc));
            if !(same(n[0], o[0]) && same(n[1], o[1])) && off.len() < 20 {
                off.push(format!("a {a:e} b {b:e} c {c:e} disc {disc:e}: {n:?} vs {o:?}"));
            }
        };
        for &a in &edges {
            for &b in &edges {
                for &c in &edges {
                    check(a, b, c, b * b - a * c);
                    for &disc in &edges {
                        check(a, b, c, disc);
                    }
                }
            }
        }
        for _ in 0..2_000_000 {
            let a = rng.sign() * rng.logu(1e-200, 1e200);
            let b = rng.sign() * rng.logu(1e-200, 1e200);
            let c = rng.sign() * rng.logu(1e-200, 1e200);
            check(a, b, c, b * b - a * c);
            let b2 = if rng.next() & 1 == 0 { 0.0 } else { -0.0 };
            check(a, b2, c, -a * c);
        }
        println!("{count} cases compared");
        assert!(off.is_empty(), "bits moved: {off:#?}");
    }
}
