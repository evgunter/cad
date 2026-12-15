//! **Exact signs of polynomials in `f64` coordinates.** A predicate is a
//! polynomial written once over [`ExactRing`] and evaluated at an
//! instance that either encloses its real value or is it exactly: an
//! interval first, and where that interval holds zero, [`Dyadic`]
//! ([`decide`]). Its sign is the real polynomial's whichever evaluation
//! decided it. [`det3`] is the one body of the 3×3 determinant every
//! orientation predicate reads, at an interval and a dyadic as at an
//! [`Expansion`] ([`super::triple_product`]).

use core::cmp::Ordering;

use interval_transcendentals::DInterval;

use super::{Dyadic, Expansion};

/// **A commutative ring an exact predicate is evaluated in.** An
/// instance holds the real value a polynomial in finite `f64`
/// coordinates and integers takes, either exactly or enclosed:
///
/// - an enclosure ([`DInterval`]) holds the real value after every
///   operation;
/// - an exact instance ([`Dyadic`]) is the real value;
/// - [`Expansion`] is the real value while its components stay finite and
///   no product falls below the normal range (its own precondition),
///   which its reader checks.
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
}

/// **The 3×3 determinant `a · (b × c)`**, as its six signed products
/// `a_i · (b_j · c_k)` summed in cyclic order: the one body of every
/// orientation predicate.
#[must_use]
pub fn det3<R: ExactRing>(a: &[R; 3], b: &[R; 3], c: &[R; 3]) -> R {
    let mut out = R::int(0);
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        out = out.plus(&b[j].times(&c[k]).times(&a[i]));
        out = out.minus(&b[k].times(&c[j]).times(&a[i]));
    }
    out
}

/// The sign an enclosure decides: `None` where it holds zero and is not
/// the point zero, or is no interval (an overflow's NaI).
#[must_use]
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
pub fn decide(enclosure: &DInterval, exact: impl FnOnce() -> Dyadic) -> Ordering {
    enclosed_sign(enclosure).unwrap_or_else(|| exact().sign())
}

/// An enclosure of an exact value ([`Dyadic::bounds`]).
#[must_use]
pub fn enclosure(v: &Dyadic) -> DInterval {
    let (lo, hi) = v.bounds();
    DInterval::from_bounds(lo, hi)
}

impl ExactRing for Dyadic {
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

impl ExactRing for DInterval {
    /// A point; a non-finite `v` is no interval (NaI), which decides
    /// nothing.
    fn coord(v: f64) -> Self {
        Self::point(v)
    }

    /// A point where `v` is a double, otherwise its two neighbours.
    fn int(v: i64) -> Self {
        if v.unsigned_abs() <= 1 << 53 {
            #[allow(clippy::cast_precision_loss)]
            Self::point(v as f64)
        } else {
            enclosure(&Dyadic::int(v))
        }
    }

    fn plus(&self, o: &Self) -> Self {
        *self + *o
    }

    fn minus(&self, o: &Self) -> Self {
        *self - *o
    }

    fn times(&self, o: &Self) -> Self {
        *self * *o
    }

    fn negated(&self) -> Self {
        -*self
    }
}

impl ExactRing for Expansion {
    /// `v` as its one component, a zero included: a product with a
    /// coordinate is then [`two_product`](super::two_product)'s of the
    /// two `f64`s, whatever they are, as [`Expansion::product`] forms it.
    fn coord(v: f64) -> Self {
        Self(vec![v])
    }

    /// `v` as the rounded `f64` and its exact remainder.
    fn int(v: i64) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let head = v as f64;
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        let rest = (i128::from(v) - head as i128) as f64;
        let mut out = Self::default();
        out.add(rest);
        out.add(head);
        out
    }

    fn plus(&self, o: &Self) -> Self {
        let mut out = self.clone();
        out.add_expansion(o);
        out
    }

    fn minus(&self, o: &Self) -> Self {
        self.plus(&o.negated())
    }

    /// By a one-component `o`, Shewchuk's Scale-Expansion: so a
    /// coordinate times a coordinate is [`Expansion::product`]'s
    /// expansion, component for component.
    fn times(&self, o: &Self) -> Self {
        match o.components() {
            [c] => self.scaled(*c),
            _ => Self::times(self, o),
        }
    }

