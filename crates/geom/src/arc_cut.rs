//! **Cutting a spline carrier to the arc that an edge takes of it**
//! ([`cut_arc`]), which the kernel's section chords and the STEP import's
//! built edges share.

use geom_core::{Decide, Point3};

use crate::{Curve3, NurbsCurve3};

/// The rounding an arc's end is read to on its spline carrier
/// ([`cut_arc`]), in units of `u` times the terms it is read from: a few
/// for the end point's own coordinates and a few for its foot's last step.
const END_ROUNDINGS: f64 = 64.0;

/// **The arc of `net`, `carrier`'s, over `[lo, hi]`, cut from its bits**:
/// the net split at each end inside its domain
/// ([`NurbsCurve3::split_at`], which keeps the parent's parameter),
/// so the arc is the carrier's own net over the interval and every reader
/// of it reads only that. With it, the ends it was cut at.
///
/// **An end a rounding off a knot is at that knot.** The two are then one
/// point of the carrier, to the rounding of the end's own coordinates and
/// parameter ([`END_ROUNDINGS`]), and a cut between them would leave a span
/// of no length, which no reader can meter. A section's knot and a site
/// meet so on an ordinary cut: an open conic's arc is halved at the vertex
/// where the cut is symmetric about the cone's seam, and the seam crosses
/// it there.
///
/// **The end moves by that rounding at the most**, in metres along the
/// carrier. What a caller certifies of the edge it measures on the arc and
/// the ends returned, so the move is in its bound.
///
/// `None` where an end is no point, or the split refuses.
pub fn cut_arc<T: Decide>(
    (carrier, net): (&Curve3<T>, &NurbsCurve3<T>),
    (lo, hi): (T, T),
) -> Option<(NurbsCurve3<T>, (T, T))> {
    let (d0, d1) = net.knot_values().domain();
    let (e0, e1) = (d0.point_value()?, d1.point_value()?);
    let knots: Vec<f64> = (net.knot_values().breakpoints())
        .map(|k| k.point_value())
        .collect::<Option<_>>()?;
    // The end, moved onto the knot it is a rounding off, its derivative
    // kept, and its value.
    let at = |end: T| -> Option<(T, f64)> {
        let value = end.point_value()?;
        let near = knots
            .iter()
            .copied()
            .min_by(|x, y| (x - value).abs().total_cmp(&(y - value).abs()))?;
        let speed = carrier.deriv(end).norm().point_value()?;
        let coordinates = (carrier.eval(end) - Point3::origin())
            .norm()
            .point_value()?;
        // bare-rounding: re-pose — which knot an end is, read off the end's own rounding, owed
        // the site's own statement of the knot it stands on.
        let rounding =
            END_ROUNDINGS * geom_core::running::UNIT_ROUNDOFF * (coordinates + speed * value.abs());
        Some(if speed * (near - value).abs() <= rounding {
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            // place: the shift onto the knot, of two f64 parameters.
            (end + T::from_f64(near - value), near)
        } else {
            (end, value)
        })
    };
    let ((lo, a), (hi, b)) = (at(lo)?, at(hi)?);
    let mut piece = net.clone();
    if a > e0 {
        piece = piece.split_at(a).ok()?.1;
    }
    if b < e1 {
        piece = piece.split_at(b).ok()?.0;
    }
    Some((piece, (lo, hi)))
}
