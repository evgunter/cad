//! **A found meeting answers for its own stretch and for nothing else**
//! (`walk`'s module docs, "A found meeting answers for its stretch"): a
//! counterexample search at `f64` against distances measured apart from the
//! walk, and the corner whose edge is as long as a box is wide.
//!
//! The draws are what the rule could get wrong: two curves from one point at
//! angles from a right angle down to `1e-6`, straight and bent; one that
//! comes back to the corner it left, or to a point beside it; and a second
//! crossing at every distance past the first.

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/walk.rs",
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Real, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::found_meeting_rows::over_a_box;
use super::meet_rows::{ZERO, band};
use super::{Hit, Meeting, MeetingKind, Span, SpanEnd, meet};

/// A clamped spline of degree `d` over uniform knots, weights one.
fn spline(d: usize, control: Vec<Point3<f64>>) -> Curve3<f64> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    let weights = vec![1.0; control.len()];
    let net = NurbsCurve3::new(KnotVector::clamped(knots, d).unwrap(), control, weights);
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

fn direction(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.2 {
            return v.normalize();
        }
    }
}

/// How a pair is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Family {
    /// The two start at one point.
    Corner,
    /// They cross inside both.
    Crossing,
    /// They start at one point, and the second comes back beside it.
    Back,
    /// The second crosses the first's line, and again a little further on.
    Twice,
    /// They start less than the band's zero from each other.
    Apart,
}

const FAMILIES: [Family; 5] = [
    Family::Corner,
    Family::Crossing,
    Family::Back,
    Family::Twice,
    Family::Apart,
];

/// A curve and its interval.
type Drawn = (Curve3<f64>, (f64, f64));

/// A curve that leaves `x` along `u`, about a metre long: a line, or a
/// spline of degree 1 to 3 whose bend is drawn.
fn leaving(rng: &mut Rng, x: Point3<f64>, u: Vec3<f64>, straight: bool) -> Drawn {
    if straight {
        let long = rng.log_uniform(0.05, 3.0);
        return (Curve3::line(x, UnitVec3::squared(u)), (0.0, long));
    }
    let d = 1 + rng.below(3);
    let step = rng.log_uniform(0.05, 1.0);
    let bend = if d == 1 && rng.below(2) == 0 {
        0.0
    } else {
        step * rng.log_uniform(1e-6, 1.0)
    };
    let mut control = vec![x, x + u * step];
    for k in 2..d + 1 + rng.below(3) {
        control.push(x + u * (step * k as f64) + direction(rng) * bend);
    }
    (spline(d, control), (0.0, 1.0))
}

/// A direction at the angle `angle` from `u`.
fn turned(rng: &mut Rng, u: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let side = u.cross(direction(rng)).normalize();
    (u * angle.cos() + side * angle.sin()).normalize()
}

