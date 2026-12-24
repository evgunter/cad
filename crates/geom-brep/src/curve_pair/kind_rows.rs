//! **What each arm of the table says a meeting is** (`kind`): a crossing, a
//! touch with its arc, an end, a run's point, or undecided.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;
use std::sync::Arc;

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Real, Vec3};

use super::meet_rows::{circle, flat_ellipse, line};
use super::{Meeting, MeetingKind, Meetings, Span, TouchArc, meet, walk};

const UP: [f64; 3] = [0.0, 0.0, 1.0];

type Side = (Curve3<f64>, (f64, f64));

fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

/// The parabola `y = x²·k`, `x` from `−1` to `1`, as a spline over `[0, 1]`.
fn parabola(k: f64) -> Side {
    let vector = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let points = [(-1.0, k), (0.0, -k), (1.0, k)].map(|(x, y)| Point3::new(x, y, 0.0));
    let net = geom::NurbsCurve3::new(vector, points.to_vec(), vec![1.0; 3]).unwrap();
    (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0))
}

/// The line along `x` at the height `y`, `x` from `−1.5` to `1.5`.
fn level(y: f64) -> Side {
    (line([-1.5, y, 0.0], [1.0, 0.0, 0.0]), (0.0, 3.0))
}

fn read(x: &Side, y: &Side, eps: f64) -> Meetings<f64> {
    meet(&Span::new(&x.0, x.1), &Span::new(&y.0, y.1), band(eps))
        .unwrap_or_else(|e| panic!("ε {eps:e}, {x:?} and {y:?}: {:?}", e.fault))
}

