//! **Error-free transforms** — the primitives that hand a caller the
//! exact real result of a floating-point operation as a pair of `f64`s,
//! so a decision about the REAL value is available where the rounded
//! value would decide something weaker.
//!
//! A rounded comparison answers a different question from the one a
//! structural door usually asks. `fl(a + b) == fl(c + d)` is implied by
//! `a + b = c + d` in ℝ and does not imply it: on `lo = 0`, `hi = 1`
//! the pair `(½, ½ + 2⁻⁵³)` rounds to exactly `1.0` while its real sum
//! is half an ulp above it. A door that admits structure on the rounded
//! answer therefore admits structure that is an ulp away from what it
//! claims. [`two_sum`] is how such a door decides the real identity
//! instead, in six correctly-rounded operations and without any wider
//! arithmetic type; [`Expansion`] sums them exactly.
//!
//! Where an `f64` result cannot hold the exact value, the module holds it
//! wider: [`Dyadic`] is an exact `m · 2^e` over big integers, and
//! [`decompose`] the home of an `f64`'s decode into those parts.
//! [`ExactRing`] is the ring a predicate is written once over, evaluated
//! at an enclosure and, where that cannot decide, exactly ([`decide`]);
//! [`det3`] is its orientation determinant.
//!
//! [`Dd`] is the one thing here that is NOT error-free: a double-double,
//! about 106 bits, each of whose operations rounds within a proven
//! relative bound, a small multiple of `u²` (`u = 2⁻⁵³`), that the
//! operation cites. It is the kernel's one double-double type, for a
//! reading that needs more than an `f64` and less than an exact value.

mod dd;
mod dyadic;
mod ring;

pub use dd::Dd;
pub use dyadic::{Dyadic, decompose, exponent};
pub use ring::{ExactRing, cross, decide, det3, dot, enclosed_sign, enclosure, negv, scale, sub};

/// Knuth's 2Sum: the exact sum of two `f64`s as the unevaluated pair
/// `(s, e)` with `s = fl(a + b)` and `s + e = a + b` **in ℝ**.
///
/// # Exactness precondition
///
/// The identity `s + e = a + b` holds whenever `a`, `b` and the HEAD
/// `s` are all finite. When the head overflows, `e` is a NaN and the
/// pair carries no information about the real sum — a caller that can
/// meet an infinite head must say what it does about that case rather
/// than read the residual. (There is no underflow caveat: the
/// subtractions below are exact in the subnormal range too.)
///
/// # Why the pair is a function of the operands' bits
///
/// Six IEEE-754 binary64 operations, each correctly rounded, none of
/// them a sum of three terms a compiler could contract into an FMA. So
/// the result does not vary with target or optimization level, and two
/// callers on different machines reach the same verdict.
///
/// # Deciding a real identity with it
///
/// Two such pairs agree componentwise exactly when the two real sums
/// agree: rounding is a function of the real value, so equal sums give
/// equal heads, and the residual is then determined by the head and
/// that sum. `two_sum(a, b) == two_sum(c, d)` is therefore
/// `a + b == c + d` in ℝ, for finite heads — and is `false` whenever a
/// head overflows, since a NaN residual compares equal to nothing,
/// including itself.
#[must_use]
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let a_head = s - b;
    let b_head = s - a_head;
    (s, (a - a_head) + (b - b_head))
}

/// Dekker's product by fused multiply-add: the exact product of two
/// `f64`s as the unevaluated pair `(p, e)` with `p = fl(a · b)` and
/// `p + e = a · b` **in ℝ**.
///
/// # Exactness precondition
///
/// Finite operands whose product neither overflows nor underflows: the
/// residual of a product below the normal range rounds. `mul_add` is
/// correctly rounded on every target (in software where the hardware has
/// no FMA), so the pair is a function of the operands' bits.
#[must_use]
pub fn two_product(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    (p, a.mul_add(b, -p))
}

/// Dekker's Fast2Sum: `(s, t)` with `s = fl(a + b)` and `s + t = a + b`
/// in ℝ, in three operations, **provided `a`'s exponent is at least
/// `b`'s** (`|a| ≥ |b|` suffices, as does `a = 0`) and `s` is finite.
/// Each caller meets that by its own algorithm; [`two_sum`] needs no
/// such condition.
fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    (s, b - (s - a))
}

/// **An exact sum of `f64`s, kept as a non-overlapping expansion**
/// (Shewchuk, "Adaptive Precision Floating-Point Arithmetic and Fast
/// Robust Geometric Predicates", 1997): components in increasing
/// magnitude whose real sum is the value, every operation error-free.
/// Zero components are dropped, so the last component, where there is
/// one, carries the value's sign.
///
/// The same preconditions as [`two_sum`] and [`two_product`]: finite
/// operands, no overflow, and for a product no underflow below the
/// normal range. A caller that can meet either reads [`Self::is_finite`]
/// and an underflowing product's own magnitude before trusting the sign.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Expansion(Vec<f64>);

impl Expansion {
    /// The exact product `a · b`.
    #[must_use]
    pub fn product(a: f64, b: f64) -> Self {
        let (p, e) = two_product(a, b);
        let mut out = Self::default();
        out.add(e);
        out.add(p);
        out
    }

    /// The exact `(q − o)·n`, as six exact products
    /// ([`crate::Real::difference_dot`]'s value at an enclosure).
    #[must_use]
    pub fn difference_dot(q: [f64; 3], o: [f64; 3], n: [f64; 3]) -> Self {
        let mut out = Self::default();
        for i in 0..3 {
            out.add_expansion(&Self::product(q[i], n[i]));
            out.add_expansion(&Self::product(-o[i], n[i]));
        }
        out
    }

    /// Adds `b` exactly (Shewchuk's Grow-Expansion, zero-eliminating).
    /// In place: each component written is at or before the one read.
    pub fn add(&mut self, b: f64) {
        let mut q = b;
        let mut kept = 0;
        for i in 0..self.0.len() {
            let (s, h) = two_sum(q, self.0[i]);
            if h != 0.0 {
                self.0[kept] = h;
                kept += 1;
            }
            q = s;
        }
        self.0.truncate(kept);
        if q != 0.0 {
            self.0.push(q);
        }
    }

    /// **The same value in as few components** (Shewchuk's Compress):
    /// a nonoverlapping expansion whose components are each the rounding
    /// of the sum of all below them, so a value read to its digits has a
    /// handful of components however many products formed it. Exact.
    /// Products of expansions cost the product of their lengths, so a
    /// term is compressed before it is multiplied.
    #[must_use]
    pub fn compressed(&self) -> Self {
        let e = &self.0;
        let Some(&top) = e.last() else {
            return Self::default();
        };
        // Downward: carry the running sum from the largest, keeping each
        // part a later component does not absorb.
        let mut g = vec![0.0; e.len()];
        let mut bottom = e.len() - 1;
        let mut big = top;
        for i in (0..e.len() - 1).rev() {
            let (sum, small) = fast_two_sum(big, e[i]);
            if small == 0.0 {
                big = sum;
            } else {
                g[bottom] = sum;
                bottom -= 1;
                big = small;
            }
        }
        g[bottom] = big;
        // Upward: sum from the smallest, keeping each nonzero error.
        let mut h = Vec::with_capacity(e.len() - bottom);
        let mut big = g[bottom];
        for &gi in &g[bottom + 1..] {
            let (sum, small) = fast_two_sum(gi, big);
            if small != 0.0 {
                h.push(small);
            }
            big = sum;
        }
        if big != 0.0 {
            h.push(big);
        }
        Self(h)
    }

    /// Adds `other` exactly.
    pub fn add_expansion(&mut self, other: &Self) {
        for &c in &other.0 {
            self.add(c);
        }
    }

    /// `self · b` exactly (Shewchuk's Scale-Expansion, zero-eliminating).
    #[must_use]
    pub fn scaled(&self, b: f64) -> Self {
        let mut out = Self::default();
        for &e in &self.0 {
            let (p, r) = two_product(e, b);
            out.add(r);
            out.add(p);
        }
        out
    }

    /// `self · other` exactly: `self` scaled by each of `other`'s
    /// components, summed.
    #[must_use]
    pub fn times(&self, other: &Self) -> Self {
        let mut out = Self::default();
        for &c in &other.0 {
            out.add_expansion(&self.scaled(c));
        }
        out
    }