/// One pair of `family`.
pub(super) fn draw(rng: &mut Rng, family: Family) -> [Drawn; 2] {
    let far = if rng.below(4) == 0 { 100.0 } else { 1.0 };
    let x = Point3::origin() + direction(rng) * rng.range(0.0, far);
    let u = direction(rng);
    let right = core::f64::consts::FRAC_PI_2;
    let mut angle = rng.log_uniform(1e-6, right);
    if rng.below(4) == 0 {
        angle = core::f64::consts::PI - angle;
    }
    let v = turned(rng, u, angle);
    let straight = rng.below(2) == 0;
    match family {
        Family::Corner => [leaving(rng, x, u, straight), leaving(rng, x, v, false)],
        Family::Apart => {
            let off = x + direction(rng) * (ZERO * rng.range(0.0, 1.0));
            [leaving(rng, x, u, straight), leaving(rng, off, v, false)]
        }
        Family::Crossing => {
            let through = |rng: &mut Rng, w: Vec3<f64>| {
                let (back, on) = (rng.log_uniform(0.05, 1.0), rng.log_uniform(0.05, 1.0));
                let bend = direction(rng) * (back.min(on) * rng.log_uniform(1e-6, 0.5));
                // `x` at the middle of a quadratic: `(p + 2q + r)/4`.
                let (p, r) = (x - w * back + bend, x + w * on);
                let q = x + ((x - p) + (x - r)) * 0.5;
                (spline(2, vec![p, q, r]), (0.0, 1.0))
            };
            let a = if straight {
                let back = rng.log_uniform(0.05, 1.0);
                let line = Curve3::line(x - u * back, UnitVec3::squared(u));
                (line, (0.0, back + rng.log_uniform(0.05, 1.0)))
            } else {
                through(rng, u)
            };
            [a, through(rng, v)]
        }
        Family::Back => {
            const OFF: [f64; 7] = [0.0, 3e-10, 3e-9, 2e-8, 1e-7, 1e-5, 1e-2];
            let to = x + direction(rng) * OFF[rng.below(OFF.len())];
            let (p, q) = (x + v * rng.range(0.2, 1.0), x + direction(rng));
            let loops = (spline(3, vec![x, p, q, to]), (0.0, 1.0));
            [leaving(rng, x, u, straight), loops]
        }
        Family::Twice => {
            // `y = h·4t(1 − t)` over a chord `gap` long, from `x`, and on
            // past its second foot by a third of it.
            let gap = rng.log_uniform(1e-9, 0.3);
            let side = u.cross(direction(rng)).normalize();
            let rise = gap * rng.log_uniform(1e-6, 1.0);
            let at = |along: f64, up: f64| x + u * (gap * along) + side * (rise * up);
            let on = 1.0 / 3.0;
            let hop = spline(
                2,
                vec![
                    at(0.0, 0.0),
                    at(0.5 + 0.5 * on, 2.0 + 2.0 * on),
                    at(1.0 + on, -4.0 * on * (1.0 + on)),
                ],
            );
            let line = Curve3::line(x, UnitVec3::squared(u));
            [(line, (0.0, gap * 2.0 + 0.1)), (hop, (0.0, 1.0))]
        }
    }
}

/// `f`'s least over `[lo, hi]`, its ends among them: where, and what.
fn golden((lo, hi): (f64, f64), f: impl Fn(f64) -> f64) -> (f64, f64) {
    [
        (lo, f(lo)),
        super::meet_oracle::golden(lo, hi, &f),
        (hi, f(hi)),
    ]
    .into_iter()
    .min_by(|m, n| m.1.total_cmp(&n.1))
    .unwrap()
}

/// Parameters over `(t0, t1)`: an even grid, and grids that close in on
/// each of `about` by a constant ratio down to `1e-10` of the interval.
fn grid((t0, t1): (f64, f64), about: &[f64], even: usize) -> Vec<f64> {
    let long = t1 - t0;
    let mut ts: Vec<f64> = (0..=even)
        .map(|k| t0 + long * k as f64 / even as f64)
        .collect();
    for &c in about {
        ts.push(c);
        for k in 0..120 {
            let off = long * 10f64.powf(-f64::from(k) / 12.0);
            ts.extend([c - off, c + off]);
        }
    }
    ts.retain(|t| (t0..=t1).contains(t));
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    ts
}

/// How far `q` stands from the span `b`, and where on it: sampled, and the
/// least of every sampled valley polished.
fn off(q: Point3<f64>, b: &Drawn, ts: &[f64], points: &[Point3<f64>]) -> (f64, f64) {
    if let Curve3::Line(l) = &b.0 {
        let t = (q - l.origin).dot(l.dir.get()).clamp(b.1.0, b.1.1);
        return ((b.0.eval(t) - q).norm(), t);
    }
    let d: Vec<f64> = points.iter().map(|p| (*p - q).norm()).collect();
    let mut best = (f64::INFINITY, 0.0);
    for k in 0..d.len() {
        let (i, j) = (k.saturating_sub(1), (k + 1).min(d.len() - 1));
        if d[k] <= d[i] && d[k] <= d[j] && d[k] < best.0 + (points[i] - points[j]).norm() {
            let (t, v) = golden((ts[i], ts[j]), |t| (b.0.eval(t) - q).norm());
            if v < best.0 {
                best = (v, t);
            }
        }
    }
    best
}

