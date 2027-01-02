//! **An end read ON whose piece flattens toward it**: the arc its meeting
//! carries, and the side `departure` reads past it (review of PR 9771).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use super::test_support_end_window::{
    FAR, NEAR, bezier, exact_side, ground, power, rational, straight,
};

/// Over `x = t` at the height `z`.
fn over(t: f64, z: f64) -> Point3<f64> {
    Point3::new(t, 0.0, z)
}

use crate::curve_face::Held;
use crate::curve_face::carrier_distance::{Leaves, departure_by_carrier};
use crate::curve_face::cross::{Walked, WindowOf};
use crate::curve_pair::{MeetFault, Span, SpanEnd};
use crate::roots::Unsettled;

/// Holds that an exact crossing stands between `near` and `far`, by its
/// exact sides there, and gives `near`: one stands at least that far.
fn crossing_past(net: &NurbsCurve3<f64>, surface: &Surface<f64>, near: f64, far: f64) -> f64 {
    let sides = [near, far].map(|t| exact_side(net, surface, t));
    assert!(sides[0] * sides[1] < 0, "[{near}, {far}]: {sides:?}");
    near
}

/// The arc of the one meeting `walked` holds, an end's, with no window.
fn the_ends_arc<T: geom_core::Real>(walked: &Walked<T>) -> T {
    match &walked.held[..] {
        [Held::Composite(super::Bracket::End { arc, .. })] if walked.windows.is_empty() => *arc,
        _ => panic!("the end's meeting alone: {walked:?}"),
    }
}

/// [`the_ends_arc`] on `net` from `t0` on.
fn start_arc(net: &NurbsCurve3<f64>, t0: f64, band: Band) -> f64 {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    the_ends_arc(&super::method(
        &Span::new(&carrier, (t0, 1.0)),
        &ground(),
        band,
    ))
}

/// The walk from `t0` on answers nothing on `net` and refuses its start, a
/// tangency.
fn assert_refused_at(net: &NurbsCurve3<f64>, t0: f64, band: Band) {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let walked = super::method(&Span::new(&carrier, (t0, 1.0)), &ground(), band);
    assert!(
        walked.held.is_empty()
            && matches!(
                walked.windows[..],
                [((lo, _), WindowOf::Stretch(MeetFault::Unsettled(Unsettled::Tangency)), _)] if lo == t0
            ),
        "{walked:?}"
    );
}

/// **An end meeting's arc holds the crossing past a flattening end.** The
/// carrier `z = a((t - m)^5 - (r0 - m)^5)` over `x = t`, flat at `0.475`,
/// crosses the ground at `0.45`; the span starts at `0.5`, `0.95` of the
/// zero band off it. The run inward is `0.021` long, short of the
/// crossing's `0.05`. So for a cubic and a quintic that cross `0.3` past
/// their start. Red where the arc drops its outward term.
#[test]
fn an_end_meetings_arc_holds_the_crossing_past_a_flattening_end() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    for (p, m, r0, t0) in [
        (5, 0.475, 0.45, 0.5),
        (3, 0.155, 0.02, 0.32),
        (5, 0.155, 0.02, 0.32),
    ] {
        let net = power(p, (m, r0), (t0, 0.95e-9), over);
        let apart = t0 - crossing_past(&net, &ground(), r0 + 1e-6, r0 - 1e-6);
        let arc = start_arc(&net, t0, band);
        assert!(
            arc >= apart,
            "degree {p}: the arc {arc:e} is short of the crossing, {apart:e} past the end"
        );
    }
}

/// The arc of the touch the walk from `0` on answers at `net`'s start,
/// alone and with no window.
fn touch_arc(net: &NurbsCurve3<f64>, band: Band) -> f64 {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let walked = super::method(&Span::new(&carrier, (0.0, 1.0)), &ground(), band);
    match walked.held[..] {
        [
            Held::Composite(super::Bracket::End {
                arc, touch: true, ..
            }),
        ] if walked.windows.is_empty() => arc,
        _ => panic!("the start's touch alone: {walked:?}"),
    }
}

/// **A continuation past its pole shows no crossing.** The rational
/// `z = ε(0.06 + 0.6t + 20t²)/(t + 0.12)` stands half a zero band off the
/// ground at its start and never meets it, and its weight changes sign at
/// `-0.12`, past which `z` is far below: its start is a touch, turned
/// `0.0025` past it. Red where `walk::outward` reads a continuation whose
/// weight row is not positive (`sup_speed`'s guard).
#[test]
fn a_continuation_past_its_pole_shows_no_crossing() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let weights = [0.12, 0.62, 1.12];
    let net = [(0.0, 0.06), (0.06, 0.36), (1.12, 20.66)]
        .iter()
        .zip(weights)
        .map(|(&(x, z), w)| over(x / w, zero * z / w))
        .collect();
    assert!(touch_arc(&rational(net, weights.to_vec()), band) > 0.0025);
}