    /// The exact `p·n`, as three exact products.
    #[must_use]
    pub fn dot(p: [f64; 3], n: [f64; 3]) -> Self {
        let mut out = Self::default();
        for i in 0..3 {
            out.add_expansion(&Self::product(p[i], n[i]));
        }
        out
    }

    /// **The value, rounded** (Shewchuk's Estimate): the components
    /// summed from the smallest. Grow-Expansion ([`Self::add`]) keeps an
    /// expansion nonadjacent as well as nonoverlapping (Shewchuk, Lemma
    /// 12): no two components overlap or touch in their binary digits.
    /// So the components below the largest sum to less than its last
    /// bit, each partial sum taken smallest first is exact or rounds
    /// below that bit, and the one rounding at the value's scale is the
    /// last: the result is within `2u` of the value, relatively, whatever
    /// cancellation formed it. The order matters: summed largest first, a
    /// tail that would have carried the head past a rounding tie is lost
    /// (the row `the_estimate_sums_from_the_smallest`).
    #[must_use]
    pub fn estimate(&self) -> f64 {
        self.0.iter().sum()
    }

    /// The negation, exactly.
    #[must_use]
    pub fn negated(&self) -> Self {
        Self(self.0.iter().map(|c| -c).collect())
    }

    /// Whether every component is finite: the preconditions held as far
    /// as an overflow could show.
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.0.iter().all(|c| c.is_finite())
    }

    /// The components, in increasing magnitude, none zero.
    #[must_use]
    pub fn components(&self) -> &[f64] {
        &self.0
    }
}

/// **The exponent of `x`'s lowest set bit**: `x` is an integer multiple
/// of `2^k` and no larger power; `None` for zero, which constrains
/// nothing.
fn low_bit(x: f64) -> Option<i32> {
    let (_, mantissa, exponent) = decompose(x)?;
    (mantissa != 0).then(|| {
        exponent
            + i32::try_from(mantissa.trailing_zeros())
                .unwrap_or_else(|_| unreachable!("at most 64"))
    })
}

/// **Whether every digit of [`harmonic_belly`]'s expansions is kept**
/// (its docs): checked on the inputs' own lowest bits.
pub(crate) fn kept_exactly(curve: crate::StoredHarmonic<f64>, o: [f64; 3], n: [f64; 3]) -> bool {
    let crate::StoredHarmonic {
        at,
        axis,
        u_ref,
        semi: (a, b),
        phase: (c0, s0),
    } = curve;
    // The least lowest bit of each group of factors; a group of zeros
    // contributes no monomial.
    let least = |xs: &[f64]| xs.iter().filter_map(|&x| low_bit(x)).min();
    let (lb_x, lb_n, lb_w, lb_u) = (
        [least(&at), least(&o)].into_iter().flatten().min(),
        least(&n),
        least(&axis),
        least(&u_ref),
    );
    let (lb_a, lb_b, lb_c, lb_s) = (least(&[a]), least(&[b]), least(&[c0]), least(&[s0]));
    let sum = |parts: &[Option<i32>]| parts.iter().try_fold(0i32, |s, p| p.map(|p| s + p));
    let t_a = sum(&[lb_a, lb_u, lb_n]);
    let t_b = sum(&[lb_b, lb_w, lb_u, lb_n]);
    let t_d = [
        sum(&[lb_x, lb_n]),
        t_a.and_then(|t| lb_c.map(|c| t + c)),
        t_b.and_then(|t| lb_s.map(|s| t + s)),
    ]
    .into_iter()
    .flatten()
    .min();
    // Each square's factors; and the prefixes `A` and `B` are built
    // through before their semi-axis scales them, `u_ref·n` and (in
    // `triple_product`) `axis·(u_ref·n)`, deeper than half of `A²` or `B²`
    // where `a`'s or `b`'s lowest bit is high.
    let squares = [t_a, t_b, t_d].into_iter().flatten().map(|t| 2 * t);
    let prefixes = [sum(&[lb_u, lb_n]), sum(&[lb_w, lb_u, lb_n])];
    let deepest = squares.chain(prefixes.into_iter().flatten()).min();
    !deepest.is_some_and(|d| d < -1074)
}

/// **The discriminant `Δ` and the depth `D = 64s − 16p²` of the
/// depressed monic quartic `y⁴ + p y² + q̂ y + s`, exactly**, as
/// expansions of the stored coefficients
/// ([`crate::Real::quartic_sign_algebra`]):
///
/// ```text
/// Δ = 256s³ − 128p²s² + 144pq̂²s − 27q̂⁴ + 16p⁴s − 4p³q̂²
/// ```
///
/// Every product the evaluation forms, each monomial and each prefix it
/// is built through (`p⁴` before `p⁴s`), is a product of the
/// coefficients, so its exact value is a multiple of `2` to the sum of
/// their lowest bits ([`low_bit`]). Where that sum is at least `−1074`
/// for every product formed, each error-free product's error term is a
/// representable multiple of the least subnormal, so every product is
/// exact and so is the expansion. `None` where one is not, or where a
/// term overflows.
#[must_use]
pub fn quartic_sign_algebra(p: f64, q_hat: f64, s: f64) -> Option<[Expansion; 2]> {
    let (lp, lq, ls) = (low_bit(p), low_bit(q_hat), low_bit(s));
    // A product's lowest bit, `None` where a factor is zero (it is
    // absent).
    let lowest = |factors: &[(Option<i32>, i32)]| {
        factors
            .iter()
            .try_fold(0i32, |acc, &(bit, k)| bit.map(|b| acc + k * b))
    };
    // Every product below, in the order it is formed: the squares, then
    // each term's prefixes and the term. `D`'s `p²` is the first, and
    // `64s` scales `s` by a power of two, exact short of overflow.
    let deepest = [
        &[(lp, 2)][..],
        &[(lq, 2)],
        &[(ls, 2)],
        &[(ls, 3)],
        &[(lp, 2), (ls, 2)],
        &[(lp, 1), (lq, 2)],
        &[(lp, 1), (lq, 2), (ls, 1)],
        &[(lq, 4)],
        &[(lp, 4)],
        &[(lp, 4), (ls, 1)],
        &[(lp, 2), (lq, 2)],
        &[(lp, 3), (lq, 2)],
    ]
    .into_iter()
    .filter_map(lowest)
    .min();
    if deepest.is_some_and(|d| d < -1074) {
        return None;
    }
    let parts: [Expansion; 2] = ring::quartic_terms(p, q_hat, s);
    parts.iter().all(Expansion::is_finite).then_some(parts)
}

/// **[`quartic_sign_algebra`]'s parts at [`Dyadic`]**, which has no least
/// magnitude: right at every finite coefficient, and read where the
/// expansions do not hold every digit. Each is read once at `f64`, away
/// from zero, so with its exact sign. A ray and a torus turned together by
/// quarter turns pose a `q̂` of 1e-66 where the ray lies across the axis,
/// and `q̂⁴` runs under the least subnormal. `None` where a coefficient is
/// not finite, or where either part is past the greatest `f64`.
#[must_use]
pub fn quartic_sign_algebra_dyadic(p: f64, q_hat: f64, s: f64) -> Option<[f64; 2]> {
    if ![p, q_hat, s].iter().all(|x| x.is_finite()) {
        return None;
    }
    let parts = ring::quartic_terms(p, q_hat, s).map(|x: Dyadic| x.away_from_zero());
    parts.iter().all(|x| x.is_finite()).then_some(parts)
}

