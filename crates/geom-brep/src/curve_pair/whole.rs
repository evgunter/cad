//! **Two curves about a point of both, read past their spans' ends**: what a
//! reader asks where an edge stops.
//!
//! A touch is an arc, and an edge can stop anywhere in it, before the place
//! where the two curves come nearest or after. The angle between them at the
//! edge's end is then as arbitrary as at any other point of the arc. The
//! touch itself is the two carriers', and [`meet`] of the spans need not name
//! it: it lies past the end, or the end's own meeting stands for it. So a
//! reader at an end first asks [`at_an_angle`], and where that is not proved
//! it reads the touch off [`carriers_meet`], and places the end in its arc by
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
pub fn carriers_meet<T: geom::StoresFoot>(
    (a, s): (&Span<'_, T>, T),
    (b, t): (&Span<'_, T>, T),
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    match method(a.carrier().kind(), b.carrier().kind()) {
        Method::Walk => meet(a, b, band),
        Method::Closed(_) => meet(&whole(a, s, b, band), &whole(b, t, a, band), band),
    }
}

/// `span`'s carrier whole, about its parameter `at` ([`carriers_meet`]).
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use core::f64::consts::{PI, TAU};

    use geom::Curve3;
    use geom_core::Band;

    use super::super::meet_rows::{circle, line};
    use super::super::{MeetingKind, Span, meet};
    use super::{at_an_angle, carriers_meet};

    const UP: [f64; 3] = [0.0, 0.0, 1.0];

    /// **The carriers' touch is on their list wherever a span stops**: a small
    /// circle on a unit one, and a line on it, each stopping short of the
    /// touch, at it and past it, within the arc. The spans' own list names no
    /// touch, and neither pair is proved at an angle. A tenth of a radian off
    /// they are. Red where the carriers are met over the spans.
    #[test]
    fn a_touch_past_a_spans_end_is_the_carriers() {
        for eps in [1e-9, 1e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let unit = circle([0.0; 3], UP, 1.0);
            // The pairs, each touching at `(0, 1)`, with the second's
            // parameter there, its rate along `x` and the bend between them.
            let pairs = [
                (circle([0.0, 1.4, 0.0], UP, 0.4), 1.5 * PI, 0.4, 3.5),
                (circle([0.0, 0.6, 0.0], UP, 0.4), 0.5 * PI, -0.4, 1.5),
                (line([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), 0.0, 1.0, 1.0),
            ];
            for (other, touch, rate, bend) in &pairs {
                let arc = (1.8 * eps / bend).sqrt();
                for x in [-arc, 0.0, arc] {
                    let (s, t) = (0.5 * PI - x, touch + x / rate);
                    let a = Span::new(&unit, (0.0, PI));
                    for span in [(t - 1.0, t), (t, t + 1.0)] {
                        let b = Span::new(other, span);
                        assert!(!at_an_angle(&a, &b, (s, t), band), "{other:?}, {x:e}");
                        let touches = |points: &[super::super::Meeting<f64>]| {
                            (points.iter())
                                .filter(|m| matches!(m.kind, MeetingKind::Touch { .. }))
                                .count()
                        };
                        let whole = carriers_meet((&a, s), (&b, t), band).unwrap();
                        assert_eq!(touches(&whole.points), 1, "{other:?}, {x:e}");
                        let over = meet(&a, &b, band).unwrap();
                        assert_eq!(touches(&over.points), 0, "{other:?}, {x:e}");
                    }
                }
            }
            let cross: Curve3<f64> = line([0.0, 1.0, 0.0], [1.0, 0.1, 0.0]);
            let (a, b) = (Span::new(&unit, (0.0, TAU)), Span::new(&cross, (0.0, 1.0)));
            assert!(at_an_angle(&a, &b, (0.5 * PI, 0.0), band));
        }
    }
}