/// **An end read ON whose piece crosses nowhere past it is a touch where
/// its turn past the end is bounded, and refuses typed where nothing is**.
/// `z = 100ε(t + 0.01)² + ε/2` stands within the zero band at its start and
/// never meets the ground: it turns `0.01` past its start, and the arc
/// is the run inside the span and that beside it. `z = a(t + 1.5)⁶` touches the ground further out than the
/// piece is long, where no continuation is read. Red where either is
/// answered with an arc that holds neither a crossing nor a turn.
#[test]
fn an_end_read_on_with_no_crossing_past_it_is_a_touch_or_refuses() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let z = |blossom: f64| zero * (100.0 * blossom + 0.5);
    let net = bezier(vec![
        over(0.0, z(0.01 * 0.01)),
        over(0.5, z(0.01 * 1.01)),
        over(1.0, z(1.01 * 1.01)),
    ]);
    let arc = touch_arc(&net, band);
    // The run inside the span, to the band's escalation, and the turn past it.
    let run = (9.5f64 / 100.0).sqrt() - 0.01;
    assert!((run + 0.01..0.5).contains(&arc), "{arc}");
    let net = power(6, (-1.5, -1.5), (0.0, 0.9 * zero), over);
    assert_refused_at(&net, 0.0, band);
}

/// **`departure` reads the side past an end's run**: `z = A(t + 0.05)^5
/// (1 - t)`, `A` of `200` and `300` zero bands, leaves its start, which
/// reads ON, upward and comes down on the ground at its other end. The
/// middle of the whole span stands in the band's gap and the middle past
/// the start's run is decided above.
#[test]
fn a_departure_from_an_end_read_on_is_read_past_its_run() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let d = 0.05f64;
    for size in [200.0, 300.0] {
        // `(t + d)^5` has the Bernstein coefficients `d^(5-k)(1 + d)^k`;
        // times `1 - t` in degree six, `(6 - k)/6` of them.
        let net = (0..=6i32)
            .map(|k| {
                let share = f64::from(6 - k) / 6.0;
                let z = if k == 6 {
                    0.0
                } else {
                    d.powi(5 - k) * (1.0 + d).powi(k)
                };
                Point3::new(f64::from(k) / 6.0, 0.0, size * zero * share * z)
            })
            .collect();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(bezier(net)));
        let got = departure_by_carrier(
            // Any reading: the row reads the side, not what decided it.
            crate::WallRead::Kind,
            &Span::new(&carrier, (0.0, 1.0)),
            SpanEnd::Start,
            &ground(),
            band,
        );
        assert!(matches!(got, Ok(Leaves::Above)), "{size}: {got:?}");
    }
}

/// A kilometre out: a 1 km cylinder, and a carrier `1` long that leaves its
/// wall along a ruling, `h(t) = a(t - 0.4)^p` off it and `top` off at
/// `t = 1`, reversed so it comes in to the wall; with the parameter it
/// stands `off` at.
fn a_kilometre_out(p: i32, top: f64, off: f64) -> (NurbsCurve3<f64>, Surface<f64>, f64) {
    let (r0, axis) = (0.4, Vec3::new(0.3, 0.5, 0.81));
    let axis = axis * (1.0 / axis.norm());
    let n = axis.cross(Vec3::new(0.1, 0.9, 0.3));
    let n = n * (1.0 / n.norm());
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, n),
        radius: geom::Radius::fixture(1000.0, Tol::witness()),
    };
    let q = Point3::origin() + n * 1000.0;
    let at = |t: f64, h: f64| q + axis * (1.0 - t) + n * h;
    let forward = power(p, (r0, r0), (1.0, top), at);
    let net = bezier(forward.control().iter().rev().copied().collect());
    let stop = 1.0 - (r0 + 0.6 * f64::powf(off / top, 1.0 / f64::from(p)));
    (net, wall, stop)
}

/// **An end meeting's arc holds the exact crossing a kilometre out**, at
/// both scalars. The span
/// stops `c` zero bands off the wall, so the stop reads ON and the
/// crossing stands past it. The wall's residual rounds at about `1e-13`
/// there, which moves the quintic's exact crossing to `0.6142`, and a
/// continuation multiplies it: at `f64` the quintic's
/// computed side changes short of the exact root. Red where
/// `walk::outward` takes a computed side for the model's, and at
/// `Interval` where the end's arc is the band's escalation alone, or its
/// reach is not halved in (`3.3` times the crossing's distance, against
/// `2.0`).
#[test]
fn an_end_meetings_arc_holds_the_exact_crossing_a_kilometre_out() {
    let lift = |x: f64| Interval::from_bounds(x, x);
    for (p, top, zero, offs, near, exact) in [
        (
            5,
            1.2e-6 / test_utils::least_eps(),
            test_utils::least_eps(),
            &[0.70, 0.77, 0.84, 0.91][..],
            0.6141,
            false,
        ),
        (3, 1e2, 1e-9, &[0.003], 0.6031, true),
    ] {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        for c in offs {
            let (net, wall, stop) = a_kilometre_out(p, top * zero, c * zero);
            let apart = crossing_past(&net, &wall, near, near + 2e-4) - stop;
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
            let arc = if exact {
                let carrier = carrier.fixture_at(geom_core::lift::Stated(&lift));
                let wall = wall.fixture_at(geom_core::lift::Stated(&lift));
                let span = Span::new(&carrier, (lift(0.0), lift(stop)));
                the_ends_arc(&super::method(&span, &wall, band)).hi()
            } else {
                the_ends_arc(&super::method(
                    &Span::new(&carrier, (0.0, stop)),
                    &wall,
                    band,
                ))
            };
            assert!(
                arc >= apart,
                "degree {p}, c {c}: the arc {arc:e} is short of the crossing, {apart:e} past the stop"
            );
            // A side proved at once is read right past the crossing.
            assert!(
                !exact || arc <= 2.5 * apart,
                "degree {p}, c {c}: the arc {arc:e} stands far past the crossing, {apart:e}"
            );
        }
    }
}