/// **[`harmonic_belly`]'s value where a double-double reading already
/// holds it** (the filter before the expansions; `None` where it does
/// not). `A`, `B`, `D` and `A² + B² − D²` are formed in double-double
/// beside the magnitudes `m_A`, `m_B`, `m_D` of their monomials summed
/// absolutely. Each [`Dd`] step errs by at most `4u²` of its operands'
/// magnitudes (its operations' cited bounds) and no path takes more
/// than a dozen steps, so
/// `A`, `B`, `D` err by at most `2⁶u²` of their magnitudes and the
/// numerator by at most `2¹⁰u²·M`, `M = m_A² + m_B² + m_D²`. The reading
/// answers only where the numerator's head clears `2¹¹u·M`. The
/// denominator then clears its own error by as much: the numerator is
/// `(√(A² + B²) − |D|)(√(A² + B²) + |D|)`, at most the denominator's
/// square, so the denominator is at least `√(2¹¹u·M)`, far past
/// `2⁶u²·(m_A + m_B + m_D)`. So the numerator errs by at most half a
/// `u` of itself (`2¹⁰u²·M` over `2¹¹u·M`) and the denominator by far
/// less, within the `2u` the exact reading spends on its numerator, and
/// the belly is within the same `7u`. A belly
/// that cancels against the curve's size never clears it, and is read
/// from the expansions. The bounds hold without underflow, which the
/// one caller screens first: `kept_exactly` admits only inputs whose
/// every digit the expansions keep.
#[must_use]
pub fn harmonic_belly_near(
    curve: crate::StoredHarmonic<f64>,
    o: [f64; 3],
    n: [f64; 3],
) -> Option<f64> {
    let crate::StoredHarmonic {
        at,
        axis: w,
        u_ref: u,
        semi: (a, b),
        phase: (c0, s0),
    } = curve;
    let mut big_a = Dd::ZERO;
    let mut m_a = 0.0;
    for i in 0..3 {
        big_a = big_a + Dd::product(u[i], n[i]);
        m_a += (u[i] * n[i]).abs();
    }
    let big_a = big_a * Dd::of(a);
    let m_a = m_a * a.abs();
    // `(w × u)·n`, its six monomials.
    let mut big_b = Dd::ZERO;
    let mut m_b = 0.0;
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        let across = Dd::product(u[j], n[k]) - Dd::product(u[k], n[j]);
        big_b = big_b + across * Dd::of(w[i]);
        m_b += (w[i] * u[j] * n[k]).abs() + (w[i] * u[k] * n[j]).abs();
    }
    let big_b = big_b * Dd::of(b);
    let m_b = m_b * b.abs();
    let mut d = Dd::ZERO;
    let mut m_d = 0.0;
    for i in 0..3 {
        d = d + Dd::difference(at[i], o[i]) * Dd::of(n[i]);
        m_d += (at[i].abs() + o[i].abs()) * n[i].abs();
    }
    let d = d - big_a * Dd::of(c0) - big_b * Dd::of(s0);
    let m_d = m_d + c0.abs() * m_a + s0.abs() * m_b;
    let squares = big_a * big_a + big_b * big_b - d * d;
    let u_ = f64::EPSILON / 2.0;
    let magnitude = m_a.powi(2) + m_b.powi(2) + m_d.powi(2);
    // `libm`'s `hypot`, not the system's: theirs differ by an ulp between
    // machines, and the belly is read at the escalation.
    let rise = libm::hypot(big_a.hi(), big_b.hi()) + d.hi().abs();
    let clear = squares.hi().abs() > 2048.0 * u_ * magnitude && magnitude.is_finite();
    clear.then(|| squares.hi() / rise)
}

/// **A first harmonic's belly across a plane, its terms exact**: for a
/// curve stored as [`crate::StoredHarmonic`] (the point `x` it stores,
/// its axis `w`, seam `u` and semi-axes `(a, b)`, `x` at the phase
/// `(c₀, s₀)` on it), its height over the plane through `o` with normal
/// `n` is `D + A cos θ + B sin θ`, with
///
/// - `A = a·(u·n)`, `B = b·((w × u)·n)`, the across-seam direction
///   crossed exactly rather than read rounded;
/// - `D = (x − o)·n − c₀·A − s₀·B`, the centre's height formed from the
///   stored point, so no derived centre is rounded.
///
/// Answers the expansions `(A² + B² − D², [A, B, D])`
/// ([`crate::Real::harmonic_belly`]'s value is the first over
/// `√(A² + B²) + |D|`), or `None` where an expansion could not be
/// exact. **When every digit is kept**: each component of each
/// expansion is an integer multiple of the product of its monomial's
/// factors' lowest set bits, so every error-free sum and product below
/// is exact while that product is at least `2^−1074`, the least
/// subnormal's (a product's error term is then a representable multiple
/// of it); the deepest monomials are `D²`'s, `(s₀·b·w·u·n)²`. That is
/// checked on the inputs' own lowest bits, and an overflow on the
/// components' finiteness.
#[must_use]
pub fn harmonic_belly(
    curve: crate::StoredHarmonic<f64>,
    o: [f64; 3],
    n: [f64; 3],
) -> Option<(Expansion, [Expansion; 3])> {
    if !kept_exactly(curve, o, n) {
        return None;
    }
    let (squares, parts): (Expansion, _) = ring::harmonic_terms(&curve, o, n);
    (squares.is_finite() && parts.iter().all(Expansion::is_finite)).then_some((squares, parts))
}

/// **[`harmonic_belly`]'s value at [`Dyadic`]**, which has no least
/// magnitude: right at every finite input, and read where the expansions
/// do not hold every digit. A frame turned several times by quarter turns
/// stores entries of `(6e-17)^k`, whose digits say nothing of its
/// direction, and their products run under the least subnormal; the belly
/// is as well read there as anywhere. The quotient is read at its lower
/// end: a belly under the least subnormal reads zero, or `−5e-324` where
/// it is negative, which no band tells from its value. `None` where an
/// input is not finite, or `√(A² + B²) + |D|` is past the greatest `f64`.
#[must_use]
pub fn harmonic_belly_dyadic(
    curve: crate::StoredHarmonic<f64>,
    o: [f64; 3],
    n: [f64; 3],
) -> Option<f64> {
    let crate::StoredHarmonic {
        at,
        axis,
        u_ref,
        semi,
        phase,
    } = curve;
    let mut stated = [at, axis, u_ref, o, n].into_iter().flatten();
    if !stated.all(f64::is_finite)
        || ![semi.0, semi.1, phase.0, phase.1]
            .iter()
            .all(|x| x.is_finite())
    {
        return None;
    }
    let (squares, parts): (Dyadic, _) = ring::harmonic_terms(&curve, o, n);
    let [big_a, big_b, d] = parts.map(|x| x.away_from_zero());
    let rise = Dyadic::of(libm::hypot(big_a, big_b) + d.abs())?;
    if rise.is_zero() {
        return Some(0.0);
    }
    Dyadic::ratio_bounds(&squares, &rise).map(|(lo, _)| lo)
}

/// **The exact determinant `p · (q × r)`** of three points' coordinates,
/// six times the signed volume of the tetrahedron they span with the
/// world origin. Where every nonzero coordinate is within `2^±300`, so
/// its expansion is exact, it is [`det3`]'s value in a six-term form, its
/// six products summed apart; outside that range the two can differ.
/// Its components are read by
/// [`harmonic_belly`]'s estimates and enclosure and by topo's polygon
/// volume, so its form is theirs to change
/// (`work/tesslane/triple-product-keeps-a-second-form-of-det3.md`).
#[must_use]
pub fn triple_product(p: [f64; 3], q: [f64; 3], r: [f64; 3]) -> Expansion {
    let mut out = Expansion::default();
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        out.add_expansion(&Expansion::product(q[j], r[k]).scaled(p[i]));
        out.add_expansion(&Expansion::product(q[k], r[j]).scaled(p[i]).negated());
    }
    out
}

/// `at + by − o`, exactly, per component.
fn moved_less(at: [f64; 3], by: [f64; 3], o: [f64; 3]) -> [Expansion; 3] {
    core::array::from_fn(|i| {
        let mut wi = Expansion::default();
        wi.add(at[i]);
        wi.add(-o[i]);
        wi.add(by[i]);
        wi
    })
}

/// **`at + by` less `o`, split exactly along and across `k`**
/// ([`axis_split`]): with `w = at − o + by` and `K = |k|²`,
/// `radial = K·w − (w·k)·k` (`K` times the offset from the foot on the
/// line through `o` along `k`), `along = w·k`, and `big_k = K`.
struct AxisSplit {
    radial: [Expansion; 3],
    along: Expansion,
    big_k: Expansion,
}