/// A meeting's parameters on the two spans.
fn at((a, b): (&Span<'_, f64>, &Span<'_, f64>), m: &Meeting<f64>) -> (f64, f64) {
    (a.at(m.on_a), b.at(m.on_b))
}

/// **What the search finds wrong with a pair's answer**, `None` for nothing:
/// every place where the spans certainly meet, found by distance alone, is
/// on the stretch of a meeting the answer lists, and every meeting listed is
/// a place where they are within the zero. A crossing inside both spans is
/// named where it is, within the zero of the root it goes to
/// ([`root_beside`]).
///
/// A place is a valley of the first span's distance from the second, at
/// most half the zero deep. It is on a meeting's stretch where the first
/// span stays within the escalation of the second all the way there.
pub(super) fn wrong(pair: &[Drawn; 2], met: &[(f64, f64, bool)]) -> Option<String> {
    let [a, b] = pair;
    let e = 10.0 * ZERO;
    for &(s, t, _) in met.iter().filter(|m| m.2) {
        let (root, _) = root_beside(pair, (s, t));
        let off = (a.0.eval(root) - a.0.eval(s)).norm();
        if off > ZERO {
            return Some(format!(
                "a crossing at {s:?}, {t:?} is {off:e} from its root"
            ));
        }
    }
    let listed: Vec<_> = met.iter().map(|&(s, t, _)| (s, t)).collect();
    for &(s, t) in &listed {
        let gap = (a.0.eval(s) - b.0.eval(t)).norm();
        if gap > 2.01 * ZERO {
            return Some(format!("a meeting at {s:?}, {t:?} is {gap:e} apart"));
        }
    }
    let starts = |d: &Drawn, near: Vec<f64>| {
        let mut about = vec![d.1.0, d.1.1];
        about.extend(near);
        about
    };
    let ts = grid(a.1, &starts(a, listed.iter().map(|m| m.0).collect()), 60);
    let us = grid(b.1, &starts(b, listed.iter().map(|m| m.1).collect()), 60);
    let on_b: Vec<_> = us.iter().map(|&u| b.0.eval(u)).collect();
    let gap = |t: f64| off(a.0.eval(t), b, &us, &on_b).0;
    let d: Vec<f64> = ts.iter().map(|&t| gap(t)).collect();
    for k in 0..d.len() {
        let (i, j) = (k.saturating_sub(1), (k + 1).min(d.len() - 1));
        if d[k] > d[i] || d[k] > d[j] || d[k] > 2.0 * (ts[j] - ts[i]) * speed(a) + ZERO {
            continue;
        }
        let (t, least) = golden((ts[i], ts[j]), gap);
        if least > 0.5 * ZERO {
            continue;
        }
        let joined = |s: f64| {
            let (lo, hi) = (s.min(t), s.max(t));
            (0..=40).all(|k| gap(lo + (hi - lo) * f64::from(k) / 40.0) <= 1.01 * e)
        };
        if !listed.iter().any(|&(s, _)| joined(s)) {
            return Some(format!(
                "they meet at {t:?}, {least:e} apart, and no meeting is there"
            ));
        }
    }
    None
}

/// The closest pair of the two carriers that Gauss–Newton goes to from
/// `(s, t)`.
fn root_beside([a, b]: &[Drawn; 2], (mut s, mut t): (f64, f64)) -> (f64, f64) {
    for _ in 0..50 {
        let ((p, u), (q, v)) = (a.0.ders1(s), b.0.ders1(t));
        let (w, uv) = (q - p, u.dot(v));
        let det = u.dot(u) * v.dot(v) - uv * uv;
        s += (w.dot(u) * v.dot(v) - w.dot(v) * uv) / det;
        t += (w.dot(u) * uv - w.dot(v) * u.dot(u)) / det;
    }
    (s, t)
}

/// The greatest speed sampled on a curve.
fn speed(d: &Drawn) -> f64 {
    let at = |k: u32| d.1.0 + (d.1.1 - d.1.0) * f64::from(k) / 32.0;
    (0..=32)
        .map(|k| d.0.ders1(at(k)).1.norm())
        .fold(0.0, f64::max)
}

