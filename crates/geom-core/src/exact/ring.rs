//! **Exact signs of polynomials in `f64` coordinates.** A predicate is a
//! polynomial written once over [`ExactRing`] and evaluated at an
//! instance that either encloses its real value or is it exactly: an
//! interval first, and where that interval holds zero, [`Dyadic`]
//! ([`decide`]). Its sign is the real polynomial's whichever evaluation
//! decided it. [`det3`] is the one body of the 3×3 determinant every
//! orientation predicate reads.

use core::cmp::Ordering;

use interval_transcendentals::DInterval;

use super::{Dyadic, Expansion};

/// **A commutative ring an exact predicate is evaluated in.** An
/// instance holds the real value a polynomial in finite `f64`
/// coordinates and integers takes, either exactly or enclosed:
///
/// - an enclosure ([`DInterval`]) holds the real value after every
///   operation;
/// - an exact instance ([`Dyadic`]) is the real value.
pub trait ExactRing: Clone {
    /// A finite coordinate, exactly.
    fn coord(v: f64) -> Self;
    /// An integer, exactly or enclosed.
    fn int(v: i64) -> Self;
    /// `self + o`.
    #[must_use]
    fn plus(&self, o: &Self) -> Self;
    /// `self − o`.
    #[must_use]
    fn minus(&self, o: &Self) -> Self;
    /// `self · o`.
    #[must_use]
    fn times(&self, o: &Self) -> Self;
    /// `−self`.
    #[must_use]
    fn negated(&self) -> Self;
    /// `self · v` by a finite coordinate.
    #[must_use]
    fn scaled(&self, v: f64) -> Self {
        self.times(&Self::coord(v))
    }
    /// The same value in the instance's shortest form, which only its cost
    /// reads: an [`Expansion`]'s products cost their factors' lengths.
    #[must_use]
    fn compressed(&self) -> Self {
        self.clone()
    }
}

/// `a − b`, component by component.
#[must_use]
pub fn sub<R: ExactRing>(a: &[R; 3], b: &[R; 3]) -> [R; 3] {
    [a[0].minus(&b[0]), a[1].minus(&b[1]), a[2].minus(&b[2])]
}

/// `a · s`, component by component.
#[must_use]
pub fn scale<R: ExactRing>(a: &[R; 3], s: &R) -> [R; 3] {
    [a[0].times(s), a[1].times(s), a[2].times(s)]
}

/// `−a`, component by component.
#[must_use]
pub fn negv<R: ExactRing>(a: &[R; 3]) -> [R; 3] {
    [a[0].negated(), a[1].negated(), a[2].negated()]
}

/// `a · b`, summed in component order.
#[must_use]
pub fn dot<R: ExactRing>(a: &[R; 3], b: &[R; 3]) -> R {
    a[0].times(&b[0])
        .plus(&a[1].times(&b[1]))
        .plus(&a[2].times(&b[2]))
}

/// `a × b`.
#[must_use]
pub fn cross<R: ExactRing>(a: &[R; 3], b: &[R; 3]) -> [R; 3] {
    [
        a[1].times(&b[2]).minus(&a[2].times(&b[1])),
        a[2].times(&b[0]).minus(&a[0].times(&b[2])),
        a[0].times(&b[1]).minus(&a[1].times(&b[0])),
    ]
}

/// **The 3×3 determinant `a · (b × c)`**: [`cross`], then [`dot`]. The
/// one body of every orientation predicate at an enclosure and at a
/// dyadic; [`super::triple_product`] keeps a six-term form of it at an
/// `Expansion` (`work/tesslane/triple-product-keeps-a-second-form-of-det3.md`).
#[must_use]
pub fn det3<R: ExactRing>(a: &[R; 3], b: &[R; 3], c: &[R; 3]) -> R {
    dot(a, &cross(b, c))
}

