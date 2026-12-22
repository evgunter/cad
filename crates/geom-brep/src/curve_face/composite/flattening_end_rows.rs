//! **An end read ON whose piece flattens toward it**: the arc its meeting
//! carries, and the side `departure` reads past it (review of PR 9771).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::test_support_end_window::{NEAR, exact_root, straight};
use crate::curve_face::Held;
use crate::curve_face::carrier_distance::{Leaves, departure};
use crate::curve_pair::{MeetFault, Span, SpanEnd};
use crate::roots::Unsettled;

fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn bezier(net: Vec<Point3<f64>>) -> NurbsCurve3<f64> {
    let p = net.len() - 1;
    let mut knots = vec![0.0; p + 1];
    knots.extend(vec![1.0; p + 1]);
    NurbsCurve3::new(
        KnotVector::clamped(knots, p).unwrap(),
        net,
        vec![1.0; p + 1],
    )
    .unwrap()
}

/// The carrier `z = a((t - m)^p - (r0 - m)^p)` over `x = t`, which crosses
/// the ground at `r0`, `a` putting it `off` above the ground at `t0`.
fn power(p: i32, (m, r0): (f64, f64), (t0, off): (f64, f64)) -> NurbsCurve3<f64> {
    let a = off / ((t0 - m).powi(p) - (r0 - m).powi(p));
    let net = (0..=p).map(|i| {
        let blossom = (-m).powi(p - i) * (1.0 - m).powi(i);
        let z = a * (blossom - (r0 - m).powi(p));
        Point3::new(f64::from(i) / f64::from(p), 0.0, z)
    });
    bezier(net.collect())
}

/// The arc of the one meeting the walk answers on `net` from `t0` on: its
/// start's, with no window.
fn start_arc(net: &NurbsCurve3<f64>, t0: f64, band: Band) -> f64 {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let walked = super::method(&Span::new(&carrier, (t0, 1.0)), &ground(), band);
    match &walked.held[..] {
        [Held::Composite(super::Bracket::End { at, arc, .. })]
            if *at == t0 && walked.windows.is_empty() =>
        {
            *arc
        }
        _ => panic!("the start's meeting alone: {walked:?}"),
    }
}

/// **An end meeting's arc holds the crossing past a flattening end.** The
/// carrier `z = a((t - m)^p - (r0 - m)^p)` over `x = t`
/// crosses the ground at `r0 = 0.02`; the span starts at `0.32`, `0.95`
/// of the zero band off it. The whole-width continuation is not
/// monotone and the shorter ones do not reach the crossing, so past the
/// end the arc is the whole continuation, on which `f` changes sign. The
/// run inward is `0.25` long at degree 3 and `0.115` at degree 5, short of
/// the crossing's `0.3`: red where that arm adds nothing to it
/// (`walk::outward`'s `whole` zero), or adds the band's escalation.
#[test]
fn an_end_meetings_arc_holds_the_crossing_past_a_flattening_end() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let (r0, t0) = (0.02, 0.32);
    for p in [3, 5] {
        let net = power(p, (r0 + 0.45 * (t0 - r0), r0), (t0, 0.95e-9));
        let root = exact_root(&net, &ground(), (0.0, t0)).unwrap();
        let arc = start_arc(&net, t0, band);
        assert!(
            arc >= t0 - root.0,
            "degree {p}: the arc {arc:e} is short of the crossing, {:e} past the end",
            t0 - root.0
        );
    }
}

/// **A monotone continuation's bracket carries the arc to the crossing**:
/// the same carrier at degree 9, flat at `0.15`, crossing at `0.25`, the
/// span from `0.6`, `0.95` of the zero band off. The whole-width
/// continuation ends at `0.2` and is monotone, and the run inward is
/// `0.13` long against the crossing's `0.35`. Red where the bracket's
/// reach is dropped (`walk::outward`'s `reach * speed` zero).
#[test]
fn an_end_meetings_arc_holds_the_crossing_a_monotone_continuation_brackets() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let t0 = 0.6;
    let net = power(9, (0.15, 0.25), (t0, 0.95e-9));
    assert!(
        net.eval(0.24).z < 0.0 && net.eval(0.26).z > 0.0,
        "the crossing stands past 0.24"
    );
    let arc = start_arc(&net, t0, band);
    assert!(
        (t0 - 0.24..0.6).contains(&arc),
        "the arc {arc:e} holds the crossing, 0.35 past the end, by its bracket"
    );
}

/// **The run inward carries the arc where rounding moves the crossing
/// inside the span**: a straight cubic `0.002` long meeting a 1 km
/// cylinder at the sine `10⁻³`, at `10⁻¹²`, stopped `143` bands past the
/// oracle's root. The form reads no crossing on the piece, and its
/// continuation's stands `116` bands past the stop. Red where
/// `past_the_end` drops the run's length from the arc.
#[test]
fn an_end_meetings_run_holds_the_crossing_its_continuation_misses() {
    let len = 0.002;
    let (net, wall) = straight(
        ("cylinder", (1000.0, 0.0)),
        1e-3,
        (3, len, 0.37),
        (NEAR, Tol::witness()),
    );
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let root = exact_root(&net, &wall, (0.369, 0.371)).unwrap();
    let stop = root.0 + 143.0 * band.zero() / len;
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let walked = super::method(&Span::new(&carrier, (0.0, stop)), &wall, band);
    assert!(
        matches!(
            &walked.held[..],
            [Held::Composite(super::Bracket::End { at, arc, .. })]
                if *at == stop && *arc >= (stop - root.0) * len
        ),
        "{walked:?}"
    );
}

/// **An end read ON whose piece crosses nowhere past it refuses typed**:
/// `z = 100ε(t + 0.01)² + ε/2` stands within the zero band at its start
/// and never meets the ground, so no continuation bounds a crossing. Red
/// where the end is answered with an arc no crossing was bounded by.
#[test]
fn an_end_read_on_with_no_crossing_past_it_refuses() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let z = |blossom: f64| zero * (100.0 * blossom + 0.5);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(bezier(vec![
        Point3::new(0.0, 0.0, z(0.01 * 0.01)),
        Point3::new(0.5, 0.0, z(0.01 * 1.01)),
        Point3::new(1.0, 0.0, z(1.01 * 1.01)),
    ])));
    let walked = super::method(&Span::new(&carrier, (0.0, 1.0)), &ground(), band);
    assert!(
        walked.held.is_empty()
            && matches!(
                walked.windows[..],
                [((lo, _), MeetFault::Unsettled(Unsettled::Tangency), _)] if lo == 0.0
            ),
        "{walked:?}"
    );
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
        let got = departure(
            &Span::new(&carrier, (0.0, 1.0)),
            SpanEnd::Start,
            &ground(),
            band,
        );
        assert!(matches!(got, Ok(Leaves::Above)), "{size}: {got:?}");
    }
}
