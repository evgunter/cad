//! **What each arm of the table says a meeting is** (`kind`): a crossing, a
//! touch with its arc, an end, a run's point, or undecided.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;
use std::sync::Arc;

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Real, Vec3};

use super::meet_rows::{circle, flat_ellipse, line};
use super::{Flank, Meeting, MeetingKind, Meetings, Parting, Span, meet, walk};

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

/// The one touch of `met` and how it parts.
fn touch(met: &Meetings<f64>, what: &str) -> (Meeting<f64>, Parting<f64>) {
    match met.points[..] {
        [
            m @ Meeting {
                kind: MeetingKind::Touch { parting },
                ..
            },
        ] => (m, parting),
        _ => panic!("{what}: one touch, read {met:?}"),
    }
}

/// **A touch says so, on which side the second runs, and its arc's ends
/// stand where the curves have parted**: about twice the escalation apart, one either side of the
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
                let (m, parting) = touch(&read(a, b, eps), &what);
                let at = |(s, t): (f64, f64)| {
                    let (p, d) = a.0.ders1(s);
                    let w = b.0.eval(t) - p;
                    let left = Vec3::new(0.0, 0.0, 1.0).cross(d).normalize();
                    (w.norm(), left.dot(w), p - m.point, d.normalize())
                };
                let [one, other] = parting.ends.map(at);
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
                let [first, last] = parting.ends.map(cosine);
                assert!(
                    first * last > 0.0 && first.abs() > 0.99 && last.abs() > 0.99,
                    "{what}: the tangents run on one line, {first} {last}"
                );
                assert!(
                    one.1 * other.1 > 0.0,
                    "{what}: the second runs on one side, {one:?} {other:?}"
                );
                assert!(
                    one.2.dot(one.3) < 0.0 && other.2.dot(one.3) > 0.0,
                    "{what}: one end before the touch and one after, {one:?} {other:?}"
                );
                assert_eq!(
                    parting.of_first,
                    if one.1 * parting.normal.z > 0.0 {
                        Flank::Left
                    } else {
                        Flank::Right
                    },
                    "{what}: the side the second runs on"
                );
            }
        }
    }
}

/// **A small circle's touch has the sides a large one's does**: a circle of
/// radius `r` against the unit circle, inside it and outside, and against a
/// line, `r` from `1.05e` (`e` the escalation) to `40e`, at three ε, both
/// orders, the small circle running either way. The side of a circle that
/// the other runs on is its outside, but for the larger of two nested ones.
/// Where the curves are `2e` apart a circle this small has turned away from
/// its touch, or never gets so far, so red where a side is read there.
///
/// The ends name the span's own turn: either side of the meeting's
/// parameter on each circle, and no more than a turn apart.
#[test]
fn a_small_circles_touch_keeps_its_sides() {
    // The touch is at `0` or `π` on every circle, clear of each span's ends.
    let (about_zero, about_half) = ((-3.0, 3.0), (0.2, TAU - 0.2));
    let down = [0.0, 0.0, -1.0];
    for eps in [1e-4, 1e-6, 1e-9] {
        let e = 10.0 * eps;
        for m in [1.05, 1.2, 1.3, 1.4, 1.7, 2.0, 2.1, 3.0, 4.0, 7.0, 40.0] {
            let r = m * e;
            for (axis, turns) in [(UP, 1.0), (down, -1.0)] {
                let small = |x: f64, span| (circle([x, 0.0, 0.0], axis, r), span);
                let unit = (circle([0.0; 3], UP, 1.0), about_zero);
                let wall = (line([1.0, -1.0, 0.0], [0.0, 1.0, 0.0]), (0.0, 2.0));
                // Each with whether the other runs outside it (a line, on its
                // left), and which way round it turns about `UP`.
                let poses = [
                    (
                        "outside",
                        small(1.0 + r, about_half),
                        unit.clone(),
                        (true, true),
                        1.0,
                    ),
                    (
                        "inside",
                        small(1.0 - r, about_zero),
                        unit,
                        (true, false),
                        1.0,
                    ),
                    // The line has the circle on its left where it is at
                    // `x < 1`: "outside" of a curve turning right.
                    (
                        "on a line",
                        small(1.0 - r, about_zero),
                        wall,
                        (true, false),
                        1.0,
                    ),
                ];
                for (what, x, y, (out_x, out_y), turns_y) in poses {
                    for swap in [false, true] {
                        let what = format!("ε {eps:e}, r = {m}e, {what}, {turns}, swapped {swap}");
                        let (a, b) = if swap { (&y, &x) } else { (&x, &y) };
                        let (at, parting) = touch(&read(a, b, eps), &what);
                        let side = |out: bool, turns: f64| {
                            if out == (turns * parting.normal.z > 0.0) {
                                Flank::Right
                            } else {
                                Flank::Left
                            }
                        };
                        let (of_x, of_y) = (side(out_x, turns), side(out_y, turns_y));
                        let want = if swap { (of_y, of_x) } else { (of_x, of_y) };
                        assert_eq!((parting.of_first, parting.of_second), want, "{what}");
                        let (super::Hit::On { t: s, .. }, super::Hit::On { t, .. }) =
                            (at.on_a, at.on_b)
                        else {
                            panic!("{what}: inside both, {at:?}")
                        };
                        let [(a0, b0), (a1, b1)] = parting.ends;
                        let (b0, b1) = if parting.alike() { (b0, b1) } else { (b1, b0) };
                        assert!(
                            a0 < s && s < a1 && b0 < t && t < b1,
                            "{what}: {parting:?}, {at:?}"
                        );
                        assert!(a1 - a0 <= TAU + 1e-12 && b1 - b0 <= TAU + 1e-12, "{what}");
                    }
                }
            }
        }
    }
}