    fn negated(&self) -> Self {
        Self::negated(self)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

    use super::*;

    /// The determinant as `triple_product` summed it before it read
    /// [`det3`]: the reference the row below holds it to.
    fn six_products(p: [f64; 3], q: [f64; 3], r: [f64; 3]) -> Expansion {
        let mut out = Expansion::default();
        for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            out.add_expansion(&Expansion::product(q[j], r[k]).scaled(p[i]));
            out.add_expansion(&Expansion::product(q[k], r[j]).scaled(p[i]).negated());
        }
        out
    }

    fn draw(rng: &mut test_utils::fuzz::Rng) -> f64 {
        match rng.below(10) {
            0 => 0.0,
            1 => -0.0,
            2 => f64::from_bits(rng.next_u64() >> 12),
            3 => f64::from_bits(rng.next_u64() & !(1 << 63) | (0x7fd << 52)),
            4 => [f64::INFINITY, f64::NEG_INFINITY, f64::NAN][rng.below(3)],
            _ => rng.range(-4.0, 4.0) * 2f64.powi(i32::try_from(rng.below(80)).unwrap() - 40),
        }
    }

    /// **`det3` at [`Expansion`] is the six products' expansion,
    /// component for component**, over coordinates drawn at every
    /// magnitude, zeros of both signs, subnormals, values near overflow
    /// and non-finite ones: so [`super::super::line_side`]'s `None` and
    /// its sign are what they were. Red with a zero coordinate held as no
    /// component, which drops a `0 · ∞`.
    #[test]
    fn det3_at_an_expansion_is_the_six_products_bit_for_bit() {
        let mut rng = test_utils::fuzz::start("det3-expansion");
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let mut v = || [draw(&mut rng), draw(&mut rng), draw(&mut rng)];
            let (p, q, r) = (v(), v(), v());
            let want = six_products(p, q, r);
            let at = |x: [f64; 3]| x.map(<Expansion as ExactRing>::coord);
            let got = det3(&at(p), &at(q), &at(r));
            let bits = |e: &Expansion| {
                e.components()
                    .iter()
                    .map(|c| c.to_bits())
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                bits(&got),
                bits(&want),
                "{p:?} {q:?} {r:?}; {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **The three instances agree**: on finite coordinates the dyadic
    /// value is the expansion's where that is finite, and the interval
    /// encloses it. Red with an instance's `minus` adding.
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
            let exact = det3(
                &p.map(Dyadic::coord),
                &q.map(Dyadic::coord),
                &r.map(Dyadic::coord),
            );
            let iv = det3(
                &p.map(DInterval::coord),
                &q.map(DInterval::coord),
                &r.map(DInterval::coord),
            );
            let ex = det3(
                &p.map(Expansion::coord),
                &q.map(Expansion::coord),
                &r.map(Expansion::coord),
            );
            let why = test_utils::fuzz::replay();
            let sum = ex
                .components()
                .iter()
                .fold(Dyadic::zero(), |acc, c| acc.plus(&Dyadic::of(*c).unwrap()));
            assert_eq!(sum, exact, "{p:?} {q:?} {r:?}: the expansion; {why}");
            let (lo, hi) = (Dyadic::of(iv.lo()).unwrap(), Dyadic::of(iv.hi()).unwrap());
            assert!(
                lo <= exact && exact <= hi,
                "{p:?} {q:?} {r:?}: the interval; {why}"
            );
            assert_eq!(decide(&iv, || exact.clone()), exact.sign(), "{why}");
        }
    }

    /// **An integer is held at every size**: exactly by the dyadic and
    /// the expansion, and enclosed by the interval past `2^53`, where a
    /// rounded point would not hold it.
    #[test]
    fn an_integer_is_held_at_every_size() {
        for v in [0, 1, -7, (1 << 53) + 1, i64::MAX, i64::MIN, -(1 << 60) - 3] {
            let exact = Dyadic::int(v);
            let ex = <Expansion as ExactRing>::int(v);
            let sum = ex
                .components()
                .iter()
                .fold(Dyadic::zero(), |acc, c| acc.plus(&Dyadic::of(*c).unwrap()));
            assert_eq!(sum, exact, "{v}: the expansion");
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
    /// `(1 + h)² − 1 − 2h` is `h² > 0` where the enclosure's middle is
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
            let a = R::coord(1.0).plus(&h);
            a.times(&a).minus(&R::coord(1.0)).minus(&h).minus(&h)
        }
        let iv = g::<DInterval>();
        assert_eq!(enclosed_sign(&iv), None, "the enclosure holds zero");
        assert!(iv.lo() + iv.hi() < 0.0, "and its middle is below it");
        assert_eq!(decide(&iv, g::<Dyadic>), Ordering::Greater, "2⁻¹⁰⁶");
    }
}