/// **A first harmonic's terms across a plane**: `A² + B² − D²` and
/// `[A, B, D]`, as [`super::harmonic_belly`] names them, from the stored
/// data alone. The one body of the expansions' reading and of the dyadic
/// one ([`super::harmonic_belly_dyadic`]).
#[must_use]
pub(super) fn harmonic_terms<R: ExactRing>(
    curve: &crate::StoredHarmonic<f64>,
    o: [f64; 3],
    n: [f64; 3],
) -> (R, [R; 3]) {
    let crate::StoredHarmonic {
        at,
        axis: w,
        u_ref: u,
        semi: (a, b),
        phase: (c0, s0),
    } = *curve;
    let product = |x: f64, y: f64| R::coord(x).scaled(y);
    let big_a = product(u[0], n[0])
        .plus(&product(u[1], n[1]))
        .plus(&product(u[2], n[2]))
        .scaled(a)
        .compressed();
    // `w · (u × n)`, its six products apart, as `triple_product` sums them.
    let mut across = R::int(0);
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        across = across.plus(&product(u[j], n[k]).scaled(w[i]));
        across = across.minus(&product(u[k], n[j]).scaled(w[i]));
    }
    let big_b = across.scaled(b).compressed();
    let mut d = R::int(0);
    for i in 0..3 {
        d = d.plus(&product(at[i], n[i])).minus(&product(o[i], n[i]));
    }
    let d = d
        .minus(&big_a.scaled(c0))
        .minus(&big_b.scaled(s0))
        .compressed();
    let squares = big_a
        .times(&big_a)
        .plus(&big_b.times(&big_b))
        .minus(&d.times(&d));
    (squares, [big_a, big_b, d])
}

/// **The depressed quartic's `Δ` and `D`**
/// ([`super::quartic_sign_algebra`]'s formula). The one body of the
/// expansions' reading and of the dyadic one
/// ([`super::quartic_sign_algebra_dyadic`]).
#[must_use]
pub(super) fn quartic_terms<R: ExactRing>(p: f64, q_hat: f64, s: f64) -> [R; 2] {
    let square = |x: f64| R::coord(x).scaled(x);
    let (p2, q2, s2) = (square(p), square(q_hat), square(s));
    let mut disc = s2.scaled(s).scaled(256.0);
    for term in [
        p2.times(&s2).scaled(-128.0),
        q2.scaled(p).scaled(s).scaled(144.0),
        q2.times(&q2).scaled(-27.0),
        p2.times(&p2).scaled(s).scaled(16.0),
        p2.times(&q2).scaled(p).scaled(-4.0),
    ] {
        disc = disc.plus(&term.compressed());
    }
    let depth = p2.scaled(-16.0).plus(&R::coord(s).scaled(64.0));
    [disc.compressed(), depth.compressed()]
}

/// The sign an enclosure decides: `None` where it holds zero and is not
/// the point zero, or is no interval (an overflow's NaI).
#[must_use]
#[inline]
pub fn enclosed_sign(iv: &DInterval) -> Option<Ordering> {
    let (lo, hi) = (iv.lo(), iv.hi());
    if lo > 0.0 {
        Some(Ordering::Greater)
    } else if hi < 0.0 {
        Some(Ordering::Less)
    } else if lo == 0.0 && hi == 0.0 {
        Some(Ordering::Equal)
    } else {
        None
    }
}

/// **The sign of a predicate**: its enclosure's where that decides, its
/// exact value's otherwise.
#[inline]
pub fn decide(enclosure: &DInterval, exact: impl FnOnce() -> Dyadic) -> Ordering {
    enclosed_sign(enclosure).unwrap_or_else(|| exact().sign())
}

/// An enclosure of an exact value ([`Dyadic::bounds`]).
#[must_use]
#[inline]
pub fn enclosure(v: &Dyadic) -> DInterval {
    let (lo, hi) = v.bounds();
    DInterval::from_bounds(lo, hi)
}

impl ExactRing for Dyadic {
    /// A non-finite `v` is no dyadic: the caller refuses it first, as
    /// [`super::line_side`] and mesh's boundary read do.
    fn coord(v: f64) -> Self {
        Self::of(v).unwrap_or_else(|| unreachable!("a predicate's coordinates are finite"))
    }

    fn int(v: i64) -> Self {
        Self::int(v)
    }

    fn plus(&self, o: &Self) -> Self {
        Self::plus(self, o)
    }

    fn minus(&self, o: &Self) -> Self {
        Self::minus(self, o)
    }

    fn times(&self, o: &Self) -> Self {
        Self::times(self, o)
    }

    fn negated(&self) -> Self {
        Self::negated(self)
    }
}

/// Exact while every product's lowest bit is at or above the least
/// subnormal and nothing overflows, which the caller checks on its inputs
/// (`super::kept_exactly`, [`super::quartic_sign_algebra`]) and on the
/// answer's finiteness.
impl ExactRing for Expansion {
    fn coord(v: f64) -> Self {
        let mut out = Self::default();
        out.add(v);
        out
    }

