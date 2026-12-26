//! **A NURBS point to a few ulps, with its error bounded.** The
//! midpoint of the first-order box (`NurbsBoxes::first_order_box`,
//! under [`super::enclose::NurbsBoxes::rect_box`]) read where the
//! window's net, weights, knots and parameters are all points: the
//! rational sum evaluated in double-double arithmetic (error-free
//! transformations, `hi + lo` carrying about 106 bits), each value
//! carrying an a-priori bound on its distance from the exact value of
//! the same expression over the stored numbers. The enclosure handed
//! back is that value widened by its bound and rounded outward to
//! `f64`: a few ulps of the point, where interval arithmetic over the
//! same sum is as wide as its terms' rounding (`p²` of them).
//!
//! # The bounds
//!
//! A value `x` stands for the reals within `x.err` of its double-double
//! value. A sum or product is [`Dd`]'s, whose own error is at most
//! `3u² + 13u³` relative for a sum and `4u²` for a product (`u = 2⁻⁵³`;
//! the bounds [`Dd`] cites), taken here as `4u²` and `5u²`. The inputs'
//! bounds propagate as first-order terms plus their product. Every bound
//! is formed in `f64` and then raised by [`up`], which covers the
//! rounding of the bound's own arithmetic.
//!
//! The double-word bounds assume no underflow: a nonzero leading part
//! below `2⁻⁹⁰⁰`, or any value that is not finite, poisons the bound to
//! infinity, and the reading is `None` (the interval readings stand
//! alone).

use geom_core::canonical_form::{Constants, FormTerm};
use geom_core::exact::Dd;
use geom_core::{Bounds as _, Interval};

/// The unit roundoff, `2⁻⁵³`.
// bare-rounding: exact-arith — an error-free transformation, computing exactly.
const U: f64 = f64::EPSILON / 2.0;

/// The smallest leading part a bound is trusted at.
const FLOOR: f64 = 7.888_609_052_210_118e-271; // 2⁻⁹⁰⁰

/// A bound formed in `f64` raised past its own rounding: at most a few
/// roundings went into it, each at most `u` relative.
fn up(x: f64) -> f64 {
    x * (1.0 + 8.0 * U) + f64::from_bits(1)
}

/// A double-word value and its error bound (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ErrorBounded {
    value: Dd,
    err: f64,
}

impl ErrorBounded {
    /// An exact `f64`.
    pub(crate) fn exact(x: f64) -> Self {
        Self::checked(Dd::of(x), 0.0)
    }

    /// Every real `i` holds: its middle, and how far its ends are from it.
    /// Poisoned where `i` does not certify, so nothing computed from it has
    /// an enclosure.
    pub(crate) fn within(i: Interval) -> Self {
        let Some(ends) = i.ends() else {
            return Self::checked(Dd::of(0.0), f64::INFINITY);
        };
        let mid = geom_core::bracket_mid(ends.pair());
        let err = Dd::difference(ends.hi(), mid)
            .hi()
            .max(Dd::difference(mid, ends.lo()).hi());
        Self::checked(Dd::of(mid), if err > 0.0 { up(err) } else { err })
    }

    /// The value the bound is about, exactly.
    #[cfg(test)]
    pub(in crate::ssi) fn middle(self) -> geom_core::exact::Dyadic {
        use geom_core::test_support::exact;
        exact(self.value.hi()).plus(&exact(self.value.lo()))
    }

    /// `a − b`, exactly.
    pub(crate) fn difference(a: f64, b: f64) -> Self {
        Self::checked(Dd::difference(a, b), 0.0)
    }

    /// The value with its bound poisoned where the double-word bounds
    /// do not hold (module docs).
    fn checked(value: Dd, err: f64) -> Self {
        let hi = value.hi();
        let trusted = hi.is_finite()
            && value.lo().is_finite()
            && err.is_finite()
            && (hi == 0.0 || hi.abs() >= FLOOR);
        Self {
            value,
            err: if trusted { err } else { f64::INFINITY },
        }
    }

    /// `|hi| + |lo|`, at least the value's magnitude.
    fn magnitude(self) -> f64 {
        up(self.value.hi().abs() + self.value.lo().abs())
    }