/// [`AxisSplit`] of `[at, by, o, k]`, nothing rounded while every nonzero
/// input is within `2^±100`: what a door that reads a point both along and
/// across an axis starts from. [`axis_foot`], which wants no `along`, takes
/// a shorter way to the same offset.
fn axis_split([at, by, o, k]: [[f64; 3]; 4]) -> AxisSplit {
    let w = moved_less(at, by, o);
    let mut big_k = Expansion::default();
    let mut along = Expansion::default();
    for i in 0..3 {
        big_k.add_expansion(&Expansion::product(k[i], k[i]));
        along.add_expansion(&w[i].scaled(k[i]));
    }
    let (big_k, along) = (big_k.compressed(), along.compressed());
    let radial = core::array::from_fn(|i| {
        let mut ri = w[i].times(&big_k);
        ri.add_expansion(&along.scaled(k[i]).negated());
        ri.compressed()
    });
    AxisSplit {
        radial,
        along,
        big_k,
    }
}

/// **The exact offset of `at + by` from the line through `o` along `k`,
/// and its exact standing off the cylinder of radius `r` about that
/// line**, each scaled to stay polynomial in the inputs. With
/// `w = at − o + by`, `K = |k|²` and `c = w × k`, the parts are
/// `K·w⊥ = k × c` per component (`w⊥` the offset of `at + by` from its
/// foot on the line), `K`, and `K·(|w⊥|² − r²) = |c|² − K·r²`. Nothing is
/// rounded, so `o` may stand anywhere along the line and `k` need not be
/// unit ([`crate::Real::axis_foot`] reads them). Read through `c`, whose
/// components are three or four `f64`s, since the products of longer
/// expansions are what this costs. `None` where an expansion is not
/// finite; a caller keeps every nonzero input within `2^±100`, so no
/// product of four of them leaves the normal range.
#[must_use]
pub fn axis_foot(
    at: [f64; 3],
    by: [f64; 3],
    o: [f64; 3],
    k: [f64; 3],
    r: f64,
) -> Option<([Expansion; 3], Expansion, Expansion)> {
    let w = moved_less(at, by, o);
    let big_k = Expansion::dot(k, k).compressed();
    // `(a × b)ᵢ` with one factor's components expansions.
    let cross: [Expansion; 3] = core::array::from_fn(|i| {
        let (j, l) = ((i + 1) % 3, (i + 2) % 3);
        let mut ci = w[j].scaled(k[l]);
        ci.add_expansion(&w[l].scaled(-k[j]));
        ci.compressed()
    });
    let radial: [Expansion; 3] = core::array::from_fn(|i| {
        let (j, l) = ((i + 1) % 3, (i + 2) % 3);
        let mut ri = cross[l].scaled(k[j]);
        ri.add_expansion(&cross[j].scaled(-k[l]));
        ri.compressed()
    });
    let mut stand = Expansion::default();
    for ci in &cross {
        stand.add_expansion(&ci.times(ci).compressed());
    }
    stand.add_expansion(&big_k.times(&Expansion::product(r, r)).negated());
    let stand = stand.compressed();
    let finite = radial.iter().all(Expansion::is_finite) && big_k.is_finite() && stand.is_finite();
    finite.then_some((radial, big_k, stand))
}

/// **`sin α` past an `f64`'s digits**: `(head, rest)` with `sin α =
/// head + rest`, `head` exact and `rest` at `S`, about `u·α` in size. The
/// series `α − α³/3! + …` is summed with each term's `f64` rounding in
/// `head` and what that rounding dropped, an exact remainder carried on
/// by the recurrence `tₖ = tₖ₋₁·α²/(2k(2k + 1))`, in `rest`. `lift` reads
/// an exact expansion at `S`, and `tail` a bound on the terms left out
/// (at an enclosure, the interval it bounds).
fn sin_past_f64<S: crate::Real>(
    alpha: f64,
    lift: &impl Fn(&Expansion) -> S,
    tail: &impl Fn(f64) -> S,
) -> (Expansion, S) {
    // The first term left out is under `α·(α²)¹⁷/35!`: `2⁻¹¹⁰·α` at a
    // right angle.
    // work-bound: unspendable — every term is summed, and the first left out is below the result's last place
    const TERMS: u16 = 16;
    let square = Expansion::product(alpha, alpha);
    let square_s = lift(&square);
    let (mut term, mut dropped) = (alpha, S::zero());
    let mut head = Expansion::default();
    head.add(alpha);
    let mut rest = tail(alpha * crate::pow2(-110));
    for k in 1..=TERMS {
        let m = f64::from(2 * k * (2 * k + 1));
        let next = term * (alpha * alpha) / m;
        let mut left = square.scaled(term);
        left.add_expansion(&Expansion::product(-m, next));
        dropped = (lift(&left) + dropped * square_s) / S::integer(2 * k * (2 * k + 1));
        term = next;
        if k % 2 == 0 {
            head.add(term);
            rest = rest + dropped;
        } else {
            head.add(-term);
            rest = rest - dropped;
        }
    }
    (head.compressed(), rest)
}

/// **The offset of `at + by` from a cone's axis, its height along the
/// axis from the apex, and its standing off the cone**
/// ([`crate::Real::cone_foot`]), read at `S` off exact expansions
/// ([`axis_split`]). With `K = |k|²`, `L = w·k`, `ρ` the offset's length
/// and `h = L/√K` the height,
///
/// `K²·(ρ²·cos²α − h²·sin²α) = cos²α·(|K·w⊥|² + K·L²) − K·L²`:
///
/// the standing `ρ·cos α − |h|·sin α` times `ρ·cos α + |h|·sin α`, which
/// is a sum of like signs. `cos α = 1 − 2 sin²(α/2)` is formed exactly
/// from a sine carried past `S`'s own digits ([`sin_past_f64`]), so it
/// keeps its own relative digits where `α` is small and its absolute ones
/// at a right angle, and the numerator's cancellation costs neither the
/// apex's distance nor a flat cone's radius. `None` where an expansion is
/// not finite; a caller keeps every nonzero input within `2^±100` and `α`
/// within a right angle, and hands `α` as the `f64` it is and as `S`
/// states it. `lift` and `tail` are [`sin_past_f64`]'s.
pub(crate) fn cone_foot<S: crate::Real>(
    points: [[f64; 3]; 4],
    (alpha, half_angle): (f64, S),
    lift: &impl Fn(&Expansion) -> S,
    tail: &impl Fn(f64) -> S,
) -> Option<crate::ConeFoot<S>> {
    let AxisSplit {
        radial,
        along,
        big_k,
    } = axis_split(points);
    let up = big_k.times(&along.times(&along).compressed()).compressed();
    let mut both = up.clone();
    for ri in &radial {
        both.add_expansion(&ri.times(ri));
    }
    let both = both.compressed();
    // `sin(α/2) = head + rest`, so `cos α = cosine + less`.
    let (head, rest) = sin_past_f64(0.5 * alpha, lift, tail);
    let mut cosine = head.times(&head).compressed().scaled(-2.0);
    cosine.add(1.0);
    let cosine = cosine.compressed();
    let mut stand = cosine.times(&cosine).compressed().times(&both);
    stand.add_expansion(&up.negated());
    let stand = stand.compressed();
    let finite = radial.iter().all(Expansion::is_finite)
        && [&big_k, &along, &both, &cosine, &stand]
            .into_iter()
            .all(Expansion::is_finite);
    if !finite {
        return None;
    }
    let two = S::integer(2);
    let less = -(two * rest * (two * lift(&head) + rest));
    let k2 = lift(&big_k);
    let radial = radial.map(|e| lift(&e) / k2);
    let height = lift(&along) / k2.sqrt();
    let rho = (radial[0].powi(2) + radial[1].powi(2) + radial[2].powi(2)).sqrt();
    let (sin_a, cos_a) = half_angle.sin_cos();
    let numer = lift(&stand) + (two * lift(&cosine) + less) * less * lift(&both);
    Some(crate::ConeFoot {
        radial,
        height,
        offset: numer / (k2.powi(2) * (rho * cos_a + height.abs() * sin_a)),
    })
}