/// **A side read widths past an end counts its rounding's growth.** The
/// cubic carrier a kilometre out, `8·10³` zero bands off at its far end, on
/// a span `0.3` long that stops `0.742` of a band off the wall. Within a
/// width past the stop the continuation reads on the other side by more
/// than a piece's rounding, never by the `(1 + 2x)⁶` times that a reading
/// `x` widths out carries, so the stop refuses. Red where
/// `walk::outward`'s growth is one.
#[test]
fn a_side_read_widths_past_an_end_counts_its_roundings_growth() {
    let zero = 2e-12;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let (net, wall, stop) = a_kilometre_out(3, 8e3 * zero, 0.742 * zero);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let walked = super::method(&Span::new(&carrier, (stop - 0.3, stop)), &wall, band);
    assert!(
        walked.held.is_empty()
            && matches!(
                walked.windows[..],
                [((_, hi), WindowOf::Stretch(MeetFault::Unsettled(Unsettled::Tangency)), _)] if hi == stop
            ),
        "{walked:?}"
    );
}

/// **An end decided off the surface is no meeting, though its form reads
/// within the band.** A straight cubic 1 m long meets the thin ring at the
/// sine `10⁻⁴`; at `10⁻⁹` the span starts six zero bands short of the
/// crossing by the residual, which decides the start off the ring, while
/// the composite's metered form reads it within the band. Nothing is
/// answered and nothing refuses. Red where `past_the_end` and `settle`
/// both take an end decided off for one read ON.
#[test]
fn an_end_decided_off_the_surface_is_no_meeting() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let (net, ring) = straight(
        ("torus", (100.0, 0.1)),
        1e-4,
        (3, 1.0, 0.37),
        (NEAR, Tol::witness()),
    );
    let start = 0.370_06;
    assert!(crate::implicit_residual(&ring, net.eval(start)).abs() > band.escalate());
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let walked = super::method(&Span::new(&carrier, (start, 1.0)), &ring, band);
    assert!(
        walked.roots.is_empty() && walked.windows.is_empty(),
        "no meeting and no refusal: {walked:?}"
    );
}

/// **A steep end whose residual rounds to the far side's sign is the
/// end's meeting, its arc holding the crossing** (`near_end`'s arm where
/// the residual closes no bracket). A straight cubic `0.002` long meets
/// the thin ring at the sine `0.1`; at `2·10⁻¹³` the span starts a band of
/// arc past the exact crossing. Red where that arm's arc is zero.
#[test]
fn a_steep_ends_meeting_with_no_bracket_holds_the_crossing_in_its_arc() {
    let len = 0.002;
    let (net, ring) = straight(
        ("torus", (100.0, 0.1)),
        1e-1,
        (3, len, 0.37),
        (NEAR, Tol::witness()),
    );
    let band = Band::linear_at(Tol::witness(), 2e-13).unwrap();
    let start = 0.370_000_000_072_818_25;
    let apart = (start - crossing_past(&net, &ring, start - 0.9e-10, start - 1.1e-10)) * len;
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let arc = the_ends_arc(&super::method(
        &Span::new(&carrier, (start, 1.0)),
        &ring,
        band,
    ));
    assert!(
        arc >= apart,
        "the arc {arc:e} is short of the crossing, {apart:e} past the start"
    );
}

/// **The same arm refuses where nothing bounds the crossing.** A straight
/// cubic normal to a plane, far from the origin, on a span twelve bands
/// long at `10⁻¹²` that starts at the crossing: within a width past the
/// start the other side stands under the reading's rounding. Red where
/// that arm answers an arc no crossing was bounded by.
#[test]
fn a_steep_end_on_a_span_of_twelve_bands_refuses() {
    let (net, wall) = straight(
        ("plane", (0.0, 0.0)),
        1.0,
        (3, 1.0, 0.37),
        (FAR, Tol::witness()),
    );
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let start = 0.369_999_999_999_999_83;
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let walked = super::method(&Span::new(&carrier, (start, start + 12e-12)), &wall, band);
    assert!(
        walked.held.is_empty()
            && matches!(
                walked.windows[..],
                [((lo, _), WindowOf::Stretch(MeetFault::Unsettled(Unsettled::Tangency)), _)] if lo == start
            ),
        "{walked:?}"
    );
}