/// What the walk answers of the pair in both orders, each meeting its
/// parameters on the first and the second and whether it is a crossing inside
/// both; what the search finds wrong with an answer fails.
fn answers(pair: &[Drawn; 2], label: &str) -> [Option<Vec<(f64, f64, bool)>>; 2] {
    let [a, b] = [&pair[0], &pair[1]].map(|d| Span::new(&d.0, d.1));
    [(&a, &b, false), (&b, &a, true)].map(|(p, q, turned)| {
        let met = meet(p, q, band()).ok()?;
        let listed: Vec<_> = (met.points.iter())
            .map(|m| (at((p, q), m), matches!(m.kind, MeetingKind::Crossing)))
            .map(|((s, t), x)| if turned { (t, s, x) } else { (s, t, x) })
            .collect();
        let found = wrong(pair, &listed);
        assert!(
            found.is_none(),
            "{label}, turned {turned}: {found:?}\n{listed:?}\n{pair:?}"
        );
        Some(listed)
    })
}

/// **Every place two spans certainly meet is on the stretch of a meeting the
/// walk lists, and every crossing is named at its root**, where it answers
/// (module docs), read in both orders. A refusal says nothing here: what has to
/// be answered is the rows' below.
#[test]
fn a_found_meeting_answers_for_its_own_stretch_alone() {
    let mut rng = fuzz::start("curve_pair::answered_rows");
    for n in 0..fuzz::scaled(20) {
        for family in FAMILIES {
            answers(&draw(&mut rng, family), &format!("{family:?} {n}"));
        }
    }
}

/// A line along `x` from `from`, `long` metres.
fn along_x(from: f64, long: f64) -> Drawn {
    let line = Curve3::line(Point3::new(from, 0.0, 0.0), UnitVec3::exact_x());
    (line, (0.0, long))
}

/// The straight quadratic `y = slope·(x − root)`, over these `x`.
fn straight(slope: f64, root: f64, xs: [f64; 3]) -> Drawn {
    let net = xs.map(|x| Point3::new(x, slope * (x - root), 0.0));
    (spline(2, net.to_vec()), (0.0, 1.0))
}

/// **A crossing is named at its root, and not at the witness that found it,
/// wherever a span stops.** A line's middle is up to nine tenths of the zero
/// off the spline it crosses at a slight angle, which puts the crossing up to
/// nine thousand zeros away. Stopped elsewhere its middle finds nothing, and
/// the walk polishes to the crossing. At the slightest angle here a refusal is
/// an answer too. Red where the middle is handed out, or
/// settles the pieces that hold the crossing.
#[test]
fn a_crossing_is_named_at_its_root_wherever_a_span_stops() {
    for (slope, answered) in [(1e-1, true), (1e-2, true), (1e-3, true), (1e-4, false)] {
        for off in [0.05, 0.9] {
            let root = off * ZERO / slope;
            for stop in [0.5, 0.6, 0.7] {
                let pair = [
                    along_x(-0.3, stop),
                    straight(slope, root, [-0.2, 0.02, 0.31]),
                ];
                let label = format!("slope {slope:e}, {off} zeros off, stop {stop}");
                for met in answers(&pair, &label) {
                    let Some(met) = met else {
                        assert!(!answered, "{label}: answered");
                        continue;
                    };
                    let [(s, _, crossing)] = met[..] else {
                        panic!("{label}: one meeting: {met:?}")
                    };
                    assert!(crossing || !answered, "{label}: a crossing");
                    assert!((s - 0.3 - root).abs() < 1e-3 * ZERO, "{label}: at {s:?}");
                }
            }
        }
    }
}