/// **The exact standing of `at` off the sphere of radius `r` about
/// `o`, squared**: `|at − o|² − r²`, nothing rounded, so `o` may stand
/// anywhere from `at` ([`crate::Real::sphere_offset`] reads it). `None`
/// where the expansion is not finite; a caller keeps every nonzero input
/// within `2^±100`, so no product leaves the normal range.
#[must_use]
pub fn sphere_offset(at: [f64; 3], o: [f64; 3], r: f64) -> Option<Expansion> {
    let mut stand = Expansion::product(r, r).negated();
    for i in 0..3 {
        let (w, e) = two_sum(at[i], -o[i]);
        let mut wi = Expansion::default();
        wi.add(e);
        wi.add(w);
        stand.add_expansion(&wi.times(&wi));
    }
    stand.is_finite().then_some(stand)
}

/// **What a circle about an axis stands off a torus about it by, exactly**:
/// the circle at distance `rho` from the line through `o` along `k` and at
/// the height of `at`, against the tube of radius `minor` about the core
/// circle of radius `major`. With `w = at − o`, `K = |k|²` and `s` the
/// circle's distance from the core circle, the parts are `K·s² =
/// K·(ρ − R)² + (w·k)²`, `K·(s² − r²)` and `K`. Nothing is rounded, so `k`
/// need not be unit ([`crate::Real::tube_stand`] reads them). `None` where an
/// expansion is not finite; a caller keeps every nonzero input within
/// `2^±100`, so no product of four of them leaves the normal range.
#[must_use]
pub fn tube_stand(
    rho: f64,
    at: [f64; 3],
    o: [f64; 3],
    k: [f64; 3],
    major: f64,
    minor: f64,
) -> Option<(Expansion, Expansion, Expansion)> {
    let AxisSplit { along, big_k, .. } = axis_split([at, [0.0; 3], o, k]);
    let mut out = Expansion::default();
    out.add(rho);
    out.add(-major);
    let mut square = big_k.times(&out.times(&out).compressed());
    square.add_expansion(&along.times(&along));
    let square = square.compressed();
    let mut past = square.clone();
    past.add_expansion(&big_k.times(&Expansion::product(minor, minor)).negated());
    let past = past.compressed();
    (big_k.is_finite() && square.is_finite() && past.is_finite()).then_some((square, past, big_k))
}