    /// The sum ([`Dd`]'s, at most `3u² + 13u³` relative).
    pub(crate) fn add(self, y: Self) -> Self {
        let z = Self::checked(self.value + y.value, 0.0);
        let err = up(self.err + y.err + 4.0 * U * U * z.magnitude());
        Self::checked(z.value, err.max(z.err))
    }

    pub(crate) fn sub(self, y: Self) -> Self {
        self.add(-y)
    }

    /// The product ([`Dd`]'s, at most `4u²` relative).
    pub(crate) fn mul(self, y: Self) -> Self {
        let z = Self::checked(self.value * y.value, 0.0);
        let err = up(self.magnitude() * y.err
            + y.magnitude() * self.err
            + self.err * y.err
            + 5.0 * U * U * z.magnitude());
        Self::checked(z.value, err.max(z.err))
    }

    /// The quotient: `q₀ = hi/y.hi`, the remainder `r = self − q₀·y`
    /// (tracked), `q₁ = r.hi/y.hi`, the pair `q₀ + q₁`. Its distance
    /// from `self/y` over the stored values is `|r − q₁·y|/|y|` with
    /// `|r.hi − q₁·y.hi| ≤ u·|r.hi|`; the operands' own bounds add
    /// `(e_x + |x/y|·e_y)/(|y| − e_y)`. Poisoned where `|y| − e_y` is
    /// not positive.
    ///
    /// As `e_y` approaches `|y|` the bound grows without limit, though it
    /// stays finite and sound: a divisor known only to within its own
    /// size yields a reading too wide to tighten anything, and the
    /// interval readings it is met with stand. In this module the
    /// divisors are knot differences (exact) and the weight sum, whose
    /// bound is `u²` of it. The bound also counts `e_y` twice: `r.err`
    /// carries `|q₀|·e_y` from the remainder's product, and the carried
    /// term adds `|x/y|·e_y` again. That slack is sound, and it is why
    /// no row isolates the `u·|r.hi|` term or [`up`].
    pub(crate) fn div(self, y: Self) -> Self {
        let (x, w) = (self.value, y.value);
        let q0 = x.hi() / w.hi();
        let r = self.sub(y.mul(Self::exact(q0)));
        let q1 = r.value.hi() / w.hi();
        let z = Self::checked(Dd::sum(q0, q1), 0.0);
        let below = w.hi().abs() - w.lo().abs() - y.err;
        let below = below * (1.0 - 8.0 * U);
        // A NaN is not positive either.
        if below.is_nan() || below <= 0.0 {
            return Self::checked(z.value, f64::INFINITY);
        }
        let own = up(U * r.value.hi().abs() + r.value.lo().abs() + q1.abs() * w.lo().abs() + r.err)
            / below;
        let carried = up(self.err + z.magnitude() * y.err) / below;
        Self::checked(z.value, up(own + carried).max(z.err))
    }

    /// The reals the value stands for, rounded outward to `f64`; `None`
    /// where its bound is poisoned.
    pub(crate) fn enclosure(self) -> Option<Interval> {
        if !self.err.is_finite() {
            return None;
        }
        let r = up(self.value.lo().abs() + self.err);
        let hi = self.value.hi();
        let (lo, hi) = ((hi - r).next_down(), (hi + r).next_up());
        (lo.is_finite() && hi.is_finite()).then(|| Interval::from_bounds(lo, hi))
    }
}

impl core::ops::Neg for ErrorBounded {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            value: -self.value,
            err: self.err,
        }
    }
}

/// A coordinate at a point: a canonical form over it is the form's value
/// there, with its bound.
impl FormTerm<Self> for ErrorBounded {
    fn plus(&self, other: &Self) -> Self {
        self.add(*other)
    }

    fn minus(&self, other: &Self) -> Self {
        self.sub(*other)
    }

    fn times(&self, other: &Self) -> Self {
        self.mul(*other)
    }

    fn squared(&self) -> Self {
        self.mul(*self)
    }

    fn scaled(&self, c: Self) -> Self {
        c.mul(*self)
    }
}

impl Constants<Self> for ErrorBounded {
    fn raised(&self, c: Self) -> Self {
        self.add(c)
    }
}