/// **An end answers for the crossing that it is joined to within the zero**, as
/// it does for a line and a circle, whose pose is a closed form: a line that
/// starts beside the crossing meets the other there, and nowhere else. Red
/// where the crossing is listed beside the end, which refuses.
#[test]
fn an_end_answers_for_the_crossing_joined_to_it_as_the_closed_form_does() {
    for slope in [1e-1f64, 1e-2, 1e-3] {
        let root = 0.9 * ZERO / slope;
        let tilt = slope.atan();
        let centre = [root - tilt.sin(), tilt.cos(), 0.0];
        let circle = super::meet_rows::circle(centre, [0.0, 0.0, 1.0], 1.0);
        let there = (-tilt.cos()).atan2(tilt.sin());
        for from in [0.0, 0.5 * root, 0.9 * root, 1.05 * root, 1.5 * root] {
            let line = along_x(from, 0.25);
            for other in [
                straight(slope, root, [-0.2, 0.02, 0.31]),
                (circle.clone(), (there - 0.01, there + 0.3)),
            ] {
                let label = format!("slope {slope:e}, from {from:e}");
                for met in answers(&[line.clone(), other], &label) {
                    assert!(
                        matches!(met.as_deref(), Some([(0.0, _, false)])),
                        "{label}: the line's start alone: {met:?}"
                    );
                }
            }
        }
    }
}

/// **A witness beside an end finds that end's meeting, and no second one**: a
/// line starts beside the middle of the spline that it crosses further on, so
/// the middle is within the zero of the line too. Red where the witness is
/// polished to the crossing without asking the end, which lists both and
/// refuses.
#[test]
fn a_witness_beside_an_end_is_that_ends_meeting() {
    for slope in [1e-2, 1e-3] {
        let root = 0.9 * ZERO / slope;
        for middle in [0.0, 0.3 * root, 0.5 * root] {
            let xs = [-0.2, 2.0 * middle - 0.055, 0.31];
            let label = format!("slope {slope:e}, middle at {middle:e}");
            for met in answers(&[along_x(0.0, 0.25), straight(slope, root, xs)], &label) {
                assert!(
                    matches!(met.as_deref(), Some([(0.0, _, false)])),
                    "{label}: the line's start alone: {met:?}"
                );
            }
        }
    }
}

/// **Two ends named to meet where their curves are apart answer for nothing
/// past them.** Each carrier's own end stands off the corner it is named at, on
/// either side of it, and the two cross further on: apart by more than the
/// escalation at the corner, that crossing is another stretch's, and the pair
/// refuses. Red where the corner answers for it.
#[test]
fn ends_named_apart_answer_for_no_crossing_past_them() {
    let corner = Point3::origin();
    for slope in [0.3, 0.1, 0.03] {
        for (zeros, one) in [(0.9, true), (2.0, true), (5.5, false), (9.0, false)] {
            let off = zeros * ZERO;
            let line = Curve3::line(Point3::new(0.0, off, 0.0), UnitVec3::exact_x());
            let (other, over) = straight(slope, off / slope, [0.0, 0.11, 0.3]);
            let a = Span::new(&line, (0.0, 0.3)).joined(SpanEnd::Start, corner, band());
            let b = Span::new(&other, over).joined(SpanEnd::Start, corner, band());
            for (p, q) in [(&a, &b), (&b, &a)] {
                let met = meet(p, q, band());
                let label = format!("slope {slope}, {zeros} zeros off: {met:?}");
                assert_eq!(met.is_ok(), one, "{label}");
                assert!(met.map_or(true, |m| m.points.len() == 1), "{label}");
            }
        }
    }
}

/// **A corner answers for no meeting past a bend it does not see**: the other
/// curve leaves it straight along the line's side, and comes back across the
/// line further on, by a crease or by a bend in the outer half of the piece.
/// Both meetings are answered, or neither. Red where the pieces' run is taken
/// short, so that the bend is not in what the window reads.
#[test]
fn a_corner_answers_for_nothing_past_a_crease_or_a_bend_beside_it() {
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let knotted = |knots: Vec<f64>, d: usize, net: Vec<Point3<f64>>| {
        let weights = vec![1.0; net.len()];
        let net = NurbsCurve3::new(KnotVector::clamped(knots, d).unwrap(), net, weights);
        (Curve3::Nurbs(Arc::new(net.unwrap())), (0.0, 1.0))
    };
    for size in [1.0, 1e-3, 1e-5] {
        let crease = knotted(
            vec![0.0, 0.0, 0.5, 1.0, 1.0],
            1,
            vec![
                at(0.0, 0.0),
                at(size, 0.2 * size),
                at(2.0 * size, -0.2 * size),
            ],
        );
        let bend = knotted(
            vec![0.0, 0.0, 0.0, 0.5, 0.75, 1.0, 1.0, 1.0],
            2,
            vec![
                at(0.0, 0.0),
                at(0.25 * size, 0.05 * size),
                at(0.625 * size, 0.125 * size),
                at(0.9 * size, 0.18 * size),
                at(1.0 * size, -0.1 * size),
            ],
        );
        for (what, other) in [("a crease", crease), ("a bend", bend)] {
            let label = format!("{what}, {size:e}");
            for met in answers(&[along_x(0.0, 3.0 * size), other], &label) {
                assert_eq!(met.map(|m| m.len()), Some(2), "{label}: both");
            }
        }
    }
}

