//! **An end read ON whose piece flattens toward it**: the arc its meeting
//! carries, and the side `departure` reads past it (review of PR 9771).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::test_support_end_window::exact_root;
use crate::curve_face::Held;
use crate::curve_face::carrier_distance::{Leaves, departure};
use crate::curve_pair::{Span, SpanEnd};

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

/// **An end meeting's arc holds the crossing past the end, or the end
/// refuses.** The carrier `z = a((t - m)^p - (r0 - m)^p)` over `x = t`
/// crosses the ground at `r0 = 0.02`; the span starts at `0.32`, `0.95`
/// of the zero band off it. The whole-width continuation is not
/// monotone and the shorter ones do not reach the crossing, so the arc is
/// the run inward plus the band's escalation: `0.25` at degree 3 and
/// `0.115` at degree 5, short of `0.3`.
#[test]
fn an_end_meetings_arc_holds_the_crossing_past_a_flattening_end() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let (r0, t0) = (0.02, 0.32);
    let m = r0 + 0.45 * (t0 - r0);
    for p in [3i32, 5] {
        let f = |t: f64| (t - m).powi(p) - (r0 - m).powi(p);
        let a = 0.95 * zero / f(t0);
        let net = bezier(
            (0..=p)
                .map(|i| {
                    let blossom = (-m).powi(p - i) * (1.0 - m).powi(i);
                    Point3::new(
                        f64::from(i) / f64::from(p),
                        0.0,
                        a * (blossom - (r0 - m).powi(p)),
                    )
                })
                .collect(),
        );
        let root = exact_root(&net, &ground(), (0.0, t0)).unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let walked = super::method(&Span::new(&carrier, (t0, 1.0)), &ground(), band);
        for held in &walked.held {
            let arc = held.reach();
            assert!(
                arc.is_some_and(|arc| arc >= t0 - root.0),
                "degree {p}: the arc {arc:?} is short of the crossing, {} past the end",
                t0 - root.0
            );
        }
        assert!(matches!(&walked.held[..], [] | [Held::Composite(_)]));
    }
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
