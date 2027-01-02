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

use crate::curve_face::{CrossRefusal, Crossings, MeetingKind, OnSpan, Pose, cross};
use crate::curve_pair::{Span, SpanEnd};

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

/// **Two knots within the band of each other are passed as one is**: a
/// straight edge with knots at a half and 0.3 or 6 ε past it, cut before,
/// between and past them, by a plane and by a cone's wall. The whole edge
/// crosses once, inside, and each half meets the surface at its cut end
/// alone. Red where a run holds one piece within the band and no more.
#[test]
fn two_knots_within_the_band_are_one_run() {
    let half = 0.6_f64;
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half),
    ));
    // Each surface, a point of it, and the way the edge runs through it.
    let surfaces = [
        (ground(0.0), 0.0, (0.0, 1.0)),
        (cone, half.tan(), (1.0, 0.0)),
    ];
    for zero in ZEROS {
        for (gap, at) in [
            (0.3, vec![-1.0, 0.0, 0.15, 0.3, 0.5, 2.0]),
            (6.0, vec![-1.0, 0.0, 1.0, 3.0, 6.0, 7.0]),
        ] {
            let (first, second) = (0.5, 0.5 + gap * zero);
            for (at, (surface, on, (dx, dz))) in at
                .into_iter()
                .flat_map(|at| surfaces.iter().map(move |s| (at, s)))
            {
                let cut = 0.5 + at * zero;
                let points = [
                    0.0,
                    0.5 * first,
                    0.5 * (first + second),
                    0.5 * (second + 1.0),
                    1.0,
                ]
                .map(|t| (on + dx * (t - cut), dz * (t - cut)));
                let carrier = spline(2, &[0.0, 0.0, 0.0, first, second, 1.0, 1.0, 1.0], &points);
                let read = |span| cross(&Span::new(&carrier, span), surface, band(zero));
                let told = format!("ε {zero:e}, knots {gap} ε apart, cut {at} ε past, {surface:?}");
                let whole = read((0.0, 1.0)).unwrap_or_else(|e| panic!("{told}: {e:?}"));
                assert!(
                    matches!(&whole.meetings[..], [one] if matches!(one.on_span, OnSpan::Inside)
                        && (one.place.value() - cut).abs() < 1e-3 * zero),
                    "{told}: {whole:?}"
                );
                only_the_end(&read((0.0, cut)), &told);
                only_the_end(&read((cut, 1.0)), &told);
            }
        }
    }
}

/// **An edge that lies in the plane past a knot never crosses it there**:
/// it comes up to the plane, lies in it from one knot to the next, and then
/// stays, goes on through or turns back. From where it is on the plane to
/// where it leaves, it is read as lying in it; a span that holds a part off
/// the plane as well refuses, whichever end is on it, and one that stops
/// where the plane begins to hold it touches there.
#[test]
fn an_edge_that_lies_in_the_plane_past_a_knot_is_no_crossing() {
    for zero in ZEROS {
        for last in [0.0, 1.0, -1.0] {
            let carrier = spline(
                2,
                &[0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0],
                &[
                    (0.0, -1.0),
                    (0.15, 0.0),
                    (0.45, 0.0),
                    (0.8, 0.0),
                    (1.0, last),
                ],
            );
            let read = |from, to| {
                let span = Span::new(&carrier, (from, to));
                cross(&span, &ground(0.0), band(zero))
            };
            for from in [0.3 - zero, 0.3, 0.3 + zero] {
                let got = read(from, 0.5);
                assert!(
                    matches!(&got, Ok(c) if matches!(c.pose, Pose::Lies(_)) && c.meetings.is_empty()),
                    "ε {zero:e}, {last}, from {from}: {got:?}"
                );
                // Up to the knot the edge touches the plane at its own end.
                // One that runs past it, or on to the far end, holds a part
                // that lies in the plane.
                let got = read(0.0, from);
                if from <= 0.3 {
                    assert!(
                        matches!(&got, Ok(c) if matches!(&c.meetings[..], [m] if matches!(
                            (m.on_span, m.kind),
                            (OnSpan::End(SpanEnd::Stop), MeetingKind::Touch { .. })
                        ))),
                        "ε {zero:e}, {last}, [0, {from}]: {got:?}"
                    );
                } else {
                    assert!(got.is_err(), "ε {zero:e}, {last}, [0, {from}]: {got:?}");
                }
                let got = read(0.0, 1.0);
                assert!(got.is_err(), "ε {zero:e}, {last}, [0, 1]: {got:?}");
                if last != 0.0 {
                    let got = read(from, 1.0);
                    assert!(got.is_err(), "ε {zero:e}, {last}, [{from}, 1]: {got:?}");
                }
            }
        }
    }
}

/// **A bend beside the cut is not passed**: an edge that goes on through
/// the plane but bends at a knot has no tangent there, so the half that
/// holds a bend 0.3 or 3 ε from its cut refuses. Cut at the bend, or 30 ε
/// from it, each half meets the plane at its cut end alone, as the half
/// without the bend does at every distance.
#[test]
fn an_edge_cut_beside_a_bend_refuses_on_the_bends_side() {
    for zero in ZEROS {
        for past in [0.0, 0.3, 3.0, 30.0] {
            let (cut, under) = (0.5 + past * zero, 0.3 * past * zero);
            let carrier = spline(
                1,
                &[0.0, 0.0, 0.5, 1.0, 1.0],
                &[(0.0, -0.5 - under), (0.5, -under), (1.0, 0.15 - under)],
            );
            let read = |span| cross(&Span::new(&carrier, span), &ground(0.0), band(zero));
            let told = format!("ε {zero:e}, {past} ε past the bend");
            only_the_end(&read((cut, 1.0)), &told);
            if past == 0.0 || past == 30.0 {
                only_the_end(&read((0.0, cut)), &told);
            } else {
                let got = read((0.0, cut));
                assert!(got.is_err(), "{told}: {got:?}");
            }
        }
    }
}

/// **Pieces within the band that turn back at a corner are no one run,
/// however far the corner stands from the end**: the edge comes up through
/// the plane, turns within the band of it and comes back down to it half
/// a metre on, so it meets the plane at that end and once more past the
/// corner. The end stands for neither alone, and the edge refuses. The same
/// with the corner between two pieces that start the edge. Red where such a
/// piece joins the run without going the way the run goes: the end is then
/// far enough from the corner to be read as the one meeting.
#[test]
fn a_shallow_run_that_turns_back_far_from_the_end_is_refused() {
    for zero in ZEROS {
        for flip in [1.0, -1.0] {
            let up = 0.5 * zero * flip;
            // One turn before the end, and two after the start.
            for z in [&[-flip, up, 0.0][..], &[0.0, up, -up, flip]] {
                let pieces = (z.len() - 1) as f64;
                let share = |i: usize| i as f64 / pieces;
                let mut knots = vec![0.0];
                knots.extend((0..z.len()).map(share));
                knots.push(1.0);
                let points: Vec<_> = z.iter().enumerate().map(|(i, &z)| (share(i), z)).collect();
                let carrier = spline(1, &knots, &points);
                let got = cross(&Span::new(&carrier, (0.0, 1.0)), &ground(0.0), band(zero));
                assert!(got.is_err(), "ε {zero:e}, heights {z:?}: {got:?}");
            }
        }
    }
}