/// The rail and the side of a corner at `(0, 1, 0)`: the rail leaves it
/// along `rail`, bent by `bend` across the side, and the side comes to it
/// from `(p, 1 + slant·p, 0)`, so its length is `p`'s. Whether each meeting
/// read is that corner.
fn corner<T: geom::StoresFoot>(
    p: T,
    (slant, rail, bend): (f64, [f64; 3], f64),
) -> Result<Vec<bool>, String> {
    let f = T::from_f64;
    let at = |k: f64, off: f64| {
        let [x, y, z] = rail;
        Point3::new(f(k * x), f(1.0 + k * y + off), f(k * z))
    };
    let shared = at(0.0, 0.0);
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let knots = geom_core::spline::Knots::from(knots).fixture_at(f);
    let net = vec![shared, at(0.5, bend), at(1.0, 0.0)];
    let net = NurbsCurve3::new(knots, net, vec![T::one(); 3]).unwrap();
    let rail = Curve3::Nurbs(Arc::new(net));
    let from = Point3::new(p, T::one() + f(slant) * p, T::zero());
    let side = crate::certify::line_through(None, (from, shared));
    let (line, over) = (Curve3::Line(side.line), (T::zero(), side.length));
    // Both edges end at one stored vertex, and say so.
    let a = Span::new(&rail, (T::zero(), T::one()));
    let b = Span::new(&line, over).joined(SpanEnd::Stop, shared, band());
    let met = meet(&a, &b, band()).map_err(|r| format!("{:?}", r.fault))?;
    let corner = |m: &Meeting<T>| {
        matches!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Stop))
        )
    };
    Ok(met.points.iter().map(corner).collect())
}

/// The corner of each shape is one meeting at every member of `0.5 ± half`
/// and over it.
fn corners(slants: &[f64], rails: &[[f64; 3]], bends: &[f64], halves: &[f64]) {
    for &slant in slants {
        for &rail in rails {
            for &bend in bends {
                for &half in halves {
                    let shape = (slant, rail, bend);
                    let label = format!("{shape:?} over ±{half:e}");
                    for p in [0.5 - half, 0.5, 0.5 + half] {
                        assert_eq!(corner(p, shape), Ok(vec![true]), "{label}, at {p:?}");
                    }
                    let met = over_a_box(0.5, half, |p| corner(p, shape));
                    assert_eq!(met, Ok(vec![true]), "{label}");
                }
            }
        }
    }
}

/// **A corner is one meeting over a box as wide as the edge that ends at it
/// may be long**, as it is at each member: whichever way the edge runs, and
/// whichever way the other leaves, bent or straight. Over the box the edge's
/// far end reads as wide as the box, though every member's is the corner. Red
/// where the walk polishes a pair beside the corner in place of asking the
/// corner's meeting.
#[test]
fn a_corner_is_one_meeting_over_the_box_its_edges_length_moves_in() {
    corners(&[0.0, 0.5], &[[0.0, 0.0, 1.0]], &[0.05], &[1e-2]);
}

/// The same over more shapes and widths.
#[test]
fn a_corner_is_one_meeting_whichever_way_its_edges_run() {
    let rails = [
        [0.0, 0.0, 1.0],
        [0.5, 0.0, 1.0],
        [-0.3, 0.2, 0.7],
        [0.4, 0.9, 0.05],
    ];
    corners(
        &[0.0, 0.5, -2.0],
        &rails,
        &[0.0, 0.05],
        &[1e-10, 1e-6, 1e-2],
    );
}