    /// `v` is within `2⁵³`, so it is a double.
    fn int(v: i64) -> Self {
        debug_assert!(v.unsigned_abs() <= 1 << 53, "{v} is no double");
        #[allow(clippy::cast_precision_loss)]
        Self::coord(v as f64)
    }

    fn plus(&self, o: &Self) -> Self {
        let mut out = self.clone();
        out.add_expansion(o);
        out
    }

    fn minus(&self, o: &Self) -> Self {
        self.plus(&o.negated())
    }

    fn times(&self, o: &Self) -> Self {
        Self::times(self, o)
    }

    fn negated(&self) -> Self {
        Self::negated(self)
    }

    fn scaled(&self, v: f64) -> Self {
        Self::scaled(self, v)
    }

    fn compressed(&self) -> Self {
        Self::compressed(self)
    }
}

impl ExactRing for DInterval {
    /// A point; a non-finite `v` is no interval (NaI), which decides
    /// nothing.
    #[inline]
    fn coord(v: f64) -> Self {
        Self::point(v)
    }

    /// A point where `v` is a double, otherwise its two neighbours.
    #[inline]
    fn int(v: i64) -> Self {
        if v.unsigned_abs() <= 1 << 53 {
            #[allow(clippy::cast_precision_loss)]
            Self::point(v as f64)
        } else {
            enclosure(&Dyadic::int(v))
        }
    }

    #[inline]
    fn plus(&self, o: &Self) -> Self {
        *self + *o
    }

    #[inline]
    fn minus(&self, o: &Self) -> Self {
        *self - *o
    }

    #[inline]
    fn times(&self, o: &Self) -> Self {
        *self * *o
    }

    #[inline]
    fn negated(&self) -> Self {
        -*self
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

    use super::*;

    /// An expansion's exact value.
    fn value(e: &super::super::Expansion) -> Dyadic {
        e.components()
            .iter()
            .fold(Dyadic::zero(), |acc, c| acc.plus(&Dyadic::of(*c).unwrap()))
    }

    /// The exact determinant of three `f64` points.
    fn exact_det(p: [f64; 3], q: [f64; 3], r: [f64; 3]) -> Dyadic {
        det3(
            &p.map(Dyadic::coord),
            &q.map(Dyadic::coord),
            &r.map(Dyadic::coord),
        )
    }

    /// **[`super::super::triple_product`] is `det3`'s exact value** wherever
    /// its expansion's precondition holds: over coordinates drawn zero or
    /// within `2^±300` at every magnitude between, it is finite and its
    /// value is `det3` at [`Dyadic`]. Outside that range a residual can
    /// fall below the normal range or a product overflow, and no claim is
    /// made there. Red with a sign flipped in either body.
    #[test]
    fn triple_product_is_det3s_exact_value_within_its_range() {
        let mut rng = test_utils::fuzz::start("det3-triple-product");
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let mut v = || {
                [0; 3].map(|_| match rng.below(5) {
                    0 => 0.0,
                    1 => {
                        rng.range(-1.0, 1.0)
                            * 2f64.powi(i32::try_from(rng.below(600)).unwrap() - 300)
                    }
                    _ => {
                        rng.range(-4.0, 4.0) * 2f64.powi(i32::try_from(rng.below(40)).unwrap() - 20)
                    }
                })
            };
            let (p, q, r) = (v(), v(), v());
            let six = super::super::triple_product(p, q, r);
            let why = test_utils::fuzz::replay();
            assert!(six.is_finite(), "{p:?} {q:?} {r:?}: finite; {why}");
            assert_eq!(value(&six), exact_det(p, q, r), "{p:?} {q:?} {r:?}; {why}");
        }
    }