/// The `p + 1` B-spline basis values of degree `p` at `u` on span `s`
/// of the knot list `knots` (Cox–de Boor, as `geom_core`'s basis row):
/// every knot difference and `u` minus a knot exact, the rest
/// double-word. `None` for a span whose knots leave the list.
fn basis(knots: &[f64], s: usize, p: usize, u: f64) -> Option<Vec<ErrorBounded>> {
    if s < p || s + p >= knots.len() {
        return None;
    }
    let mut n = vec![ErrorBounded::exact(0.0); p + 1];
    n[0] = ErrorBounded::exact(1.0);
    for j in 1..=p {
        let mut saved = ErrorBounded::exact(0.0);
        for r in 0..j {
            let den = ErrorBounded::difference(knots[s + r + 1], knots[s + r + 1 - j]);
            let temp = n[r].div(den);
            let right = ErrorBounded::difference(knots[s + r + 1], u);
            let left = ErrorBounded::difference(u, knots[s + 1 + r - j]);
            n[r] = saved.add(right.mul(temp));
            saved = left.mul(temp);
        }
        n[j] = saved;
    }
    Some(n)
}

/// One span cell of a NURBS surface: its knot lists, span indices and
/// degrees, and its window of points, `(p_u + 1)·(p_v + 1)` row-major in
/// `u`, each a Cartesian point and its weight.
pub(crate) struct PointCell<'a> {
    pub(crate) knots: (&'a [f64], &'a [f64]),
    pub(crate) spans: (usize, usize),
    pub(crate) degrees: (usize, usize),
    pub(crate) window: &'a [([f64; 3], f64)],
}

/// The cell's point at `(u, v)`, its [`ErrorBounded::enclosure`] a few
/// ulps wide (module docs); `None` where the cell is malformed. A bound
/// may be poisoned.
pub(crate) fn nurbs_point(cell: &PointCell<'_>, (u, v): (f64, f64)) -> Option<[ErrorBounded; 3]> {
    let (pu, pv) = cell.degrees;
    if cell.window.len() != (pu + 1) * (pv + 1) {
        return None;
    }
    let bu = basis(cell.knots.0, cell.spans.0, pu, u)?;
    let bv = basis(cell.knots.1, cell.spans.1, pv, v)?;
    let zero = ErrorBounded::exact(0.0);
    let (mut num, mut den) = ([zero; 3], zero);
    for (i, bui) in bu.iter().enumerate() {
        for (j, bvj) in bv.iter().enumerate() {
            let (point, weight) = cell.window[i * (pv + 1) + j];
            let cw = bui.mul(*bvj).mul(ErrorBounded::exact(weight));
            for (n, x) in num.iter_mut().zip(point) {
                *n = n.add(cw.mul(ErrorBounded::exact(x)));
            }
            den = den.add(cw);
        }
    }
    Some(num.map(|n| n.div(den)))
}

/// `a · b`.
pub(crate) fn dot(a: &[ErrorBounded; 3], b: &[ErrorBounded; 3]) -> ErrorBounded {
    a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
}

