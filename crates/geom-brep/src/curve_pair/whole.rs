//! **Two curves about a point of both, read past their spans' ends**: what a
//! reader asks where an edge stops.
//!
//! A touch is an arc, and an edge can stop anywhere in it, before the place
//! where the two curves come nearest or after. The angle between them at the
//! edge's end is then as arbitrary as at any other point of the arc. The
//! touch itself is the two carriers', and [`meet`] of the spans need not name
//! it: it lies past the end, or the end's own meeting stands for it. So a
//! reader at an end first asks [`at_an_angle`], and where that is not proved
//! it reads the touch off [`carriers_meet`]. The touch says whether its arc
//! holds the point ([`super::Parting::inside_first_by`]), and where along each
//! curve the arc ends ([`super::Parting::ends`]).

use geom_core::{Band, Decide, Margin};

use super::pose::EdgePairPose;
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

/// **How the carriers of two spans meet about the in-band pair `(s, t)`**,
/// past the spans' ends: [`meet`] of each carrier from the place before the
/// pair where it stands clear of the other to the place after (`window`).
/// Neither window has an end that meets, so a touch is on the list as one.
///
/// **What the carriers do elsewhere is not asked.** Two that pass in the
/// band's gap a third of a turn away would refuse the whole of their meeting,
/// and say nothing of the pair. Nothing is lost by the cut: the pair is in the
/// band, and so is all of the stretch that a touch about it has, so the stretch
/// ends inside the windows.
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
        Method::Closed(_) => meet(&window(a, s, b, band), &window(b, t, a, band), band),
    }
}

/// **`span`'s carrier about its parameter `at`, out to where it is clear of
/// `other`'s** either way: past twice the escalation, which is where a touch's
/// arc ends ([`super::Parting::ends`]). A conic that is nowhere clear one way
/// within half a turn is taken whole, its seam across from `at`.
///
/// The places are found by doubling, so each is within twice the first clear
/// one. They are proved clear ([`geom::Curve3::clearance`]), and a carrier whose
/// box proves none is taken as far as the search goes.
fn window<'a, T: Decide>(
    span: &Span<'a, T>,
    at: T,
    other: &Span<'_, T>,
    band: Band,
) -> Span<'a, T> {
    /// The most doublings: from a few bands to past any coordinate.
    // work-bound: construction — a line or a spline is met out to the last place read, unproved clear
    const DOUBLINGS: u32 = 80;
    let carrier = span.carrier();
    let round = carrier.conic().is_some();
    let clear = crate::half_angle::clear_of_a_touch::<T>(band);
    let first = clear / geom::carrier_speed::speed_sup(carrier).get();
    let two = T::from_f64(2.0);
    let out = |way: T| {
        let mut run = first;
        for _ in 0..DOUBLINGS {
            if round
                && geom_core::k_stats::proved(
                    EdgePairPose::Clear,
                    Margin::sign_of(run - T::pi()),
                    "a carrier short of half a turn is read on",
                )
            {
                return None;
            }
            let away = other.carrier().clearance(carrier.eval(at + way * run));
            let room = away.map_or_else(|| -clear, |away| away - clear);
            if geom_core::k_stats::proved(
                EdgePairPose::Clear,
                Margin::of(room),
                "a place further out is read",
            ) {
                return Some(run);
            }
            run = run * two;
        }
        (!round).then_some(run)
    };
    let (back, on) = (out(-T::one()), out(T::one()));
    match (back, on) {
        (Some(back), Some(on)) => Span::new(carrier, (at - back, at + on)),
        _ => Span::new(carrier, (at - T::pi(), at + T::pi())).endless(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod whole_rows {
    use core::f64::consts::{PI, TAU};

    use geom::Curve3;
    use geom_core::Band;

    use super::super::meet_rows::{circle, line};
    use super::super::pose::Pose;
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

    /// **What the carriers do far from the pair is not asked.** A circle that
    /// touches an ellipse of its own width at one tip, and passes the other
    /// three bands off: whole, the two refuse for the far one, and about the
    /// touch they are read. Red where either is met over its whole turn.
    #[test]
    fn a_near_miss_across_the_carriers_leaves_a_touch_read() {
        for eps in [1e-9, 1e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let off = 1.5 * eps;
            let round = circle([off, 0.0, 0.0], UP, 1.0 - off);
            let long = Curve3::ellipse(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(1.0),
                geom_core::Size::fixture(0.5),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            )
            .unwrap();
            let [a, b] = [&round, &long].map(|c| Span::new(c, (-0.3, 0.3)));
            let turn = |c| Span::new(c, (-PI, PI)).endless();
            assert!(meet(&turn(&round), &turn(&long), band).is_err());
            // What is read past the far one is of the arc, and no pose of the
            // whole curves.
            for (one, two) in [(&a, &b), (&b, &a)] {
                let pose = super::super::pose::pose(one, two, band);
                assert!(matches!(pose, Ok(Pose::Generic(_))), "{pose:?}");
            }
            for met in [
                carriers_meet((&a, 0.0), (&b, 0.0), band),
                carriers_meet((&b, 0.0), (&a, 0.0), band),
            ] {
                let met = met.unwrap().points;
                assert!(
                    matches!(met[..], [m] if matches!(m.kind, MeetingKind::Touch { .. })),
                    "{met:?}"
                );
            }
        }
    }
}