/// **A touch's ends are on the meeting's own turn**, wherever on a whole
/// circle the touch is, and either way round the other curve runs. Red where
/// they are on the turn the pose solved for them on.
#[test]
fn a_touchs_ends_are_on_the_meetings_turn() {
    let unit = (circle([0.0; 3], UP, 1.0), (0.0, TAU));
    for i in 0..12 {
        let at = 0.01 + f64::from(i) * 0.52;
        let (sin, cos) = at.sin_cos();
        for way in [1.0, -1.0] {
            let dir = [-sin * way, cos * way, 0.0];
            let tangent = (line([cos - dir[0], sin - dir[1], 0.0], dir), (0.0, 2.0));
            let other = (
                circle([1.5 * cos, 1.5 * sin, 0.0], [0.0, 0.0, way], 0.5),
                (0.0, TAU),
            );
            for y in [&tangent, &other] {
                for (a, b) in [(&unit, y), (y, &unit)] {
                    let (m, parting) = touch(&read(a, b, 1e-9), "a touch");
                    let [(a0, b0), (a1, b1)] = parting.ends;
                    let (s, t) = match (m.on_a, m.on_b) {
                        (super::Hit::On { t: s, .. }, super::Hit::On { t, .. }) => (s, t),
                        _ => continue,
                    };
                    let near = |x: f64, lo: f64, hi: f64| {
                        lo.min(hi) < x && x < lo.max(hi) && (hi - lo).abs() < 0.01
                    };
                    assert!(near(s, a0, a1) && near(t, b0, b1), "{at}, {way}: {m:?}");
                }
            }
        }
    }
}

/// **Two crossings one meeting stands for are no crossing**: a line across
/// the tip of a thin ellipse, whose two crossings are within ε of each
/// other. A reader that counts crossings would count one. At a tip wide
/// enough each is a crossing of its own. Either order.
#[test]
fn two_crossings_in_one_ring_are_undecided() {
    let eps = 1e-9;
    let across = |b: f64, inside: f64| {
        let ellipse = (flat_ellipse([0.0, 0.0], [1.0, 0.0], 1.0, b), (-1.0, 1.0));
        let chord = (line([1.0 - inside, -1.0, 0.0], [0.0, 1.0, 0.0]), (0.0, 2.0));
        [read(&ellipse, &chord, eps), read(&chord, &ellipse, eps)]
    };
    for (b, inside) in [(3e-6, 11.0 * eps), (2e-6, 30.0 * eps)] {
        for met in across(b, inside) {
            assert!(
                matches!(
                    met.points[..],
                    [Meeting {
                        kind: MeetingKind::Undecided,
                        ..
                    }]
                ),
                "b {b:e}: {met:?}"
            );
        }
    }
    for met in across(1e-2, 1e-6) {
        assert!(
            matches!(
                met.points[..],
                [
                    Meeting {
                        kind: MeetingKind::Crossing,
                        ..
                    },
                    Meeting {
                        kind: MeetingKind::Crossing,
                        ..
                    }
                ]
            ),
            "a wide tip: {met:?}"
        );
    }
}