/// The coplanar touches, one per closed form and one for the subdivision,
/// with the relative curvature at the touch.
fn touches() -> [(&'static str, Side, Side); 5] {
    let whole = (0.0, TAU);
    let unit = || circle([0.0; 3], UP, 1.0);
    [
        (
            "a circle and a line",
            (unit(), (-1.0, 1.0)),
            (line([1.0, -1.0, 0.0], [0.0, 1.0, 0.0]), (0.0, 2.0)),
        ),
        (
            "a circle inside another",
            (unit(), (-1.0, 1.0)),
            (circle([0.75, 0.0, 0.0], UP, 0.25), (-1.0, 1.0)),
        ),
        (
            "a circle outside another",
            (unit(), (-1.0, 1.0)),
            (circle([1.5, 0.0, 0.0], UP, 0.5), (2.0, 4.0)),
        ),
        (
            "an ellipse inside another",
            (flat_ellipse([0.0, 0.0], [1.0, 0.0], 2.0, 1.0), whole),
            (flat_ellipse([0.0, 0.5], [1.0, 0.0], 1.0, 0.5), whole),
        ),
        (
            "an ellipse and a circle outside it",
            (flat_ellipse([0.0, 0.0], [1.0, 0.0], 2.0, 1.0), whole),
            (circle([0.0, 1.5, 0.0], UP, 0.5), whole),
        ),
    ]
}

/// The one touch of `met` and its arc.
fn touch(met: &Meetings<f64>, what: &str) -> (Meeting<f64>, TouchArc<f64>) {
    match met.points[..] {
        [
            m @ Meeting {
                kind: MeetingKind::Touch { arc },
                ..
            },
        ] => (m, arc),
        _ => panic!("{what}: one touch, read {met:?}"),
    }
}

/// **A touch says so, and its arc's ends stand where the curves have
/// parted**: about twice the escalation apart, one either side of the
/// touch, the second curve on one side of the first at both. In either
/// order of the spans, at three ε. Red where a contact is handed out as a
/// crossing, or an arc's ends fall on one side of the touch or inside the
/// band.
#[test]
fn a_touchs_arc_ends_where_the_curves_have_parted() {
    for eps in [1e-6, 1e-9, 1e-12] {
        for (what, x, y) in touches() {
            for (a, b, order) in [(&x, &y, "as given"), (&y, &x, "swapped")] {
                let what = format!("ε {eps:e}, {what}, {order}");
                let (m, arc) = touch(&read(a, b, eps), &what);
                let at = |(s, t): (f64, f64)| {
                    let (p, d) = a.0.ders1(s);
                    let w = b.0.eval(t) - p;
                    let left = Vec3::new(0.0, 0.0, 1.0).cross(d).normalize();
                    (w.norm(), left.dot(w), p - m.point, d.normalize())
                };
                let [one, other] = arc.ends.map(at);
                for (gap, ..) in [one, other] {
                    assert!(
                        gap > 10.0 * eps * 1.5 && gap < 10.0 * eps * 8.0,
                        "{what}: the curves stand {gap:e} apart at an end"
                    );
                }
                // Along the arc the two run alike or opposite throughout, so
                // the sign of the tangents' cosine is one, whichever point
                // of it is read (`reduce::sheets_part` in topo).
                let cosine = |(s, t): (f64, f64)| {
                    let (da, db) = (a.0.ders1(s).1.normalize(), b.0.ders1(t).1.normalize());
                    da.dot(db)
                };
                let [first, last] = arc.ends.map(cosine);
                assert!(
                    first * last > 0.0 && first.abs() > 0.99 && last.abs() > 0.99,
                    "{what}: the tangents run on one line, {first} {last}"
                );
                assert!(
                    one.1 * other.1 > 0.0,
                    "{what}: the second runs on one side, {one:?} {other:?}"
                );
                assert!(
                    one.2.dot(one.3) * other.2.dot(one.3) < 0.0,
                    "{what}: an end either side of the touch, {one:?} {other:?}"
                );
            }
        }
    }
}

/// **The kind is the same at an enclosing scalar**: each touch at
/// `Interval`, over points, is a touch.
#[test]
fn a_touch_is_one_at_an_enclosure() {
    let lift = geom_core::lift::Stated(Interval::from_f64);
    for (what, x, y) in touches() {
        let at = |(c, (t0, t1)): &Side| {
            let span = (Interval::from_f64(*t0), Interval::from_f64(*t1));
            (c.fixture_at(lift), span)
        };
        let (x, y) = (at(&x), at(&y));
        let met = meet(&Span::new(&x.0, x.1), &Span::new(&y.0, y.1), band(1e-9))
            .unwrap_or_else(|e| panic!("{what}: {:?}", e.fault));
        assert!(
            matches!(
                met.points[..],
                [Meeting {
                    kind: MeetingKind::Touch { .. },
                    ..
                }]
            ),
            "{what}: {met:?}"
        );
    }
}

/// **A crossing says so**, by every arm: two lines, a line across a
/// circle, two circles, an ellipse across a circle, two circles in two
/// planes, and the walk's parabola and line. Either order.
#[test]
fn every_arm_says_its_crossings() {
    let whole = (0.0, TAU);
    let round = |x: f64| (circle([x, 0.0, 0.0], UP, 1.0), whole);
    let across = (line([-2.0, 0.3, 0.0], [1.0, 0.0, 0.0]), (0.0, 4.0));
    let pairs = [
        (
            "two lines",
            across.clone(),
            (line([0.0, -1.0, 0.0], [0.1, 1.0, 0.0]), (0.0, 2.0)),
            1,
        ),
        ("a line across a circle", across, round(0.0), 2),
        ("two circles", round(0.0), round(1.0), 2),
        (
            "an ellipse across a circle",
            (flat_ellipse([0.0, 0.0], [1.0, 0.0], 2.0, 0.5), whole),
            round(0.0),
            4,
        ),
        (
            "two circles in two planes",
            round(0.0),
            (circle([-0.5, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5), whole),
            1,
        ),
        ("a parabola and a line", parabola(1.0), level(0.25), 2),
    ];
    for (what, x, y, count) in pairs {
        for (a, b) in [(&x, &y), (&y, &x)] {
            let met = read(a, b, 1e-9);
            let crossings = met
                .points
                .iter()
                .filter(|m| matches!(m.kind, MeetingKind::Crossing));
            assert_eq!(
                (met.points.len(), crossings.count()),
                (count, count),
                "{what}: {met:?}"
            );
        }
    }
}

/// **A second crossing of a chord that starts on its circle is one**: its
/// one root left is the found end's reflection, which no extreme was read
/// for, and is read as the walk's is.
#[test]
fn a_chords_other_crossing_is_one() {
    let round = (circle([0.0; 3], UP, 1.0), (0.0, TAU));
    let chord = (line([-0.6, 0.8, 0.0], [1.0, -0.4, 0.0]), (0.0, 3.0));
    let met = read(&chord, &round, 1e-9);
    let kinds: Vec<_> = met.points.iter().map(|m| m.kind).collect();
    assert!(
        matches!(kinds[..], [MeetingKind::AtEnd, MeetingKind::Crossing]),
        "{met:?}"
    );
}

/// **An end and a run are neither a crossing nor a touch.**
#[test]
fn an_end_and_a_run_are_neither() {
    let end = (line([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), (0.0, 1.0));
    let round = (circle([0.0; 3], UP, 1.0), (-1.0, 1.0));
    let met = read(&end, &round, 1e-9);
    assert!(
        matches!(
            met.points[..],
            [Meeting {
                kind: MeetingKind::AtEnd,
                ..
            }]
        ),
        "{met:?}"
    );
    let more = (circle([0.0; 3], UP, 1.0), (0.0, 2.0));
    let met = read(&round, &more, 1e-9);
    assert!(met.shares_a_run(), "{met:?}");
    assert!(
        (met.points.iter()).all(|m| matches!(m.kind, MeetingKind::Along | MeetingKind::AtEnd)),
        "{met:?}"
    );
}

/// **No point of a touch's arc reads as a crossing** (`walk::crosses`): a
/// line beside a parabola's vertex, a circle and an ellipse, read as an
/// undecided pair at every place the two are in the band. At the arc's
/// ends the sine is already past the turn within the escalation
/// (`walk::angle_past_turning`, asserted), so a kind read off that would
/// say crossing. Red where it is, or where the reach read is the
/// escalation's.
#[test]
fn no_point_of_a_touchs_arc_reads_as_a_crossing() {
    for eps in [1e-6, 1e-9] {
        let b = band(eps);
        for k in [0.5, 1.0, 20.0] {
            let (curve, base) = (parabola(k), level(0.0));
            let (x, y) = (Span::new(&curve.0, curve.1), Span::new(&base.0, base.1));
            // The half-width of the band's own arc, `k·w² = e`.
            let w = (b.escalate() / k).sqrt();
            for i in -20..=20 {
                let at = w * f64::from(i) / 20.0;
                let pair = (0.5 * (at + 1.0), at + 1.5);
                assert!(
                    !walk::crosses(&x, &y, pair, b) && !walk::crosses(&y, &x, (pair.1, pair.0), b),
                    "ε {eps:e}, k {k}: a touch read at {at:e} is no crossing"
                );
            }
            let z = (b.zero() / k).sqrt();
            let sine = walk::angle_past_turning(&x, &y, (0.5 * (z + 1.0), z + 1.5), b);
            assert!(sine > 0.0, "ε {eps:e}, k {k}: the sine is definite there");
        }
    }
}

/// **A crossing the band cannot tell from a touch says neither**: the walk's
/// line across a parabola nearly along its tangent, read at the crossing.
/// At a height of half the escalation the two roots share a stretch, and
/// at forty times it each stands on its own and reads a crossing.
#[test]
fn a_crossing_in_a_touchs_reach_is_undecided() {
    let b = band(1e-9);
    let curve = parabola(1.0);
    let reads = |h: f64| {
        let base = level(h);
        let at = h.sqrt();
        walk::crosses(
            &Span::new(&curve.0, curve.1),
            &Span::new(&base.0, base.1),
            (0.5 * (at + 1.0), at + 1.5),
            b,
        )
    };
    assert!(!reads(0.5 * b.escalate()), "one stretch");
    assert!(reads(40.0 * b.escalate()), "two");
}

/// **A stop's pair says a crossing where its window's basin is proved, and
/// neither where it is not**: the line `y = 0` met at the origin by the
/// cubic `y = g·x + x³`, one meeting each time and no touch. At `g = 0.05`
/// the basin over the way out of the band is proved, and at `0.02` it is
/// not (ε = 1e-6). Red where a stop falls back to undecided, and where a
/// sine merely definite decides.
#[test]
fn a_stop_says_crossing_only_on_its_basin() {
    for (g, crosses) in [(0.05, true), (0.02, false)] {
        let vector = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let third = 1.0 / 3.0;
        let points = [
            (-1.0, -g - 1.0),
            (-third, 1.0 - g * third),
            (third, g * third - 1.0),
            (1.0, g + 1.0),
        ];
        let points = points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let net = geom::NurbsCurve3::new(vector, points, vec![1.0; 4]).unwrap();
        let cubic = (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0));
        for (a, b) in [(&cubic, &level(0.0)), (&level(0.0), &cubic)] {
            let met = read(a, b, 1e-6);
            let [m] = met.points[..] else {
                panic!("g {g}: one meeting, {met:?}")
            };
            let said = matches!(
                (m.kind, crosses),
                (MeetingKind::Crossing, true) | (MeetingKind::Undecided, false)
            );
            assert!(said, "g {g}: {m:?}");
        }
    }
}
