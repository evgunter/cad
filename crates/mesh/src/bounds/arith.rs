//! **Exact signs of polynomials in a file's coordinates.** Every
//! predicate the read decides is a polynomial in the narrowed
//! coordinates and in small integer constants, written once over
//! [`Ring`] and evaluated twice: first over [`Iv`], an interval that
//! encloses the real value (`interval_transcendentals`' own), and where
//! that interval holds zero, over
//! [`Dy`], the exact value as a big integer times a power of two. The
//! sign is therefore the real polynomial's, whichever evaluation decided
//! it.

use core::cmp::Ordering;

use geom_core::exact::Dyadic;
use interval_transcendentals::DInterval;

/// A commutative ring a predicate is evaluated in.
pub(crate) trait Ring: Clone {
    /// A coordinate of the file, exactly.
    fn coord(v: f64) -> Self;
    /// A small integer constant, exactly.
    fn int(v: i64) -> Self;
    /// A value held exactly and enclosed ([`Held`]).
    fn held(h: &Held) -> Self;
    fn add(&self, o: &Self) -> Self;
    fn sub(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    fn neg(&self) -> Self;
}

/// **A real value enclosed**: `interval_transcendentals`' interval,
/// which pads each inexact bound one step outward and keeps an exact
/// result a point, so an exact zero decides without the exact arm.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Iv(DInterval);

impl Iv {
    /// The sign the enclosure decides: `None` where it holds zero and is
    /// not the point zero, or is no interval (an overflow's NaI).
    pub(crate) fn sign(self) -> Option<Ordering> {
        let (lo, hi) = (self.0.lo(), self.0.hi());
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

    /// An enclosure of an exact value ([`Dyadic::bounds`]).
    pub(crate) fn enclosing(v: &Dy) -> Self {
        let (lo, hi) = v.bounds();
        Self(DInterval::from_bounds(lo, hi))
    }

    #[cfg(test)]
    fn bounds(self) -> (f64, f64) {
        (self.0.lo(), self.0.hi())
    }
}

impl Ring for Iv {
    fn coord(v: f64) -> Self {
        Self(DInterval::point(v))
    }

    #[allow(clippy::cast_precision_loss)]
    fn int(v: i64) -> Self {
        // The read's constants are small: exactly representable.
        Self(DInterval::point(v as f64))
    }

    fn held(h: &Held) -> Self {
        h.iv
    }

    fn add(&self, o: &Self) -> Self {
        Self(self.0 + o.0)
    }

    fn sub(&self, o: &Self) -> Self {
        Self(self.0 - o.0)
    }

    fn mul(&self, o: &Self) -> Self {
        Self(self.0 * o.0)
    }

    fn neg(&self) -> Self {
        Self(-self.0)
    }
}

/// **An exact dyadic value**: `geom_core`'s, the read's exact arm.
pub(crate) type Dy = Dyadic;

/// **f64 bounds on `num / den`**, `den > 0`, at every magnitude
/// ([`Dyadic::ratio_bounds`]).
pub(crate) fn ratio_bounds(num: &Held, den: &Held) -> (f64, f64) {
    Dyadic::ratio_bounds(&num.exact, &den.exact)
        .unwrap_or_else(|| unreachable!("a built point's denominator is positive"))
}

impl Ring for Dy {
    fn coord(v: f64) -> Self {
        Self::of(v)
            .unwrap_or_else(|| unreachable!("the read refuses a coordinate that is not finite"))
    }

    fn int(v: i64) -> Self {
        Dyadic::int(v)
    }

    fn held(h: &Held) -> Self {
        h.exact.clone()
    }

    fn add(&self, o: &Self) -> Self {
        self.plus(o)
    }

    fn sub(&self, o: &Self) -> Self {
        self.minus(o)
    }

    fn mul(&self, o: &Self) -> Self {
        self.times(o)
    }

