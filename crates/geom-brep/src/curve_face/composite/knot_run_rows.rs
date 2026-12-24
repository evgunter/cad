//! **A span end's run over a knot**: an edge that starts or stops at a
//! plane, beside a knot of its carrier, meets the plane there and nowhere
//! else, however short the piece between the end and the knot. A cut
//! through a loft leaves such edges wherever its plane passes near one of
//! the loft's knots.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Vec3};

use crate::curve_face::{CrossRefusal, Crossings, OnSpan, cross};
use crate::curve_pair::Span;

const ZEROS: [f64; 3] = [1e-6, 1e-9, 1e-12];

/// The plane `z = 0`.
fn ground<T: geom_core::Decide>() -> Surface<T> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A carrier of `degree` on `knots`, its control points `(x, 0, z)`.
fn spline(degree: usize, knots: &[f64], xz: &[(f64, f64)]) -> Curve3<f64> {
    let kv = KnotVector::clamped(knots.to_vec(), degree).unwrap();
    let control = xz.iter().map(|&(x, z)| Point3::new(x, 0.0, z)).collect();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(kv, control, vec![1.0; xz.len()]).unwrap(),
    ))
}

/// The corner edge of a barrel of four stations: `z` runs evenly from
/// `−3·at` to `3·(1 − at)`, so it crosses the ground at the parameter `at`,
/// `x` bulges, and the one inner knot is at a half.
fn strut(at: f64) -> Curve3<f64> {
    let z = |t: f64| 3.0 * (t - at);
    spline(
        2,
        &[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        &[
            (1.0, z(0.0)),
            (1.45, z(0.25)),
            (1.45, z(0.75)),
            (1.0, z(1.0)),
        ],
    )
}

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

/// Where the crossing stands from the knot: at it, one float step to each
/// side, and at shares and multiples of the band.
fn beside(zero: f64) -> Vec<f64> {
    let mut at = vec![0.5, 0.5_f64.next_down(), 0.5_f64.next_up()];
    for k in [0.1, 0.3, 1.0, 3.0, 9.0, 30.0] {
        at.extend([0.5 - k * zero, 0.5 + k * zero]);
    }
    at
}

fn only_the_end<T: geom_core::Decide + core::fmt::Debug>(
    got: &Result<Crossings<T>, CrossRefusal<T>>,
    told: &str,
) {
    let found = got
        .as_ref()
        .unwrap_or_else(|refusal| panic!("{told}: {refusal:?}"));
    assert_eq!(found.meetings.len(), 1, "{told}: {found:?}");
    assert!(
        matches!(found.meetings[0].on_span, OnSpan::End(_)),
        "{told}: {found:?}"
    );
}

/// **Each half of an edge cut at a plane beside a knot meets the plane at
/// its cut end alone.** Red (a window at the floor) where the end's run
/// stops at the knot, at one float step where a piece is read by its own
/// rows, and at `Interval` where a residual of no proved sign at a steep
/// end is a refusal.
#[test]
fn an_edge_cut_beside_a_knot_meets_the_plane_at_the_cut() {
    fn case<T: crate::ScalarLanes + geom_core::Decide + core::fmt::Debug>() {
        for zero in ZEROS {
            for at in beside(zero) {
                let carrier = strut(at).fixture_at(geom_core::lift::Stated(&T::from_f64));
                for (from, to) in [(0.0, at), (at, 1.0)] {
                    let span = Span::new(&carrier, (T::from_f64(from), T::from_f64(to)));
                    only_the_end(
                        &cross(&span, &ground(), band(zero)),
                        &format!(
                            "ε {zero:e}, cut {:e} from the knot, [{from}, {to}]",
                            at - 0.5
                        ),
                    );
                }
            }
        }
    }
    case::<f64>();
    case::<Interval>();
}

/// **An edge that turns back at the knot is no one run**: it comes up
/// through the plane, turns at the knot within the band of it, and goes
/// down again, so it meets the plane twice and no end stands for both. It
/// refuses, whichever of its ends is near. Red where the pieces are joined
/// for being short.
#[test]
fn an_edge_that_turns_back_at_the_knot_is_refused() {
    for zero in ZEROS {
        for height in [0.1, 0.5, 2.0] {
            let (near, top) = (-0.4 * zero, height * zero);
            // Of degree one, so the turn is at the knot; the short piece
            // climbs a metre a unit.
            let short = top - near;
            for (knot, z, x) in [
                (short, [near, top, -1.0], [0.0, short, 1.0]),
                (1.0 - short, [-1.0, top, near], [0.0, 1.0 - short, 1.0]),
            ] {
                let carrier = spline(
                    1,
                    &[0.0, 0.0, knot, 1.0, 1.0],
                    &[(x[0], z[0]), (x[1], z[1]), (x[2], z[2])],
                );
                let got = cross(&Span::new(&carrier, (0.0, 1.0)), &ground(), band(zero));
                assert!(got.is_err(), "ε {zero:e}, {height} ε up: {got:?}");
            }
        }
    }
}

/// **An edge that leaves an end within the band, passes a knot and crosses
/// the plane past the band of the end** crosses it there: the crossing is
/// its own and not the end's. The end is 0.9 ε under the plane and the
/// edge climbs one in a hundred, so the crossing is 90 ε along.
#[test]
fn a_crossing_far_along_the_run_is_its_own() {
    for zero in [1e-6, 1e-9] {
        let (knot, root) = (40.0 * zero, 90.0 * zero);
        let z = |x: f64| 0.01 * (x - root);
        let carrier = spline(
            1,
            &[0.0, 0.0, knot, 1.0, 1.0],
            &[(0.0, z(0.0)), (knot, z(knot)), (1.0, z(1.0))],
        );
        let got = cross(&Span::new(&carrier, (0.0, 1.0)), &ground(), band(zero)).unwrap();
        let inside: Vec<f64> = got
            .meetings
            .iter()
            .filter(|m| m.on_span == OnSpan::Inside)
            .map(|m| m.place.value())
            .collect();
        assert_eq!(inside.len(), 1, "ε {zero:e}: {got:?}");
        assert!(
            (inside[0] - root).abs() < 1e-3 * zero,
            "ε {zero:e}: {got:?}"
        );
    }
}
