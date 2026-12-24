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

/// The plane `z = height`.
fn ground<T: geom_core::Decide>(height: f64) -> Surface<T> {
    let origin = Point3::new(T::zero(), T::zero(), T::from_f64(height));
    Surface::Plane {
        frame: geom::Frame::new(origin, Vec3::unit_z(), Vec3::unit_x()),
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
/// `3·at` under `ground` to `3·(1 − at)` over it, so it crosses it at the
/// parameter `at`, `x` bulges, and the one inner knot is at a half.
fn strut(at: f64, ground: f64) -> Curve3<f64> {
    let z = |t: f64| 3.0 * (t - at) + ground;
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
            // A ground of no exact height rounds the rows.
            for (at, height) in beside(zero)
                .into_iter()
                .flat_map(|at| [(at, 0.0), (at, 0.7)])
            {
                let carrier = strut(at, height).fixture_at(geom_core::lift::Stated(&T::from_f64));
                for (from, to) in [(0.0, at), (at, 1.0)] {
                    let span = Span::new(&carrier, (T::from_f64(from), T::from_f64(to)));
                    only_the_end(
                        &cross(&span, &ground(height), band(zero)),
                        &format!(
                            "ε {zero:e}, ground {height}, cut {:e} from the knot, [{from}, {to}]",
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
/// refuses, whichever of its ends is near, and though that end stands on
/// the plane exactly. Red where the pieces are joined for being short.
#[test]
fn an_edge_that_turns_back_at_the_knot_is_refused() {
    for zero in ZEROS {
        for (under, height) in [0.1, 0.5, 2.0]
            .into_iter()
            .flat_map(|height| [(0.4, height), (0.0, height)])
        {
            let (near, top) = (-under * zero, height * zero);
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
                let got = cross(&Span::new(&carrier, (0.0, 1.0)), &ground(0.0), band(zero));
                assert!(
                    got.is_err(),
                    "ε {zero:e}, from {under} ε under to {height} ε up: {got:?}"
                );
            }
        }
    }
}

/// **A knot between an end and a crossing says nothing of either**: an edge
/// that starts within ε of the plane, climbs one in a hundred and crosses
/// it past a knot, up to 90 ε along, has the one meeting that it has with no
/// knot there: the crossing, at its own place, joined to the end by a run
/// that is on the plane throughout. An end past ε refuses with the knot and
/// without it.
#[test]
fn a_crossing_far_along_the_run_is_read_as_with_no_knot() {
    for zero in [1e-6, 1e-9] {
        for under in [0.3, 0.6, 0.9, 1.5] {
            let root = 100.0 * under * zero;
            let read = |knot: Option<f64>| {
                // A straight edge, each control point at its own abscissa.
                let (knots, xs) = match knot {
                    Some(k) => (
                        vec![0.0, 0.0, 0.0, k, 1.0, 1.0, 1.0],
                        vec![0.0, 0.5 * k, 0.5 * (k + 1.0), 1.0],
                    ),
                    None => (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.5, 1.0]),
                };
                let points: Vec<_> = xs.iter().map(|&x| (x, 0.01 * (x - root))).collect();
                let carrier = spline(2, &knots, &points);
                cross(&Span::new(&carrier, (0.0, 1.0)), &ground(0.0), band(zero))
            };
            for knot in [None, Some(0.4 * root), Some(0.99 * root)] {
                let (got, told) = (read(knot), format!("ε {zero:e}, {under} ε, {knot:?}"));
                if under > 1.0 {
                    assert!(got.is_err(), "{told}: {got:?}");
                    continue;
                }
                let got = got.unwrap_or_else(|refusal| panic!("{told}: {refusal:?}"));
                let [meeting] = &got.meetings[..] else {
                    panic!("{told}: {got:?}")
                };
                assert!(
                    matches!(meeting.on_span, OnSpan::Joined { several: false, .. }),
                    "{told}: {got:?}"
                );
                assert!(
                    (meeting.place.value() - root).abs() < 1e-3 * zero,
                    "{told}: {got:?}"
                );
            }
        }
    }
}