    fn neg(&self) -> Self {
        self.negated()
    }
}

/// **A constructed value, held exactly and enclosed**: what a point the
/// read builds (on a line, in a triangle) is made of, so a predicate on
/// it is filtered as one on a file's coordinates is.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    exact: Dy,
    iv: Iv,
}

impl Held {
    pub(crate) fn new(exact: Dy) -> Self {
        let iv = Iv::enclosing(&exact);
        Self { exact, iv }
    }
}

/// The sign of a predicate: its enclosure's where that decides, its
/// exact value's otherwise.
pub(crate) fn decide(iv: Iv, exact: impl FnOnce() -> Dy) -> Ordering {
    iv.sign().unwrap_or_else(|| exact().sign())
}

/// `sign!(f(args…))`: [`decide`] on `f` over [`Iv`] and then [`Dy`].
macro_rules! sign {
    ($f:ident ( $($a:expr),* $(,)? )) => {
        $crate::bounds::arith::decide(
            $f::<$crate::bounds::arith::Iv>($($a),*),
            || $f::<$crate::bounds::arith::Dy>($($a),*),
        )
    };
}
pub(crate) use sign;

/// A vector of ring values.
pub(crate) type V<R> = [R; 3];

pub(crate) fn pt<R: Ring>(p: &[f64; 3]) -> V<R> {
    [R::coord(p[0]), R::coord(p[1]), R::coord(p[2])]
}

pub(crate) fn ints<R: Ring>(v: &[i64; 3]) -> V<R> {
    [R::int(v[0]), R::int(v[1]), R::int(v[2])]
}

pub(crate) fn sub<R: Ring>(a: &V<R>, b: &V<R>) -> V<R> {
    [a[0].sub(&b[0]), a[1].sub(&b[1]), a[2].sub(&b[2])]
}

pub(crate) fn scale<R: Ring>(a: &V<R>, s: &R) -> V<R> {
    [a[0].mul(s), a[1].mul(s), a[2].mul(s)]
}

pub(crate) fn negv<R: Ring>(a: &V<R>) -> V<R> {
    [a[0].neg(), a[1].neg(), a[2].neg()]
}

pub(crate) fn dot<R: Ring>(a: &V<R>, b: &V<R>) -> R {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}

pub(crate) fn cross<R: Ring>(a: &V<R>, b: &V<R>) -> V<R> {
    [
        a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
        a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
        a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
    ]
}

/// `a · (b × c)`.
pub(crate) fn det<R: Ring>(a: &V<R>, b: &V<R>, c: &V<R>) -> R {
    dot(a, &cross(b, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The enclosure and the exact value agree in sign wherever the
    /// enclosure decides, across a cancellation the rounded value gets
    /// wrong: `(1 + 2⁻⁵³)·(1 − 2⁻⁵³) − 1` is `−2⁻¹⁰⁶`, and rounds to 0.
    #[test]
    fn a_cancellation_rounding_hides_is_decided_exactly() {
        fn f<R: Ring>() -> R {
            let half_ulp = 2f64.powi(-53);
            let a = R::coord(1.0).add(&R::coord(half_ulp));
            let b = R::coord(1.0).sub(&R::coord(half_ulp));
            a.mul(&b).sub(&R::coord(1.0))
        }
        assert_eq!(f::<Iv>().sign(), None, "the enclosure holds zero");
        assert_eq!(
            f::<Dy>().sign(),
            Ordering::Less,
            "the exact value is −2⁻¹⁰⁶"
        );
        assert_eq!(sign!(f()), Ordering::Less);
        // `(1 + h)² − 1 − 2h` is `h² > 0`, and its enclosure's middle is
        // below zero: a sign read off the rounded value is the wrong one.
        fn g<R: Ring>() -> R {
            let h = R::coord(2f64.powi(-53));
            let a = R::coord(1.0).add(&h);
            a.mul(&a).sub(&R::coord(1.0)).sub(&h).sub(&h)
        }
        assert_eq!(g::<Iv>().sign(), None, "the enclosure holds zero");
        let (lo, hi) = g::<Iv>().bounds();
        assert!(lo + hi < 0.0, "and its middle is below it");
        assert_eq!(sign!(g()), Ordering::Greater, "the exact value is 2⁻¹⁰⁶");
    }
}