/// **The rotation a stored `f64` frame stands for**, by columns: the
/// polar factor `M(MᵀM)^(−1/2)` of the stored columns `m`, which
/// [`geom_core::Real::enclose_rotation`] encloses in intervals. It is
/// `M − ½·M·G` to within `(3/8)/(1 − η)·aᵣ·sⱼ` at row `r` of column `j`
/// (that door's bound, derived in its implementation for
/// [`Interval`]), with `G = MᵀM − I`, `η` its norm, `sⱼ` its row
/// sums and `aᵣ = Σₗ |Mᵣₗ|·sₗ`. `None` for columns that are not a frame's
/// to rounding (`η` past 2⁻²⁰), which the intervals alone then read.
pub(crate) fn rotation(m: &[[f64; 3]; 3]) -> Option<[[ErrorBounded; 3]; 3]> {
    let e = m.map(|c| c.map(ErrorBounded::exact));
    let one = ErrorBounded::exact(1.0);
    let g: [[ErrorBounded; 3]; 3] = core::array::from_fn(|i| {
        core::array::from_fn(|j| {
            let d = dot(&e[i], &e[j]);
            if i == j { d.sub(one) } else { d }
        })
    });
    let size = |x: ErrorBounded| up(x.magnitude() + x.err);
    // Each sum below is of a few terms; the last `up` of each covers it.
    let sums = g.map(|row| up(size(row[0]) + size(row[1]) + size(row[2])));
    // The Frobenius norm is at most the sum of every entry's size.
    let eta = up(sums[0] + sums[1] + sums[2]);
    if eta.is_nan() || eta > 9.536_743_164_062_5e-7 {
        return None;
    }
    let lever = up(0.375 / (1.0 - eta));
    let half = ErrorBounded::exact(-0.5);
    Some(core::array::from_fn(|j| {
        core::array::from_fn(|r| {
            let reach = up((0..3).map(|l| m[l][r].abs() * sums[l]).sum());
            let mg = dot(&[e[0][r], e[1][r], e[2][r]], &g[j]);
            let x = e[j][r].add(half.mul(mg));
            ErrorBounded::checked(x.value, up(x.err + up(lever * reach * sums[j])))
        })
    }))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
mod tests {
    use core::cmp::Ordering;

    use geom_core::exact::Dyadic;

    use super::{ErrorBounded, PointCell, nurbs_point};

    use geom_core::test_support::RawEnds as _;

    /// **The double-word blocks enclose the exact results.** Sums,
    /// products and quotients of drawn `f64`s against the same
    /// operations in exact rationals (`i128` over a power of two for the
    /// sums and products, cross-multiplied for the quotients), each a
    /// few ulps wide (plus `2⁻⁹⁶` where the result cancels, and the
    /// smallest normal at a zero quotient, whose ends are subnormal
    /// pads). The
    /// operations here are exact or nearly so; the rounding bounds are
    /// held by [`a_cancelled_sum_of_products_keeps_its_rounding_bound`].
    #[test]
    fn the_blocks_enclose_the_exact_results() {
        let mut rng = test_utils::fuzz::start("compensated-blocks");
        for _ in 0..test_utils::fuzz::scaled(2000) {
            // Integers below 2²⁰ scaled by 2⁻²⁰: every exact sum and
            // product is an i128 over 2⁻⁴⁰.
            let a = (rng.range(-1.0, 1.0) * 1_048_576.0).round();
            let b = (rng.range(-1.0, 1.0) * 1_048_576.0).round();
            let scale = 2.0_f64.powi(-20);
            let (x, y) = (
                ErrorBounded::exact(a * scale),
                ErrorBounded::exact(b * scale),
            );
            // (x + y)·y − x, exactly, over 2⁻⁶⁰.
            let exact = ((a as i128 + b as i128) * b as i128) - (a as i128) * (1 << 20);
            let got = x.add(y).mul(y).sub(x).enclosure().expect("finite");
            let want = exact as f64 * 2.0_f64.powi(-40);
            assert!(
                got.lo() <= want && want <= got.hi(),
                "{a}, {b}: {got:?} misses {want:e}"
            );
            assert!(
                got.hi() - got.lo() <= 8.0 * f64::EPSILON * want.abs() + RESOLUTION,
                "{a}, {b}: {got:?} is wide"
            );
            if b != 0.0 {
                // x / y = a / b: the enclosure's ends bracket it,
                // checked by cross-multiplication in exact arithmetic
                // where the ends are dyadics with few enough bits.
                let q = x.div(y).enclosure().expect("finite");
                // `end·b` against `a` in exact integers: `end = m·2^e`.
                // Arbitrary precision: an end of `0/b`'s enclosure is a
                // subnormal pad, `e` near −1074, past any fixed width.
                let check = |end: f64, below: bool| {
                    let diff = dy(end).times(&dy(b)).minus(&dy(a));
                    let sign = if b > 0.0 { diff } else { diff.negated() };
                    if below {
                        sign.sign() != Ordering::Greater
                    } else {
                        sign.sign() != Ordering::Less
                    }
                };
                assert!(
                    check(q.lo(), true) && check(q.hi(), false),
                    "{a}/{b}: {q:?}"
                );
                // A zero quotient's ends are subnormal pads.
                assert!(
                    q.hi() - q.lo() <= 8.0 * f64::EPSILON * (a / b).abs() + f64::MIN_POSITIVE,
                    "{a}/{b}: {q:?} is wide"
                );
            }
        }
    }

    use geom_core::test_support::exact as dy;

    /// `Σ terms`, exactly.
    fn sum(terms: &[Dyadic]) -> Dyadic {
        terms.iter().fold(Dyadic::zero(), |acc, t| acc.plus(t))
    }

    /// **A sum of double-words keeps its own rounding bound.** Two exact
    /// differences `a₁ − b₁` and `a₂ − b₂` with `b` drawn at `2⁻⁵⁴` to
    /// `2⁻¹⁰⁴` of `a` (so each low part is nonzero), summed: the
    /// double-word sum rounds at `u²` of its value, and its `hi + lo`
    /// stays within its bound of the exact sum, checked in exact
    /// big-integer arithmetic. The bound itself is checked rather than
    /// [`ErrorBounded::enclosure`], whose `|lo|` widening (about `u` of the value)
    /// would cover a `u²` term dropped. Red with the sum's `4u²` term
    /// dropped.
    #[test]
    fn a_double_word_sum_keeps_its_own_rounding_bound() {
        let mut rng = test_utils::fuzz::start("compensated-sum");
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let draw = |rng: &mut test_utils::fuzz::Rng| {
                let a = rng.range(-1.0, 1.0);
                let b = a * rng.range(0.5, 1.0) * 2.0_f64.powi(-54 - rng.below(51) as i32);
                (a, b)
            };
            let ((a1, b1), (a2, b2)) = (draw(&mut rng), draw(&mut rng));
            let s = ErrorBounded::difference(a1, b1).add(ErrorBounded::difference(a2, b2));
            let exact = sum(&[dy(a1), dy(b1).negated(), dy(a2), dy(b2).negated()]);
            // `|exact − (hi + lo)| ≤ err`, exactly: the bound itself, which
            // the enclosure's `|lo|` widening would otherwise swamp.
            let gap = sum(&[
                exact,
                dy(s.value.hi()).negated(),
                dy(s.value.lo()).negated(),
            ])
            .abs()
            .minus(&dy(s.err));
            assert!(
                gap.sign() != Ordering::Greater,
                "{a1}, {b1}, {a2}, {b2}: the sum is off by more than its bound {:e}; {}",
                s.err,
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A cancelled sum of products keeps its rounding bound.**
    /// `a·b·c + d·e·f` of drawn 53-bit numbers less its `f64` rounding:
    /// the double-word products and their sum round at `u²` of their
    /// values, the difference cancels to about `u` of them, so the
    /// rounding bounds are what keep the exact value inside. Checked in
    /// exact big-integer arithmetic.
    #[test]
    fn a_cancelled_sum_of_products_keeps_its_rounding_bound() {
        let mut rng = test_utils::fuzz::start("compensated-cancellation");
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let [a, b, c, d, e, f] = [0.0; 6].map(|_| rng.range(-1.0, 1.0));
            // `a·b·c + d·e·f` less its `f64` rounding: both products
            // and their sum round in double-word, and the difference
            // cancels to about `u` of them.
            let near = (a * b) * c + (d * e) * f;
            let got = ErrorBounded::exact(a)
                .mul(ErrorBounded::exact(b))
                .mul(ErrorBounded::exact(c))
                .add(
                    ErrorBounded::exact(d)
                        .mul(ErrorBounded::exact(e))
                        .mul(ErrorBounded::exact(f)),
                )
                .sub(ErrorBounded::exact(near))
                .enclosure()
                .expect("trusted");
            let [xa, xb, xc, xd, xe, xf] = [a, b, c, d, e, f].map(dy);
            let exact = sum(&[
                xa.times(&xb).times(&xc),
                xd.times(&xe).times(&xf),
                dy(near).negated(),
            ]);
            assert!(
                dy(got.lo()) <= exact && exact <= dy(got.hi()),
                "{a}, {b}, {c}, {d}, {e}, {f}: {got:?} misses the exact value; {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A stored frame's rotation is its polar factor, to double-word
    /// resolution**: a frame rounded off rigid (by `2⁻⁵³` of its entries)
    /// against its polar factor worked out to 80 digits, whose nearest
    /// double-words are below (`geom-core`'s
    /// `polar_enclosure_contains_the_polar_factor`, its first case). Red
    /// against the stored columns taken as the rotation, and against the
    /// correction added in place of taken away.
    #[test]
    fn a_stored_frames_rotation_is_its_polar_factor() {
        let stored = [
            [
                0.912_550_118_850_116_2,
                0.397_310_876_097_922_65,
                -0.096_934_763_222_179_63,
            ],
            [
                -0.330_249_328_532_449_15,
                0.855_712_849_467_326_7,
                0.398_360_264_409_459_7,
            ],
            [
                0.241_221_188_104_414_48,
                -0.331_511_066_166_439_4,
                0.912_092_512_532_958_6,
            ],
        ];
        let polar = [
            [
                (0.912_550_118_850_116_2, -3.735_096_477_162_817e-19),
                (0.397_310_876_097_922_65, -9.725_113_940_134_392e-18),
                (-0.096_934_763_222_179_62, -3.405_261_525_450_975_7e-18),
            ],
            [
                (-0.330_249_328_532_449_15, -1.277_325_676_294_998_6e-17),
                (0.855_712_849_467_326_7, 1.904_019_607_697_056_4e-17),
                (0.398_360_264_409_459_7, -6.668_885_206_506_417e-19),
            ],
            [
                (0.241_221_188_104_414_5, -1.105_891_473_396_458_8e-17),
                (-0.331_511_066_166_439_4, -6.015_646_458_024_062e-18),
                (0.912_092_512_532_958_6, 1.657_412_085_692_033_5e-18),
            ],
        ];
        let got = super::rotation(&stored).expect("a frame to rounding");
        for (got, want) in got.iter().flatten().zip(polar.iter().flatten()) {
            let gap = sum(&[
                dy(got.value.hi()),
                dy(got.value.lo()),
                dy(want.0).negated(),
                dy(want.1).negated(),
            ]);
            // The reference is itself rounded, at `2⁻¹⁰⁶` of an entry.
            let allowed = got.err + 2.0_f64.powi(-106);
            assert!(
                gap.abs().minus(&dy(allowed)).sign() != Ordering::Greater,
                "{got:?} misses {want:?} by more than its bound"
            );
            assert!(got.err <= 1e-30, "{got:?} is wide");
        }
        let skew = [[1.0, 0.0, 0.0], [1e-3, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(super::rotation(&skew).is_none(), "no frame's columns");
    }

    /// The double-word bounds' absolute floor on these rows: `16u²` of
    /// terms near one (a sum of nine products, each with its own
    /// double-word error, and the basis's divisions before them).
    const RESOLUTION: f64 = 1.262_177_448_353_619e-29; // 2⁻⁹⁶

    /// **A point is enclosed a few ulps wide.** The biquadratic of
    /// `one_arc`'s touch wall, `z = (x − ½)² + y − ¼` on dyadic control,
    /// read at `(½ ∓ 2⁻ᵏ, ¼)` where its exact height is `2⁻²ᵏ`: the
    /// enclosure holds it and is within four ulps of it plus `2⁻⁹⁶`
    /// (the double-word floor on terms near `¼`) wide, where the
    /// interval sum over the same terms is about `2⁻⁵⁵` wide whatever
    /// `k`, and the lane's `f64` evaluation misses it (`one_arc`'s
    /// `a_point_windows_box_encloses_the_exact_point`).
    #[test]
    fn a_dyadic_point_is_enclosed_a_few_ulps_wide() {
        let knots = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let window: Vec<([f64; 3], f64)> = (0..9)
            .map(|i| {
                let (a, b) = (i / 3, i % 3);
                let z = [0.25, -0.25, 0.25][a] + [-0.25, 0.25, 0.75][b];
                ([0.5 * f64::from(a as u8), 0.5 * f64::from(b as u8), z], 1.0)
            })
            .collect();
        let cell = PointCell {
            knots: (&knots, &knots),
            spans: (2, 2),
            degrees: (2, 2),
            window: &window,
        };
        for k in 20..=40 {
            let h = 2.0_f64.powi(-k);
            for u in [0.5 - h, 0.5 + h] {
                let [_, _, z] = nurbs_point(&cell, (u, 0.25)).expect("a cell of its size");
                let z = z.enclosure().expect("a trusted bound");
                let exact = h * h;
                assert!(
                    z.lo() <= exact && exact <= z.hi(),
                    "u = {u:e}: {z:?} misses {exact:e}"
                );
                assert!(
                    z.hi() - z.lo() <= 4.0 * f64::EPSILON * exact + RESOLUTION,
                    "u = {u:e}: {z:?} is wider than four ulps of {exact:e} and 2⁻⁹⁶"
                );
            }
        }
    }
}
