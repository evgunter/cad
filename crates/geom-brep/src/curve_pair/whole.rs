//! **Two curves about a point of both, read past their spans' ends**: what a
//! reader asks where an edge stops.
//!
//! A touch is an arc, and an edge can stop anywhere in it, before the place
//! where the two curves come nearest or after. The angle between them at the
//! edge's end is then as arbitrary as at any other point of the arc. The
//! touch itself is the two carriers', and [`meet`] of the spans need not name
//! it: it lies past the end, or the end's own meeting stands for it. So a
//! reader at an end first asks [`at_an_angle`], and where that is not proved
//! it reads the touch off [`meet_carriers`], and places the end in its arc by
//! [`super::Parting::ends`].

use geom_core::{Band, Decide};

use super::{MeetRefusal, Meetings, Method, Span, meet, method, walk};

/// **Whether two curves are proved to stand at an angle at the in-band pair
/// `(s, t)`** all the way out of the band, which no point of a touch's arc
/// is (`walk::crosses`). The sides of the two there are then their tangents'
/// to say. `false` says nothing.
///
/// The curves are read past the spans' ends, but for a spline, which has
/// none there.
pub fn at_an_angle<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, at: (T, T), band: Band) -> bool {
    walk::crosses(a, b, at, band)
}

/// **How the carriers of two spans meet, whole**, about the in-band pair
/// `(s, t)`: [`meet`] of a conic's whole turn, its seam across from the pair,
/// and of a line as far as the conic reaches and clear of it. Neither has an
/// end that meets, so a touch is on the list as one.
///
/// A pair that the walk reads is met over the spans, where a spline ends. It
/// says no touch, and a meeting at an end leaves open whether the two are
/// tangent there.
///
/// # Errors
///
/// [`meet`]'s.
pub fn meet_carriers<T: geom::StoresFoot>(
    (a, s): (&Span<'_, T>, T),
    (b, t): (&Span<'_, T>, T),
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    match method(a.carrier().kind(), b.carrier().kind()) {
        Method::Walk => meet(a, b, band),
        Method::Closed(_) => meet(&whole(a, s, b, band), &whole(b, t, a, band), band),
    }
}

/// `span`'s carrier whole, about its parameter `at` ([`meet_carriers`]).
fn whole<'a, T: Decide>(span: &Span<'a, T>, at: T, other: &Span<'_, T>, band: Band) -> Span<'a, T> {
    let carrier = span.carrier();
    if carrier.conic().is_some() {
        return Span::new(carrier, (at - T::pi(), at + T::pi())).endless();
    }
    // The pair is in the band of the conic, so no point of the conic is
    // further from it than twice the larger semi-axis and the band: the ends
    // are twice that away and more.
    let wide = other.carrier().conic().map_or_else(T::zero, |k| {
        let (a, b) = k.semi_axes();
        a.abs().max(b.abs())
    });
    let four = T::from_f64(4.0);
    let past = (wide + band.escalate_width().at::<T>()) * four;
    let along = past / geom::carrier_speed::speed_sup(carrier).get();
    Span::new(carrier, (at - along, at + along))
}