/// **Which side of the segment `p → q` the line `o + t·dir` passes**:
/// the sign of `dir · ((p − o) × (q − o))` in real arithmetic on the
/// `f64` inputs, as an [`Ordering`](core::cmp::Ordering) against zero.
///
/// Filtered as Shewchuk's `orient3d` is: the determinant is evaluated
/// at `f64` on the rounded differences, and its sign is taken where the
/// value clears the a-priori bound `(7 + 56u)·u` times the permanent
/// (the sum of the absolute values of its six products), `u = 2⁻⁵³`
/// (Shewchuk 1997, `o3derrboundA`). The direction's row is not a
/// difference here, which only removes error. Where every term of the
/// determinant has a zero factor the value is zero exactly. Otherwise
/// the sign is the exact expansion's, `[dir, p, q] − [dir, p, o] − [dir, o, q]`
/// ([`triple_product`]).
///
/// Both tiers are trusted only where every nonzero coordinate is within
/// `2^±300`. There the expansion's products neither overflow nor lose a
/// residual below the normal range, and the filter's determinant has no
/// product under `2^−1004` (a difference is zero or at least `2^−352`).
/// Its bound can itself be subnormal, where the permanent is under
/// `2^−969`, and then rounds down by up to `2^−18` of itself. That is
/// still sound: every term of so small a permanent has a difference
/// under `2^−334` as a factor. Its two coordinates are each zero or at
/// least `2^−300`, so they are within a factor of two of each other or
/// one is zero, and either way the difference is exact. The real error
/// is then at most `6u` of the permanent against a bound of `7u`. Past that
/// range the sign is the exact dyadic value's ([`det3`] at [`Dyadic`]).
///
/// Swapping `p` and `q` negates the value exactly, so the answer is
/// [`Ordering::reverse`](core::cmp::Ordering::reverse)d. `None` only
/// where a coordinate is not finite: no real value is then asked about.
#[must_use]
pub fn line_side(
    dir: [f64; 3],
    o: [f64; 3],
    p: [f64; 3],
    q: [f64; 3],
) -> Option<core::cmp::Ordering> {
    use core::cmp::Ordering;
    let all = || dir.iter().chain(&o).chain(&p).chain(&q);
    if !all().all(|c| c.is_finite()) {
        return None;
    }
    // Within `2^±300` the filter is sound and each of the expansion's
    // products is at most `2^900`, so it is finite (the doc above).
    let (least, most) = (0.5_f64.powi(300), 2.0_f64.powi(300));
    if !all().all(|c| *c == 0.0 || (least..=most).contains(&c.abs())) {
        let at = |v: [f64; 3]| v.map(<Dyadic as ExactRing>::coord);
        let o = at(o);
        return Some(det3(&at(dir), &sub(&at(p), &o), &sub(&at(q), &o)).sign());
    }
    let u = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let v = [q[0] - o[0], q[1] - o[1], q[2] - o[2]];
    let det = dir[0] * (u[1] * v[2] - u[2] * v[1])
        + dir[1] * (u[2] * v[0] - u[0] * v[2])
        + dir[2] * (u[0] * v[1] - u[1] * v[0]);
    let permanent = dir[0].abs() * ((u[1] * v[2]).abs() + (u[2] * v[1]).abs())
        + dir[1].abs() * ((u[2] * v[0]).abs() + (u[0] * v[2]).abs())
        + dir[2].abs() * ((u[0] * v[1]).abs() + (u[1] * v[0]).abs());
    let half_ulp = f64::EPSILON / 2.0;
    let bound = permanent * half_ulp * (7.0 + 56.0 * half_ulp);
    if det.is_finite() && bound.is_finite() {
        if det > bound {
            return Some(Ordering::Greater);
        }
        if det < -bound {
            return Some(Ordering::Less);
        }
    }
    // Exactly zero where every term has a zero factor: a difference
    // rounds to zero only where it is zero, so this reads the real
    // terms, and it is the common case of a ray along an axis or in an
    // axis plane, which would otherwise escalate every time.
    let zero = [(0, 1, 2), (1, 2, 0), (2, 0, 1)].iter().all(|&(i, j, k)| {
        dir[i] == 0.0 || ((u[j] == 0.0 || v[k] == 0.0) && (u[k] == 0.0 || v[j] == 0.0))
    });
    if zero {
        return Some(Ordering::Equal);
    }
    let mut exact = triple_product(dir, p, q);
    exact.add_expansion(&triple_product(dir, p, o).negated());
    exact.add_expansion(&triple_product(dir, o, q).negated());
    Some(
        exact
            .components()
            .last()
            .map_or(Ordering::Equal, |top| top.total_cmp(&0.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::{Expansion, two_sum};

    /// The exact sign of `dir · ((p − o) × (q − o))`.
    fn exact_side(dir: [f64; 3], o: [f64; 3], p: [f64; 3], q: [f64; 3]) -> core::cmp::Ordering {
        use super::{Dyadic, ExactRing, det3, sub};
        let at = |v: [f64; 3]| v.map(<Dyadic as ExactRing>::coord);
        let o = at(o);
        det3(&at(dir), &sub(&at(p), &o), &sub(&at(q), &o)).sign()
    }

    /// **`line_side` answers the exact sign of every finite input and
    /// refuses every non-finite one**, over draws of every class (zeros,
    /// axis directions, subnormals, values near overflow, non-finite
    /// ones). Red with the dyadic arm answering `None`.
    #[test]
    fn line_side_answers_the_exact_sign_and_refuses_what_is_not_a_point() {
        let mut rng = test_utils::fuzz::start("line-side-differential");
        let draw = |rng: &mut test_utils::fuzz::Rng| match rng.below(10) {
            0 | 1 => 0.0,
            2 => f64::from_bits(rng.next_u64() >> 12),
            3 => f64::from_bits(rng.next_u64() & !(1 << 63) | (0x7fd << 52)),
            4 => [f64::INFINITY, f64::NEG_INFINITY, f64::NAN][rng.below(3)],
            5 => rng.range(-2.0, 2.0).round(),
            _ => rng.range(-4.0, 4.0) * 2f64.powi(i32::try_from(rng.below(80)).unwrap_or(0) - 40),
        };
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let mut v = || [draw(&mut rng), draw(&mut rng), draw(&mut rng)];
            let (dir, o, p, q) = (v(), v(), v(), v());
            let got = super::line_side(dir, o, p, q);
            let why = test_utils::fuzz::replay();
            if ![dir, o, p, q].iter().flatten().all(|c| c.is_finite()) {
                assert_eq!(
                    got, None,
                    "{dir:?} {o:?} {p:?} {q:?}: a non-finite point; {why}"
                );
                continue;
            }
            let exact = exact_side(dir, o, p, q);
            assert_eq!(
                got,
                Some(exact),
                "{dir:?} {o:?} {p:?} {q:?}: the exact sign; {why}"
            );
        }
    }

    /// **`line_side` decides a ray whose products overflow**, positive,
    /// negative and zero, every coordinate finite; and refuses a NaN or an
    /// infinity in any point.
    #[test]
    fn line_side_decides_past_overflow_and_refuses_what_is_not_a_point() {
        use core::cmp::Ordering;
        let big = 1e300;
        let x = [1.0, 0.0, 0.0];
        let (o, p, q) = ([0.0; 3], [0.0, big, 0.0], [0.0, 0.0, big]);
        assert_eq!(super::line_side(x, o, p, q), Some(Ordering::Greater));
        assert_eq!(super::line_side(x, o, q, p), Some(Ordering::Less));
        let (p, q) = ([0.0, big, big], [0.0, 1.5 * big, 1.5 * big]);
        assert_eq!(
            super::line_side(x, o, p, q),
            Some(Ordering::Equal),
            "collinear with o"
        );
        let (p, q) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for at in 0..4 {
                let mut pts = [x, o, p, q];
                pts[at][1] = bad;
                let [d, o, p, q] = pts;
                assert_eq!(super::line_side(d, o, p, q), None, "{bad} in point {at}");
            }
        }
    }

    /// **`line_side` is exact where products fall below the normal
    /// range**: a ray at about `2⁻³⁸⁵` scale, where an expansion's
    /// products underflow to zero and read `Equal`, answers the exact
    /// sign.
    #[test]
    fn line_side_is_exact_below_the_normal_range() {
        use core::cmp::Ordering;
        let dir = [
            -6.349046701395456e-116,
            -6.346495177786502e-116,
            3.8078689664412215e-116,
        ];
        let o = [
            2.5384348779189046e-116,
            -8.887037196844757e-116,
            -5.080217992570346e-116,
        ];
        let p = [
            -5.080048811921655e-116,
            8.890380397484478e-116,
            3.8093625624187457e-116,
        ];
        let q = [
            2.537988934455852e-116,
            -8.886852906482167e-116,
            1.2691938363023567e-116,
        ];
        assert_eq!(exact_side(dir, o, p, q), Ordering::Less);
        assert_eq!(super::line_side(dir, o, p, q), Some(Ordering::Less));
        assert_eq!(super::line_side(dir, o, q, p), Some(Ordering::Greater));
    }

    /// **The lowest set bit**: of a normal, a subnormal and the largest
    /// value, and none for a zero of either sign, a NaN or an infinity.
    /// Red with a subnormal read as normal.
    #[test]
    fn the_lowest_set_bit_is_read_at_every_class() {
        for (x, want) in [
            (1.0, Some(0)),
            (0.75, Some(-2)),
            (-6.0, Some(1)),
            (f64::from_bits(1), Some(-1074)),
            (f64::from_bits(6), Some(-1073)),
            (f64::MAX, Some(971)),
            (0.0, None),
            (-0.0, None),
            (f64::NAN, None),
            (f64::INFINITY, None),
            (f64::NEG_INFINITY, None),
        ] {
            assert_eq!(super::low_bit(x), want, "{x:e}");
        }
    }

    /// **Compressing keeps the value exactly** ([`Expansion::compressed`]):
    /// over sums of products spanning many binades and cancelling, the
    /// compressed expansion less the original is exactly zero, it has no
    /// more components, they increase strictly in magnitude, and it
    /// reads the same estimate.
    #[test]
    fn compressing_keeps_the_value_exactly() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            #[allow(clippy::cast_precision_loss)]
            let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
            x - 0.5
        };
        let mut shrank = false;
        for _ in 0..2000 {
            let mut e = Expansion::default();
            for k in 0..8 {
                let scale = 10f64.powi(4 * k - 16);
                let (x, y) = (next() * scale, next());
                e.add_expansion(&Expansion::product(x, y));
                e.add_expansion(&Expansion::product(-x, y + 1e-9 * next()));
            }
            let c = e.compressed();
            let mut diff = c.clone();
            diff.add_expansion(&e.negated());
            assert!(diff.components().is_empty(), "{e:?} compressed to {c:?}");
            assert!(c.components().len() <= e.components().len());
            assert!(
                c.components().windows(2).all(|w| w[0].abs() < w[1].abs()),
                "{c:?} is not increasing"
            );
            assert_eq!(c.estimate(), e.estimate(), "{e:?}");
            shrank |= c.components().len() < e.components().len();
        }
        assert!(shrank, "no draw had anything to compress");
    }

    /// **The filter answers the expansion's sign** ([`super::line_side`]):
    /// lines through or within a few ulps of a segment's line, far out
    /// and near, read the sign the exact expansion has, and a swapped
    /// segment reads the reverse.
    #[test]
    fn a_lines_side_of_a_segment_is_the_exact_sign() {
        use super::{line_side, triple_product};
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            #[allow(clippy::cast_precision_loss)]
            let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
            x - 0.5
        };
        let mut off_the_line = [0usize; 2];
        for k in 0..4000 {
            let far = 10f64.powi(k % 7 * 2);
            let p = [next(), next(), next()];
            let q = [next(), next(), next()];
            let s = next();
            // A point of the segment's line, nudged by an ulp or so.
            let on =
                [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * s + next() * 1e-16 * f64::from(k % 3));
            let dir = [next(), next(), next()];
            let o = [0, 1, 2].map(|i| on[i] - dir[i] * far);
            let mut exact = triple_product(dir, p, q);
            exact.add_expansion(&triple_product(dir, p, o).negated());
            exact.add_expansion(&triple_product(dir, o, q).negated());
            let want = exact
                .components()
                .last()
                .map_or(core::cmp::Ordering::Equal, |top| top.total_cmp(&0.0));
            let got = line_side(dir, o, p, q);
            assert_eq!(got, Some(want), "{dir:?} {o:?} {p:?} {q:?}");
            assert_eq!(line_side(dir, o, q, p), Some(want.reverse()));
            off_the_line[usize::from(want.is_eq())] += 1;
        }
        assert!(off_the_line[0] > 0, "every draw was on the line");
        // Small integers, many of them zero: the exact-zero reading
        // agrees with the expansion, a third of them at a far scale.
        let mut small = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            #[allow(clippy::cast_precision_loss)]
            let x = ((seed >> 40) % 4) as f64;
            x - 1.0
        };
        for k in 0..4000 {
            let scale = if k % 3 == 0 { 1e17 } else { 1.0 };
            let [dir, o, p, q] = [0; 4].map(|_| [small(), small(), small()]);
            let o = o.map(|x| x * scale);
            let mut exact = triple_product(dir, p, q);
            exact.add_expansion(&triple_product(dir, p, o).negated());
            exact.add_expansion(&triple_product(dir, o, q).negated());
            let want = exact
                .components()
                .last()
                .map_or(core::cmp::Ordering::Equal, |top| top.total_cmp(&0.0));
            assert_eq!(
                line_side(dir, o, p, q),
                Some(want),
                "{dir:?} {o:?} {p:?} {q:?}"
            );
        }
    }

    /// **The estimate sums from the smallest component**
    /// ([`Expansion::estimate`]): the nonadjacent expansion
    /// `2⁻¹⁰⁵ + 2⁻⁵³ + 1` lies just past the tie between `1` and
    /// `1 + 2⁻⁵²`, so it rounds up. Summed from the smallest the tail
    /// carries the sum past the tie; summed from the largest, `1 + 2⁻⁵³`
    /// ties to `1` and the tail is lost.
    #[test]
    fn the_estimate_sums_from_the_smallest() {
        let e = Expansion(vec![2f64.powi(-105), 2f64.powi(-53), 1.0]);
        assert_eq!(e.estimate(), 1.0 + 2f64.powi(-52), "{e:?}");
    }

    /// The residual is the real remainder, and it is what separates a
    /// pair whose real sum misses a target from one that hits it even
    /// though both round to the target.
    #[test]
    fn the_residual_separates_sums_a_rounded_compare_conflates() {
        let half_up = f64::from_bits(0.5f64.to_bits() + 1);
        assert_eq!(0.5 + half_up, 1.0, "the rounded sums agree");
        assert_ne!(
            two_sum(0.5, half_up),
            two_sum(0.0, 1.0),
            "the exact sums do not: the residual carries the missing 2⁻⁵³"
        );
        assert_eq!(
            two_sum(0.4, 0.6),
            two_sum(0.0, 1.0),
            "a pair whose real sum IS 1 agrees in both components"
        );
    }

    /// An overflowing head has a NaN residual, so the pair never
    /// compares equal — not even to itself.
    #[test]
    fn an_overflowing_head_carries_a_nan_residual() {
        let r = two_sum(1e308, 1.5e308);
        assert!(r.0.is_infinite(), "the head overflows");
        assert!(r.1.is_nan(), "so the residual is meaningless, and says so");
        assert_ne!(r, r, "a pair with a NaN component equals nothing");
    }

    /// Subnormal operands need no caveat: the identity is exact there.
    #[test]
    fn the_subnormal_range_is_exact() {
        let tiny = f64::from_bits(1);
        let (s, e) = two_sum(tiny, tiny * 3.0);
        assert_eq!((s, e), (tiny * 4.0, 0.0), "exact, with no residual left");
    }

    /// The expansion holds a sum the rounded one loses, and its last
    /// component carries the sign.
    #[test]
    fn an_expansion_keeps_a_sum_rounding_loses_and_its_sign() {
        use super::{Expansion, triple_product};
        let mut e = Expansion::default();
        for x in [1.0, 1e-30, -1.0] {
            e.add(x);
        }
        assert_eq!(e.components(), &[1e-30], "1 + 1e-30 − 1 is 1e-30, exactly");
        let tiny = 1e-20;
        let det = triple_product([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [tiny, tiny, tiny]);
        assert_eq!(
            det.components().last().copied(),
            Some(tiny),
            "the z of r, exactly"
        );
        let flat = triple_product([0.1, 0.2, 0.3], [0.2, 0.4, 0.6], [0.3, 0.5, 0.7]);
        assert!(
            flat.components().iter().all(|c| c.abs() < 1e-17),
            "two parallel rows: zero up to their own rounded inputs, {flat:?}"
        );
    }

    /// **A depressed quartic's `Δ` and `D` are read to their own
    /// digits** ([`crate::Real::quartic_sign_algebra`]). Each fixture is
    /// `(y² − 2a y + a² ± δ²)(y² + 2a y + c)`: a pair `δ` apart (or `δ`
    /// off the real line) at `a`, and two more, at a spread of 1 m to
    /// 1000 km, `δ` from a millionth of it down to a trillionth. At `f64`
    /// each value is the exact one's rounding, within `2u` of it; the
    /// plain formula, on the same coefficients, is off by more than a
    /// thousandth of `Δ` itself somewhere, and with the wrong sign
    /// somewhere, so a value read off it would fail the first assertion
    /// and certify a count the coefficients do not have. At `Interval`,
    /// stated points enclose the exact value.
    #[test]
    #[allow(clippy::panic)]
    fn a_quartics_sign_algebra_keeps_its_digits() {
        use crate::test_support::RawEnds as _;
        use crate::{Interval, Real};
        let u = f64::EPSILON / 2.0;
        let (mut plain_worst, mut plain_flips, mut fixtures) = (0.0f64, 0, 0);
        for spread in [1.0, 1e3, 1e6] {
            for gap in [1e-6, 1e-9, 1e-12] {
                for (a, c) in [(0.31, -0.57), (-0.12, 0.08), (0.45, 0.2)] {
                    for pair in [1.0, -1.0] {
                        let (a, c, delta) = (a * spread, c * spread * spread, gap * spread);
                        let m = a * a + pair * delta * delta;
                        let (p, q, s) = (c + m - 4.0 * a * a, 2.0 * a * (m - c), m * c);
                        let Some([disc, depth]) = super::quartic_sign_algebra(p, q, s) else {
                            panic!("({p:e}, {q:e}, {s:e}): its digits fit an expansion");
                        };
                        let got = f64::quartic_sign_algebra(p, q, s);
                        let plain = crate::real::plain_quartic_sign_algebra(p, q, s);
                        let enclosed = Interval::quartic_sign_algebra(
                            Interval::from_f64(p),
                            Interval::from_f64(q),
                            Interval::from_f64(s),
                        );
                        for (i, exact) in [disc, depth].iter().enumerate() {
                            let want = exact.estimate();
                            let off = |x: f64| {
                                let mut gap = exact.clone();
                                gap.add(-x);
                                gap.estimate().abs()
                            };
                            assert!(
                                off(got[i]) <= 2.0 * u * want.abs(),
                                "({p:e}, {q:e}, {s:e}) part {i}: {} for exact {want:e}",
                                got[i]
                            );
                            assert!(
                                enclosed[i].lo() <= want && want <= enclosed[i].hi(),
                                "({p:e}, {q:e}, {s:e}) part {i}: {:?} misses {want:e}",
                                enclosed[i]
                            );
                            if i == 0 && want != 0.0 {
                                plain_worst = plain_worst.max(off(plain[0]) / want.abs());
                                plain_flips += usize::from(plain[0].signum() != want.signum());
                            }
                        }
                        fixtures += 1;
                    }
                }
            }
        }
        assert_eq!(fixtures, 54, "every fixture read");
        assert!(
            plain_worst > 1e-3 && plain_flips > 0,
            "the plain formula is off by {plain_worst:e} of Δ with {plain_flips} sign flips: \
             the fixtures do not cancel"
        );
    }

    test_utils::gated_to!["crates/geom-core/src/exact.rs"];

    /// **A product formed through a prefix below the least subnormal is
    /// not read as exact.** `p⁴` is formed before `p⁴s`: at
    /// `p = 3·2⁻²⁷⁰`, `p⁴`'s lowest bit is `2⁻¹⁰⁸⁰`, past the subnormals,
    /// while `p⁴s` at `s = 64` would be in range; read as exact it was off
    /// the exact `Δ` by 1.3e-321. So is `u_ref·n` before `A = a·(u_ref·n)`
    /// in [`super::kept_exactly`], whose square alone is checked
    /// otherwise.
    #[test]
    fn a_prefix_below_the_least_subnormal_is_not_kept() {
        use crate::Real;
        let p = 3.0 * 2f64.powi(-270);
        assert!(super::quartic_sign_algebra(p, 0.0, 64.0).is_none());
        // `Δ` is its leading `256·64³` and `D` its `64²`, each to its last
        // bit.
        assert_eq!(
            f64::quartic_sign_algebra(p, 0.0, 64.0),
            [256.0 * 64.0 * 64.0 * 64.0, 4096.0]
        );
        let p = -3.0 * 2f64.powi(-270);
        assert!(super::quartic_sign_algebra(p, 2f64.powi(-60), 2f64.powi(200)).is_none());
        let fine = 3.0 * 2f64.powi(-600);
        let curve = crate::StoredHarmonic {
            at: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            u_ref: [fine, 1.0, 0.0],
            semi: (2f64.powi(700), 0.0),
            phase: (0.0, 0.0),
        };
        assert!(
            !super::kept_exactly(curve, [0.0; 3], [fine, 0.0, 1.0]),
            "u_ref·n's lowest bit is 2⁻¹²⁰⁰"
        );
    }

    /// **`B`'s prefix `axis·(u_ref·n)` below the least subnormal is not
    /// kept**: `triple_product` forms it before `b` scales it, and only
    /// `B²` and `u_ref·n` were checked otherwise.
    #[test]
    fn a_triple_prefix_below_the_least_subnormal_is_not_kept() {
        let t = 3.0 * 2f64.powi(-500);
        let curve = crate::StoredHarmonic {
            at: [0.0; 3],
            axis: [3.0 * 2f64.powi(-100), 0.0, 1.0],
            u_ref: [0.0, t, 0.0],
            semi: (2f64.powi(700), 2f64.powi(700)),
            phase: (0.0, 0.0),
        };
        // w·(u·n) = 27·2⁻¹¹⁰⁰ rounds to nothing; B's exact value is 27·2⁻⁴⁰⁰.
        assert!(!super::kept_exactly(curve, [0.0; 3], [0.0, 0.0, t]));
    }

    /// **A quartic is read past the subnormals too, and only an overflow
    /// is poison**: `256s³` and `−27q̂⁴` with a power of two under the
    /// least subnormal keep their signs, and a coefficient of 1e-66, or of
    /// the least subnormal, beside coefficients of size one leaves `Δ` and
    /// `D` what they are without it. Red where a reading past the
    /// expansions' range is poison.
    #[test]
    fn a_quartic_past_the_subnormals_is_read_and_an_overflow_is_poison() {
        use crate::Real;
        let at = |p: f64, q: f64, s: f64| f64::quartic_sign_algebra(p, q, s);
        // `2f64.powi(-1074)` is zero (it inverts an overflowing `2¹⁰⁷⁴`): the
        // least subnormal by its bits.
        let least = f64::from_bits(1);
        assert_eq!(at(0.0, 0.0, 2f64.powi(-358))[0], 256.0 * least);
        assert!(at(0.0, 0.0, 2f64.powi(-400))[0] > 0.0, "s³");
        assert!(at(0.0, 2f64.powi(-400), 0.0)[0] < 0.0, "q̂⁴");
        let (p, s) = (-2.125, 0.87890625);
        for tiny in [7.384269046034616e-67, -1e-200, least] {
            assert!(super::quartic_sign_algebra(p, tiny, s).is_none());
            let (got, want) = (at(p, tiny, s), at(p, 0.0, s));
            for i in 0..2 {
                assert!((got[i] - want[i]).abs() <= 2.0 * f64::EPSILON * want[i].abs());
            }
        }
        assert!(at(1.0, 1.0, f64::MAX)[0].is_nan(), "overflow");
        assert!(at(f64::NAN, 1.0, 1.0)[0].is_nan(), "no real coefficient");
    }

    /// **The dyadic readings hold on ordinary inputs**, where every term
    /// counts: each part of the quartic's signs within a rounding or two
    /// of the expansions' reading, and the belly within `8u` of the exact
    /// one, on both sides of its axes, held at its centre and on its arc.
    /// Red with a term of the belly's body dropped or read with another
    /// factor. The quartic's two readings share one body, so here they tie
    /// their arithmetic; its terms are held by
    /// `a_quartics_sign_algebra_matches_an_integer_oracle`.
    #[test]
    #[allow(clippy::panic)]
    fn a_dyadic_reading_is_the_expansions_on_ordinary_inputs() {
        use crate::test_support::stored_belly::within;
        for (p, q, s) in [(1.5, 1.25, 0.75), (-2.5, 0.875, 1.25), (-1.0, -3.0, -2.0)] {
            let (Some(want), Some(got)) = (
                super::quartic_sign_algebra(p, q, s),
                super::quartic_sign_algebra_dyadic(p, q, s),
            ) else {
                panic!("({p}, {q}, {s}): both readings answer");
            };
            for (want, got) in want.map(|e| e.estimate()).into_iter().zip(got) {
                assert!((got - want).abs() <= 2.0 * f64::EPSILON * want.abs());
            }
        }
        for phase in [(0.0, 0.0), (0.6, 0.8)] {
            for n in [[0.48, 0.6, 0.64], [0.0, 0.6, 0.8], [0.8, 0.0, -0.6]] {
                let curve = crate::StoredHarmonic {
                    at: [0.1, 0.2, 0.3],
                    axis: [0.0, 0.0, 1.0],
                    u_ref: [1.0, 0.0, 0.0],
                    semi: (2.0, 0.75),
                    phase,
                };
                let o = [0.4, -0.2, 0.7];
                let Some(got) = super::harmonic_belly_dyadic(curve, o, n) else {
                    panic!("{n:?} {phase:?}: finite data has a belly");
                };
                let slack = 8.0 * (f64::EPSILON / 2.0) * got.abs();
                assert!(
                    within(curve, o, n, (got - slack, got + slack)),
                    "{n:?} {phase:?}: {got:e}"
                );
            }
        }
    }

    /// **A belly whose square overflows is read, and one with no height
    /// at all is zero**: the two exits of the exact reading no turned
    /// frame reaches. Red with either answering poison.
    #[test]
    fn a_belly_whose_square_overflows_is_read_and_a_flat_one_is_zero() {
        use crate::Real;
        let curve = |a: f64| crate::StoredHarmonic {
            at: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            u_ref: [1.0, 0.0, 0.0],
            semi: (a, a),
            phase: (0.0, 0.0),
        };
        let far = 2f64.powi(600);
        assert_eq!(
            f64::harmonic_belly(curve(far), [0.0; 3], [1.0, 0.0, 0.0]),
            far
        );
        assert_eq!(
            f64::harmonic_belly(curve(1.0), [0.0; 3], [0.0, 0.0, 1e-300]),
            0.0
        );
    }

    /// **A quartic's `Δ` and `D` against an integer oracle** (a
    /// counterexample search: the seed varies). Near-repeated-root
    /// integer quartics `(y² − 2a y + a² ± δ²)(y² + 2a y + c)`, their
    /// `Δ` and `D` exact in `i128`, rescaled by `2^(2k)`, `2^(3k)`,
    /// `2^(4k)` (`Δ` scales by `2^(12k)` and `D` by `2^(4k)`, exactly) at
    /// `k` = −80, 0 and 60: the `f64` reading has the oracle's sign, is
    /// zero exactly where it is, and is within `3u` of the oracle's own
    /// rounding (its own `2u`, and the oracle's one rounding to `f64`).
    #[test]
    fn a_quartics_sign_algebra_matches_an_integer_oracle() {
        use crate::Real;
        use test_utils::fuzz;
        let mut rng = fuzz::start("exact::quartic_sign_algebra::integer_oracle");
        let u = f64::EPSILON / 2.0;
        let int = |rng: &mut fuzz::Rng, bound: usize| {
            i128::try_from(rng.below(2 * bound + 1)).unwrap_or(0)
                - i128::try_from(bound).unwrap_or(0)
        };
        let mut checked = 0usize;
        for _ in 0..fuzz::scaled(3_000) {
            let a = int(&mut rng, 1 << 9);
            let c = int(&mut rng, 1 << 18);
            let delta = int(&mut rng, 4);
            let sign = if rng.below(2) == 0 { 1 } else { -1 };
            let m = a * a + sign * delta * delta;
            let (p, q, s) = (c + m - 4 * a * a, 2 * a * (m - c), m * c);
            let disc = 256 * s * s * s - 128 * p * p * s * s + 144 * p * q * q * s
                - 27 * q * q * q * q
                + 16 * p * p * p * p * s
                - 4 * p * p * p * q * q;
            let depth = 64 * s - 16 * p * p;
            #[allow(clippy::cast_precision_loss)]
            let f = |x: i128| x as f64;
            for k in [-80i32, 0, 60] {
                let scale = |e: i32| 2f64.powi(e * k);
                let got =
                    f64::quartic_sign_algebra(f(p) * scale(2), f(q) * scale(3), f(s) * scale(4));
                for (part, (exact, e)) in [(disc, 12), (depth, 4)].into_iter().enumerate() {
                    let want = f(exact) * scale(e);
                    let ok = if exact == 0 {
                        got[part] == 0.0
                    } else {
                        got[part].signum() == want.signum()
                            && (got[part] - want).abs() <= 3.0 * u * (1.0 + u) * want.abs()
                    };
                    assert!(
                        ok,
                        "(a, c, δ, ±) = ({a}, {c}, {delta}, {sign}) at k = {k}, part {part}: \
                         {} against {want:e}; {}",
                        got[part],
                        fuzz::replay()
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 0, "the oracle read nothing; {}", fuzz::replay());
    }
}