/// **A line by a slanted ellipse has an arc of its own**: a line that
/// touches a small thin ellipse at eight places round it, from the long
/// side to beside the tip, at three ε, either order. On each curve the ends
/// lie either side of the touch, and each is clear of the other curve; every
/// place of the line within the band's zero of the ellipse is between the
/// line's. The sides are the ellipse's outside, and the line's own. Red
/// where the line's ends are the feet of the ellipse's.
#[test]
fn a_line_by_a_slanted_ellipse_has_its_own_arc() {
    for eps in [1e-4, 1e-6, 1e-9] {
        for (a, b) in [
            (1342.0 * eps, 34.0 * eps),
            (60.0 * eps, 12.0 * eps),
            (2.0, 0.5),
        ] {
            for at in [0.02_f64, 0.1, 0.4, 1.0, 1.5, -0.1, -0.4, 2.9] {
                let ellipse = flat_ellipse([0.0, 0.0], [1.0, 0.0], a, b);
                let (p, d) = ellipse.ders1(at);
                let (d, half) = (d.normalize(), 5.0 * a);
                let from = p - d * half;
                let y = (
                    line([from.x, from.y, 0.0], [d.x, d.y, 0.0]),
                    (0.0, 2.0 * half),
                );
                let x = (ellipse, (at - 2.0, at + 2.0));
                for swap in [false, true] {
                    let what = format!("ε {eps:e}, {a:e} by {b:e}, at {at}, swapped {swap}");
                    let (first, second) = if swap { (&y, &x) } else { (&x, &y) };
                    let (m, parting) = touch(&read(first, second, eps), &what);
                    let sides = (parting.of_first, parting.of_second);
                    let parting = if swap { parting.swapped() } else { parting };
                    let (super::Hit::On { t: s, .. }, super::Hit::On { t, .. }) = (if swap {
                        (m.on_b, m.on_a)
                    } else {
                        (m.on_a, m.on_b)
                    }) else {
                        panic!("{what}: inside both")
                    };
                    let [(s0, t0), (s1, t1)] = parting.ends;
                    assert!(
                        s0 < s && s < s1 && t0 < t && t < t1,
                        "{what}: {parting:?}, {s} {t}"
                    );
                    let off_line = |s: f64| (x.0.eval(s) - from).cross(d).norm();
                    // The least of a scan, scanned again about it.
                    let off_ellipse = |t: f64| {
                        let q = y.0.eval(t);
                        let gap = |s: &f64| (x.0.eval(*s) - q).norm();
                        let (mut about, mut width) = (0.0, TAU);
                        for _ in 0..4 {
                            about = (-50..=50)
                                .map(|i| about + width * f64::from(i) / 100.0)
                                .min_by(|s, t| gap(s).total_cmp(&gap(t)))
                                .unwrap();
                            width /= 20.0;
                        }
                        gap(&about)
                    };
                    for (s, t) in parting.ends {
                        let clear = 19.99 * eps;
                        assert!(off_line(s) > clear || b < 11.0 * eps, "{what}: the ellipse");
                        assert!(off_ellipse(t) > clear, "{what}: the line");
                    }
                    // The conic's outside is its right where it turns left.
                    let up = parting.normal.z > 0.0;
                    let right = if up { Flank::Right } else { Flank::Left };
                    let want = if swap {
                        (right.other(), right)
                    } else {
                        (right, right.other())
                    };
                    assert_eq!(sides, want, "{what}");
                }
            }
        }
    }
}

/// **The crossings of two curves are listed before their touches**: a circle
/// inside an ellipse at its top, and across it on either side below. topo's
/// census reads the first meeting of two edges for a crossing
/// (`census::shared_interior_witness`), so red where a touch comes first.
#[test]
fn crossings_are_listed_before_touches() {
    for (b, r) in [(0.5, 1.2), (0.5, 0.7), (0.8, 1.1)] {
        let ellipse = (flat_ellipse([0.0, 0.0], [1.0, 0.0], 1.0, b), (0.0, TAU));
        let round = (circle([0.0, b - r, 0.0], UP, r), (0.0, TAU));
        for (x, y) in [(&ellipse, &round), (&round, &ellipse)] {
            let met = read(x, y, 1e-9);
            let kinds: Vec<_> = met.points.iter().map(|m| m.kind).collect();
            assert!(
                matches!(
                    kinds[..],
                    [
                        MeetingKind::Crossing,
                        MeetingKind::Crossing,
                        MeetingKind::Touch { .. }
                    ]
                ),
                "{b}, {r}: {met:?}"
            );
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

/// **A pair whose gap runs along the tangents proves its crossing over that
/// gap too** (`σ` of `walk::crosses`): the unit circle and a line through it
/// at a sine of `0.05`, whose parameters name the crossing, or name a point
/// of the line `10⁻³` along it. The basin over the way out of the band is
/// proved from the first, and over the way from the second it is not (the
/// circle turns past half the sine). Red where the gap is left out.
#[test]
fn a_gap_along_the_tangents_is_part_of_the_way_out() {
    let b = band(1e-6);
    let g = 0.05_f64;
    let (arc, chord) = (
        (circle([0.0; 3], UP, 1.0), (-1.0, 1.0)),
        (
            line([1.0, 0.0, 0.0], [g, (1.0 - g * g).sqrt(), 0.0]),
            (-1.0, 1.0),
        ),
    );
    let (x, y) = (Span::new(&arc.0, arc.1), Span::new(&chord.0, chord.1));
    for (off, crosses) in [(0.0, true), (1e-3, false), (-1e-3, false)] {
        assert_eq!(
            walk::crosses(&x, &y, (0.0, off), b),
            crosses,
            "{off:e} along"
        );
        assert_eq!(
            walk::crosses(&y, &x, (off, 0.0), b),
            crosses,
            "{off:e} along, swapped"
        );
    }
}

/// **A stop's pair says a crossing where its window's basin is proved, and
/// neither where it is not**: the line `y = 0` met at the origin by the
/// cubic `y = g·x + x³`, one meeting each time and no touch. At `g = 0.02`
/// the basin over the way out of the band is proved, and at `0.01` it is
/// not (ε = 1e-6). Red where a stop falls back to undecided, and where a
/// sine merely definite decides. Red at `0.02` where the bend about the
/// crossing, which falls to nothing there, is read over the whole cubic's
/// least speed.
#[test]
fn a_stop_says_crossing_only_on_its_basin() {
    for (g, crosses) in [(0.05, true), (0.02, true), (0.01, false)] {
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
