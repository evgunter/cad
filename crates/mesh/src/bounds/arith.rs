//! **Exact signs of polynomials in a file's coordinates.** Every
//! predicate the read decides is a polynomial in the narrowed
//! coordinates and in small integer constants, written once over
//! [`Ring`] and evaluated twice: first over [`Iv`], an interval that
//! encloses the real value (`interval_transcendentals`' own), and where
//! that interval holds zero, over
//! [`Dy`], the exact value as a big integer times a power of two. The
//! sign is therefore the real polynomial's, whichever evaluation decided
//! it.

use geom_core::exact::{Dyadic, ExactRing, enclosure};
use interval_transcendentals::DInterval;

/// A ring a predicate is evaluated in ([`ExactRing`]), which holds a
/// built value too.
pub(crate) trait Ring: ExactRing {
    /// A value held exactly and enclosed ([`Held`]).
    fn held(h: &Held) -> Self;
}

/// **A real value enclosed**: `interval_transcendentals`' interval,
/// which pads each inexact bound one step outward and keeps an exact
/// result a point, so an exact zero decides without the exact arm.
pub(crate) type Iv = DInterval;

/// **An exact dyadic value**: `geom_core`'s, the read's exact arm.
pub(crate) type Dy = Dyadic;

/// **f64 bounds on `num / den`**, `den > 0`, at every magnitude
/// ([`Dyadic::ratio_bounds`]).
pub(crate) fn ratio_bounds(num: &Held, den: &Held) -> (f64, f64) {
    Dyadic::ratio_bounds(&num.exact, &den.exact)
        .unwrap_or_else(|| unreachable!("a built point's denominator is positive"))
}

impl Ring for Iv {
    fn held(h: &Held) -> Self {
        h.iv
    }
}

impl Ring for Dy {
    fn held(h: &Held) -> Self {
        h.exact.clone()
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
        let iv = enclosure(&exact);
        Self { exact, iv }
    }
}

/// `sign!(f(args…))`: [`geom_core::exact::decide`] on `f` over [`Iv`]
/// and then [`Dy`].
macro_rules! sign {
    ($f:ident ( $($a:expr),* $(,)? )) => {
        geom_core::exact::decide(
            &$f::<$crate::bounds::arith::Iv>($($a),*),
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
    [a[0].minus(&b[0]), a[1].minus(&b[1]), a[2].minus(&b[2])]
}

pub(crate) fn scale<R: Ring>(a: &V<R>, s: &R) -> V<R> {
    [a[0].times(s), a[1].times(s), a[2].times(s)]
}

pub(crate) fn negv<R: Ring>(a: &V<R>) -> V<R> {
    [a[0].negated(), a[1].negated(), a[2].negated()]
}

pub(crate) fn dot<R: Ring>(a: &V<R>, b: &V<R>) -> R {
    a[0].times(&b[0])
        .plus(&a[1].times(&b[1]))
        .plus(&a[2].times(&b[2]))
}

pub(crate) fn cross<R: Ring>(a: &V<R>, b: &V<R>) -> V<R> {
    [
        a[1].times(&b[2]).minus(&a[2].times(&b[1])),
        a[2].times(&b[0]).minus(&a[0].times(&b[2])),
        a[0].times(&b[1]).minus(&a[1].times(&b[0])),
    ]
}