/// How many meetings a straight cubic 0.3 m long has with a line at `Interval`,
/// on point data: from `x` along `u`, the line's `x` at `on` metres along it.
fn straight_cubic_on_a_line(on: f64, sine: f64, lift: f64) -> Result<usize, String> {
    let f = Interval::from_f64;
    let u = [(1.0 - sine * sine).sqrt(), sine, 0.0];
    let control = |k: i32| {
        let s = 0.1 * f64::from(k) - on;
        Point3::new(f(s * u[0]), f(s * u[1]), f(lift))
    };
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let knots = geom_core::spline::Knots::from(knots).fixture_at(f);
    let net = NurbsCurve3::new(knots, (0..4).map(control).collect(), vec![f(1.0); 4]).unwrap();
    let cubic = Curve3::Nurbs(Arc::new(net));
    let origin = Point3::new(f(-1.0), f(0.0), f(0.0));
    let line = Curve3::line(origin, UnitVec3::squared(Vec3::new(f(1.0), f(0.0), f(0.0))));
    let (a, b) = (
        Span::new(&cubic, (f(0.0), f(1.0))),
        Span::new(&line, (f(0.0), f(2.0))),
    );
    let met = meet(&a, &b, band()).map_err(|r| format!("{:?}", r.fault))?;
    Ok(met.points.len())
}

/// **A straight spline meets a line once at `Interval`**, as it does at
/// `f64`: crossing it, and leaning off it from an end, down to a sine of
/// `1e-3`. Red where the walk halves the pieces about the meeting until its
/// budget is spent.
#[test]
fn a_straight_spline_meets_a_line_once_at_interval() {
    for on in [0.13, 0.0] {
        for sine in [0.7, 0.1, 1e-2, 1e-3] {
            for lift in [0.0, 0.5 * ZERO] {
                let met = straight_cubic_on_a_line(on, sine, lift);
                assert_eq!(met, Ok(1), "{on} along, sine {sine}, {lift:e} off");
            }
        }
    }
}

/// **A meeting at a span's end is read at a coarse band**: a ruling that
/// ends on a circle 5 mm in radius, square to its plane and in it, at a band
/// of 1e-5 to 1e-4 m, a STEP file's. Red where the walk halves the pieces
/// about the meeting until its budget is spent.
#[test]
fn a_ruling_ending_on_a_small_circle_meets_it_at_a_coarse_band() {
    let c = Point3::new(
        0.010055109324576903,
        0.010000000000000005,
        0.06500000000000034,
    );
    let circle = Curve3::circle(
        c,
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(0.005000000000000101),
        Vec3::new(-1.0, 0.0, -6.106226635438239e-14),
    );
    let on = Point3::new(
        0.012555109324577004,
        0.010000000000000005,
        0.06066987298107802,
    );
    let below = Point3::new(on.x, 0.0, on.z);
    let around = core::f64::consts::TAU;
    for (label, from) in [("square", below), ("radial", on + (on - c))] {
        let ruling = spline(1, vec![from, on]);
        for over in [(0.0, around), (around / 3.0, 5.0), (0.5, around / 3.0)] {
            let (a, b) = (Span::new(&ruling, (0.0, 1.0)), Span::new(&circle, over));
            for (p, q) in [(&a, &b), (&b, &a)] {
                let met = meet(p, q, Band::new(1e-5, 1e-4).unwrap());
                let met = met.map(|m| m.points.len()).map_err(|r| r.fault);
                assert_eq!(
                    met.as_ref().ok().copied(),
                    Some(1),
                    "{label} over {over:?}: {met:?}"
                );
            }
        }
    }
}

