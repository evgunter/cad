//! **How far a piece of an edge's carrier stands off a point, at the
//! least**, and how finely an edge is cut to read it: what the readers of a
//! loop's side ([`crate::loop_winding`], [`crate::spline_trim`]) both ask.

use geom::Curve3;
use geom_core::{Decide, Lit, Real, lit};

/// How far, in shares of ε, the pieces of an edge are cut before a point
/// beside it is given up: a piece this short that does not stand ε off the
/// point puts the edge within a share of ε of that. A means: it sets how
/// much of the last of the 2ε that a curved strip needs is lost.
pub(crate) const FINEST_PIECE: Lit = lit!(1.0 / 64.0);

/// The most pieces an edge's span is halved into: past it the count is no
/// longer its `f64`. [`FINEST_PIECE`] ends the halving first on any edge
/// shorter than some `7·10¹³` ε.
// work-bound: floor — a piece is `2⁻⁵²` of its edge, and `FINEST_PIECE` has ended the halving before it on any edge shorter than some `7·10¹³` ε
pub(crate) const MOST_PIECES: u64 = 1 << 52;

/// An upper bound on the length of `carrier` over `span`.
pub(crate) fn piece_length<S: Decide>(carrier: &Curve3<S>, (a, b): (S, S)) -> S {
    match carrier {
        Curve3::Nurbs(_) | Curve3::Periodic(_) => geom::carrier_speed::length_hi(carrier, a, b),
        _ => geom::carrier_speed::speed_sup_between(carrier, a, b).to_meters((b - a).abs()),
    }
}

/// **How far a piece stands off a point at the least**, of what its two
/// ends' distances from the point add up to and a length that it is no
/// longer than.
///
/// The piece lies in the ellipse of the points whose distances to its ends
/// add up to that length at most. So it stands off by half of what the two
/// distances have over the length. The same holds of any projection of it,
/// which is no longer than it is.
pub(crate) fn off_piece<S: Real>(ends: S, length: S) -> S {
    (ends - length) * S::lit(lit!(0.5))
}