    /// **The instances agree**: on finite coordinates the interval
    /// encloses the dyadic value, which `triple_product` holds too, and
    /// [`decide`] reads its sign. Red with an instance's `minus` adding.
    #[test]
    fn the_instances_agree_on_the_determinant() {
        let mut rng = test_utils::fuzz::start("det3-instances");
        for _ in 0..test_utils::fuzz::scaled(2000) {
            let mut v = || {
                [0; 3].map(|_| {
                    rng.range(-4.0, 4.0) * 2f64.powi(i32::try_from(rng.below(60)).unwrap() - 30)
                })
            };
            let (p, q, r) = (v(), v(), v());
            let exact = exact_det(p, q, r);
            let iv = det3(
                &p.map(DInterval::coord),
                &q.map(DInterval::coord),
                &r.map(DInterval::coord),
            );
            let why = test_utils::fuzz::replay();
            let six = super::super::triple_product(p, q, r);
            assert_eq!(
                value(&six),
                exact,
                "{p:?} {q:?} {r:?}: triple_product; {why}"
            );
            let (lo, hi) = (Dyadic::of(iv.lo()).unwrap(), Dyadic::of(iv.hi()).unwrap());
            assert!(
                lo <= exact && exact <= hi,
                "{p:?} {q:?} {r:?}: the interval; {why}"
            );
            assert_eq!(decide(&iv, || exact.clone()), exact.sign(), "{why}");
        }
    }

    /// **An integer is held at every size**: exactly by the dyadic, and
    /// enclosed by the interval past `2^53`, where a rounded point would
    /// not hold it.
    #[test]
    fn an_integer_is_held_at_every_size() {
        for v in [0, 1, -7, (1 << 53) + 1, i64::MAX, i64::MIN, -(1 << 60) - 3] {
            let exact = Dyadic::int(v);
            let iv = <DInterval as ExactRing>::int(v);
            let (lo, hi) = (Dyadic::of(iv.lo()).unwrap(), Dyadic::of(iv.hi()).unwrap());
            assert!(
                lo <= exact && exact <= hi,
                "{v}: the interval [{}, {}]",
                iv.lo(),
                iv.hi()
            );
        }
    }

    /// **An enclosure decides only what it holds**: a point zero is
    /// zero, a straddle is undecided, and NaI decides nothing.
    #[test]
    fn an_enclosure_decides_only_what_it_holds() {
        assert_eq!(enclosed_sign(&DInterval::point(0.0)), Some(Ordering::Equal));
        assert_eq!(
            enclosed_sign(&DInterval::from_bounds(1.0, 2.0)),
            Some(Ordering::Greater)
        );
        assert_eq!(
            enclosed_sign(&DInterval::from_bounds(-2.0, -1.0)),
            Some(Ordering::Less)
        );
        assert_eq!(enclosed_sign(&DInterval::from_bounds(-1.0, 1.0)), None);
        assert_eq!(enclosed_sign(&DInterval::from_bounds(0.0, 1.0)), None);
        assert_eq!(enclosed_sign(&DInterval::point(f64::NAN)), None);
        let straddle = DInterval::from_bounds(-1.0, 1.0);
        assert_eq!(decide(&straddle, || Dyadic::int(-3)), Ordering::Less);
    }

    /// **A cancellation the enclosure holds is decided exactly**:
    /// `(1 + 2⁻⁵³)·(1 − 2⁻⁵³) − 1` is `−2⁻¹⁰⁶`, which rounds to 0, and
    /// `1 − (1 + h)·(1 − h)` is `h² > 0` where the enclosure's middle is
    /// below zero, so a sign read off the rounded value is the wrong one.
    #[test]
    fn a_cancellation_the_enclosure_holds_is_decided_exactly() {
        fn f<R: ExactRing>() -> R {
            let half_ulp = 2f64.powi(-53);
            let a = R::coord(1.0).plus(&R::coord(half_ulp));
            let b = R::coord(1.0).minus(&R::coord(half_ulp));
            a.times(&b).minus(&R::coord(1.0))
        }
        assert_eq!(
            enclosed_sign(&f::<DInterval>()),
            None,
            "the enclosure holds zero"
        );
        assert_eq!(
            decide(&f::<DInterval>(), f::<Dyadic>),
            Ordering::Less,
            "−2⁻¹⁰⁶"
        );
        fn g<R: ExactRing>() -> R {
            let h = R::coord(2f64.powi(-53));
            let (a, b) = (R::coord(1.0).plus(&h), R::coord(1.0).minus(&h));
            R::coord(1.0).minus(&a.times(&b))
        }
        let iv = g::<DInterval>();
        assert_eq!(enclosed_sign(&iv), None, "the enclosure holds zero");
        assert!(iv.lo() + iv.hi() < 0.0, "and its middle is below it");
        assert_eq!(decide(&iv, g::<Dyadic>), Ordering::Greater, "2⁻¹⁰⁶");
    }
}