/// **Two spans of one bent rail that end where the other starts meet there
/// alone, over a box**: a quadratic from `(p, 0, 0)` cut at `0.4`.
#[test]
fn abutting_spans_of_a_bent_rail_meet_once_over_a_box() {
    fn met<T: geom::StoresFoot>(p: T) -> Result<usize, String> {
        let f = T::from_f64;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let knots = geom_core::spline::Knots::from(knots).fixture_at(f);
        let at = |x, y, z| Point3::new(x, f(y), f(z));
        let net = vec![at(p, 0.0, 0.0), at(f(0.5), 0.4, 0.5), at(f(1.0), 0.0, 1.0)];
        let net = NurbsCurve3::new(knots, net, vec![f(1.0); 3]).unwrap();
        let rail = Curve3::Nurbs(Arc::new(net));
        let (a, b) = (
            Span::new(&rail, (f(0.0), f(0.4))),
            Span::new(&rail, (f(0.4), f(1.0))),
        );
        let met = meet(&a, &b, band()).map_err(|r| format!("{:?}", r.fault))?;
        Ok(met.points.len())
    }
    assert_eq!(met(0.5), Ok(1));
    for half in [1e-12, 1e-9, 1e-6, 1e-2] {
        assert_eq!(over_a_box(0.5, half, met), Ok(1), "±{half:e}");
    }
}

/// Whole answers with every held polish wild against the same with none.
#[test]
#[ignore = "probe"]
fn zz_wild() {
    use std::collections::BTreeMap;
    let n: usize = std::env::var("WILD_N").unwrap().parse().unwrap();
    let mut rng = fuzz::pinned("curve_pair::answered_rows::wild", 7);
    let mut c: BTreeMap<(String, &str), usize> = BTreeMap::new();
    let mut shown = 0;
    let mut poses: Vec<(String, [Drawn; 2])> = Vec::new();
    for k in 0..n { for family in FAMILIES { poses.push((format!("{family:?}"), draw(&mut rng, family))); } let _ = k; }
    for slope in [1e-1, 1e-2, 1e-3] { for off in [0.05, 0.5, 0.9] { let root = off * ZERO / slope;
        for stop in [0.5, 0.6, 0.7] { poses.push(("witness".into(), [along_x(-0.3, stop), straight(slope, root, [-0.2, 0.02, 0.31])])); }
        for from in [0.0, 0.5 * root, 1.05 * root] { poses.push(("end".into(), [along_x(from, 0.25), straight(slope, root, [-0.2, 0.02, 0.31])])); }
    } }
    for (at_pose, (name, pair)) in poses.iter().enumerate() {
        let [a, b] = [&pair[0], &pair[1]].map(|d| Span::new(&d.0, d.1));
        for (p, q, turned) in [(&a, &b, false), (&b, &a, true)] {
            let said = |r: Result<super::Meetings<f64>, super::MeetRefusal<f64>>| r.ok().map(|m| m.points.iter().map(|m| (at((p, q), m), matches!(m.kind, MeetingKind::Crossing), m.point)).collect::<Vec<_>>());
            let off = said(meet(p, q, band()));
            for w in 1..=8u64 {
                let seed = ((at_pose as u64) * 16 + w).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                let on = said(super::polish::wild::during(seed, || meet(p, q, band())));
                let judged = |v: &Vec<((f64, f64), bool, Point3<f64>)>| {
                    let l: Vec<_> = v.iter().map(|&((s, t), x, _)| if turned { (t, s, x) } else { (s, t, x) }).collect();
                    wrong(pair, &l)
                };
                let what = match (&off, &on) {
                    (None, None) => "both refuse",
                    (Some(_), None) => "refuses wild",
                    (None, Some(v)) => if judged(v).is_some() { "WRONG, refused plain" } else { "answers wild alone, right" },
                    (Some(u), Some(v)) => {
                        let near = |m: &((f64, f64), bool, Point3<f64>)| v.iter().any(|n| (n.2 - m.2).norm() <= ZERO);
                        if u.len() == v.len() && u.iter().all(near) { "same" }
                        else if judged(v).is_some() { "WRONG, differs" }
                        else if u.len() == v.len() { "another place, right" } else { "another count, right" }
                    }
                };
                if !["both refuse", "refuses wild", "same"].contains(&what) && shown < 25 { shown += 1; println!("WILD {name} {at_pose} {turned} {w} {what}: {off:?} -> {on:?} {:?}", on.as_ref().and_then(judged)); }
                *c.entry((name.clone(), what)).or_default() += 1;
            }
        }
    }
    for (k, v) in c { println!("WILDSUM {k:?} {v}"); }
}
