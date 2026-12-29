//! **What a found meeting leaves owed, a box against its members**
//! (`pose`'s module docs, "The spans' ends, and deflation" and "A root at a
//! found meeting").
#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Circle, Curve3, Frame, StoresFoot};
use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
use geom_core::{Arc2, Band, Decide, Point2, Point3, Size, Tol, UnitVec3, Vec3};

use super::{Hit, InOnePlane, MeetRefusal, MeetingKind, Meetings, SketchSpan, Span, meet};
use crate::SketchLine;

/// A line and an arc, or two arcs, that meet about an end of one.
#[derive(Clone, Copy, Debug)]
struct Pose {
    /// The first's radius, the arc's in every pose.
    r: f64,
    /// The second's radius, or `None` for a line.
    other: Option<f64>,
    /// How far the one passes the other at the extreme between their roots.
    deep: f64,
    /// Whether two circles stand one inside the other.
    inside: bool,
    /// Where each span starts, from the root in shares of the way to the extreme.
    from: [f64; 2],
    /// How far each runs, in the same.
    long: [f64; 2],
    /// Which way each runs.
    back: [bool; 2],
    /// How the second moves along the normal, along the tangent, and over the
    /// plane.
    moved: [Off; 3],
    /// Whether the pair is given in one plane.
    given: bool,
    /// The slope of a line over the plane.
    lean: f64,
}

fn told<T: StoresFoot + Decide>(p: T, pose: Pose) -> Option<String> {
    let k = T::from_f64;
    let band = Band::linear(Tol::witness()).unwrap();
    let Pose { r, other, deep, .. } = pose;
    // The extreme is at `(0, r)`: the second's nearest point to it is `deep`
    // inside the first (outside, where that is negative).
    let centre = match other {
        None => 0.0,
        Some(rb) if pose.inside => r - deep - rb,
        Some(rb) => r - deep + rb,
    };
    let deep = deep.max(0.0);
    // The angle of the root on the first, and on the second about its own centre.
    let psi = match other {
        None => (1.0 - deep / r).acos(),
        Some(rb) => {
            let c = centre;
            let cos = (r * r + c * c - rb * rb) / (2.0 * r * c);
            if cos.is_finite() {
                cos.clamp(-1.0, 1.0).acos()
            } else {
                0.0
            }
        }
    };
    // Of a touch, a stretch of about the band.
    let psi = if psi > 0.0 {
        psi
    } else {
        (Tol::witness().eps() / r).sqrt()
    };
    let way = |back: bool| if back { -1.0 } else { 1.0 };
    // Angles from the extreme: the root is at `-1` in shares of `psi`.
    let run = |i: usize| {
        let from = -1.0 + pose.from[i];
        let to = from + way(pose.back[i]) * pose.long[i];
        (from, to)
    };
    let [up, along, over] = pose.moved.map(|m| off(p, m));
    let arc = |r: f64, (cx, cy): (T, T), mid: f64, psi: f64, run: (f64, f64)| {
        let at = |s: f64| mid + s * psi;
        (r, (cx, cy), at(run.0), at(run.1))
    };
    let quarter = core::f64::consts::FRAC_PI_2;
    let a = arc(r, (k(0.0), k(0.0)), quarter, -psi, run(0));
    let second = other.map(|rb| {
        let half = r * psi.sin();
        let far = r * psi.cos() - centre;
        let own = half.atan2(far.abs());
        // The extreme is over the second's centre, or under it.
        let (mid, own) = if pose.inside {
            (quarter, -own)
        } else {
            (-quarter, own)
        };
        arc(rb, (along, k(centre) + up), mid, own, run(1))
    });
    let height = r - deep;
    let segment = {
        let half = r * psi.sin();
        let (x0, x1) = run(1);
        [x0, x1].map(|x| (k(x * half) + along, k(height) + up))
    };
    let met: Result<Meetings<T>, MeetRefusal<T>> = if pose.given {
        let arc = |(r, (cx, cy), t0, t1): (f64, (T, T), f64, f64)| {
            let at = |t: f64| Point2::new(cx + k(r * t.cos()), cy + k(r * t.sin()));
            let arc = Arc2 {
                centre: Point2::new(cx, cy),
                radius: k(r),
                sweep: k(t1 - t0),
            };
            SketchSpan::arc(at(t0), at(t1), arc).ok()
        };
        let b = match second {
            Some(b) => arc(b)?,
            None => {
                let [q0, q1] = segment.map(|(x, y)| Point2::new(x, y));
                SketchSpan::line(&SketchLine::through(q0, q1).ok()?, q1)
            }
        };
        InOnePlane::in_sketch(arc(a)?, b).meet(band)
    } else {
        let arc = |(r, (cx, cy), t0, t1): (f64, (T, T), f64, f64), z: T| {
            let axis = Vec3::new(k(0.0), k(0.0), k((t1 - t0).signum()));
            let frame = Frame::new(
                Point3::new(cx, cy, z),
                axis,
                Vec3::new(k(1.0), k(0.0), k(0.0)),
            );
            let s = (t1 - t0).signum();
            (
                Curve3::Circle(Circle::new(frame, Size::fixture(k(r)))),
                (k(s * t0), k(s * t1)),
            )
        };
        let a = arc(a, k(0.0));
        let b = match second {
            Some(b) => arc(b, over),
            None => {
                let [q0, q1] = segment.map(|(x, y)| Point3::new(x, y, over + x * k(pose.lean)));
                let d = q1 - q0;
                (Curve3::line(q0, UnitVec3::along(d)), (k(0.0), d.norm()))
            }
        };
        meet(&Span::new(&a.0, a.1), &Span::new(&b.0, b.1), band)
    };
    let met = met.ok()?;
    let hit = |h: &Hit<T>| match h {
        Hit::End(end) => format!("{end:?}"),
        _ => "in".to_owned(),
    };
    let kinds: Vec<_> = met
        .points
        .iter()
        .map(|m| {
            let kind = match m.kind {
                MeetingKind::Crossing => "crossing",
                MeetingKind::Touch { .. } => "touch",
                MeetingKind::AtEnd => "end",
                MeetingKind::Along => "along",
                MeetingKind::Undecided => "undecided",
            };
            format!("{kind} {}/{}", hit(&m.on_a), hit(&m.on_b))
        })
        .collect();
    Some(format!(
        "shared {:?} {kinds:?} took {}",
        met.shared,
        met.took_in.len()
    ))
}

/// Pairs that pass each other by about the zero, moved so that whether they
/// touch turns in most boxes, at radii from a few dozen of the tolerance up.
fn drawn(draw: &mut Draw, tol: Tol) -> (Pose, f64) {
    let eps = tol.eps();
    let r = draw.pick(&[1.0, 0.03, 40.0, 1e3 * eps, 40.0 * eps, 21.0 * eps]);
    // Two circles nearer one size than the band are one curve or are not, which
    // is another question.
    let near = if r > 1e4 * eps { 0.98 } else { 0.5 };
    let other = draw.pick(&[None, None, Some(0.5), Some(near), Some(3.0)]);
    let given = draw.pick(&[true, false]);
    let deep = eps * draw.pick(&[0.0, 0.9, 0.95, 0.99, 1.0, 1.0, 1.0, 1.0, 1.01, 1.1]);
    let place =
        |draw: &mut Draw, of: &[f64]| (0.0, draw.pick(of) * eps, draw.pick(&[0.0, 1.0, -1.0]));
    let up = (
        0.0,
        draw.pick(&[0.0, 0.0, 0.0, 0.1, -0.1]) * eps,
        draw.pick(&[1.0, -1.0]),
    );
    let along = place(draw, &[0.0, 0.1, 0.3, 0.5, 0.95]);
    let over = place(draw, &[0.0, 0.0, 0.3, 0.95]);
    let from = [0, 1].map(|_| draw.pick(&[0.0, 0.0, 0.0, 0.3, 1.0, 2.0, -20.0]));
    let long = [0, 1].map(|_| draw.pick(&[0.6, 1.0, 3.0, 10.0, 60.0]));
    let back = [0, 1].map(|_| draw.pick(&[true, false]));
    // Half of them start short of the extreme and run back from it, most of them
    // in one plane: the root on the far side is then offered or is not.
    let aimed = draw.pick(&[true, false]);
    let (from, back) = if aimed {
        ([draw.pick(&[0.3, 2.0]), 0.3], [true, true])
    } else {
        (from, back)
    };
    let given = given || (aimed && draw.pick(&[true, true, false]));
    let pose = Pose {
        r,
        other: other.map(|x| x * r),
        deep,
        inside: draw.pick(&[true, false]),
        from,
        long,
        back,
        moved: [up, along, over],
        given,
        lean: if given {
            0.0
        } else {
            draw.pick(&[0.0, 0.0, 1e-5, 1e-3, 0.3])
        },
    };
    let half = if aimed {
        draw.pick(&[1e-7, 1e-5, 1e-5])
    } else {
        draw.pick(&[1e-7, 1e-5, 1e-3, 0.02, 0.06, 0.2])
    };
    (pose, half * eps)
}

/// **A box lists the meetings that each of its members lists**, and what their
/// stretches took in. Red where whether the two touch is left unsaid over a box
/// that leaves it open ([`super::pose`]'s `in_zero`): the box then offers a root
/// that a member does not.
#[test]
fn a_box_lists_the_meetings_of_its_members_about_a_touch() {
    let tol = Tol::witness();
    let mut draw = Draw(0x0b0d_2912);
    let mut tally = Tally::default();
    for _ in 0..2_000 {
        let (pose, half) = drawn(&mut draw, tol);
        trial(
            &mut tally,
            (half, tol),
            |p| told(p, pose),
            |p| told(p, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    tally.answers_alike("meet about a touch", 400);
}

/// ZZ: a line through a point of a circle, leaning out of its plane, everything
/// about the edges of the space arm's proofs, the lean and the radius moved.
#[test]
fn zz_space() {
    use geom_core::Interval;
    use geom_core::k_stats::Bracket;
    let tol = Tol::witness();
    let eps = tol.eps();
    let e = 10.0 * eps;
    let mut draw = Draw(0x0b0d_3000 + std::env::var("ZZ_SEED").ok().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0) * 7919);
    let n: usize = std::env::var("ZZ_N").ok().and_then(|n| n.parse().ok()).unwrap_or(20_000);
    fn run<T: StoresFoot + Decide>(p: T, (r, lean, turn, off, up, from, long, arc, which, rel): (f64, f64, f64, f64, f64, f64, f64, (f64, f64), usize, f64)) -> Option<String> {
        let k = T::from_f64;
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |i: usize, x: f64| if i == which { k(x) + p * k(x * rel) } else { k(x) };
        let (r, lean, turn) = (at(0, r), at(1, lean), at(2, turn));
        let frame = Frame::new(Point3::origin(), Vec3::new(k(0.0), k(0.0), k(1.0)), Vec3::new(k(1.0), k(0.0), k(0.0)));
        let c = Curve3::Circle(Circle::new(frame, Size::fixture(r)));
        let dir = Vec3::new(-turn.sin() * lean.cos(), turn.cos() * lean.cos(), lean.sin());
        let l = Curve3::line(Point3::new(r + at(3, off), k(0.0), at(4, up)), UnitVec3::along(dir));
        let met = meet(&Span::new(&c, (k(arc.0), k(arc.1))), &Span::new(&l, (at(5, from), at(5, from) + k(long))), band).ok()?;
        let hit = |h: &Hit<T>| match h { Hit::End(end) => format!("{end:?}"), _ => "in".to_owned() };
        let place = |m: &super::Meeting<T>| format!("{}{}/{}", match m.kind { MeetingKind::Crossing => "crossing ", MeetingKind::Touch { .. } => "touch ", MeetingKind::AtEnd => "end ", MeetingKind::Along => "along ", MeetingKind::Undecided => "undecided " }, hit(&m.on_a), hit(&m.on_b));
        let points: Vec<_> = met.points.iter().map(place).collect();
        let took: Vec<_> = met.took_in.iter().map(|(i, m)| format!("{i} {}", place(m))).collect();
        Some(format!("{:?} {points:?} took {took:?} beside {} undecided {}", met.shared, met.beside.len(), met.undecided.is_some()))
    }
    let mut said: std::collections::BTreeMap<String, [usize; 4]> = Default::default();
    let mut shown = 0;
    for _ in 0..n {
        let r = if std::env::var_os("ZZ_LEVEL").is_some() { draw.pick(&[1.0, 0.03, 1e3 * eps, 1e2 * eps, 21.0 * eps, 22.0 * eps, 12.0 * eps, 30.0 * eps]) } else { draw.pick(&[1.0, 0.03, 40.0, 1e3 * eps, 1e2 * eps]) };
        let edge = (4.0 * e / r).cbrt().min(1.0);
        let lean = edge * draw.pick(&[1.0, 1.0, 1.0, 0.9, 1.1, 0.1, 1e-2, 1e-3]);
        let level = std::env::var_os("ZZ_LEVEL").is_some();
        let turn = draw.pick(&[0.0, 0.0, 1e-9, 1e-6, 1e-4, 1e-3, 0.1, 1.0]) * draw.pick(&[1.0, -1.0]);
        let near = [0.0, 0.0, 0.3, 0.6, 0.9, 0.97, -0.3, -0.6, -0.9, -0.97];
        let (off, up) = (draw.pick(&near) * eps, draw.pick(&near) * eps);
        let (off, up) = if off.hypot(up) > 0.99 * eps { (off, 0.0) } else { (off, up) };
        let long = draw.pick(&[0.01, 0.1, 1.0, 3.0, 1.0]) * r;
        let from = draw.pick(&[0.0, 0.0, 0.0, -0.5, -1.0]) * long;
        let (lean, turn, from) = if level {
            let flat = eps / r;
            let turn = draw.pick(&[0.0, 0.3 * flat, flat / 3.2, flat / 3.0, flat, 5.0 * flat, 10.0 * flat, 11.0 * flat, (0.5 * flat).sqrt(), (2.0 * flat).sqrt(), (3.0 * flat).sqrt(), (20.0 * flat).sqrt(), 1e-3, 0.1, 1.0]) * draw.pick(&[1.0, -1.0]);
            let lean = draw.pick(&[0.0, 0.1, 0.3, 0.45, 0.5, 0.55, 0.9, 1.0, 2.0, 5.0]) * eps / draw.pick(&[long, r, r]);
            (lean, turn, if draw.pick(&[true, false]) { from + draw.pick(&[0.0, 1.0, 5.0, 9.9, 10.1, 30.0, -5.0, -9.9, -30.0]) * eps } else { from })
        } else { (lean, turn, from) };
        let arc = draw.pick(&[(0.0, 1.5), (-1.5, 0.0), (-1.0, 1.0), (0.0, 0.1), (-0.001, 1.0)]);
        let which = if level { draw.pick(&[0usize, 1, 2, 3, 4, 5]) } else { draw.pick(&[0usize, 1, 1, 1, 2]) };
        let (off, up) = if level { (draw.pick(&[off, off, 2.0 * eps, 9.8 * eps, -9.8 * eps, 5.0 * eps]), draw.pick(&[up, up, 0.0, 9.0 * eps, 4.0 * eps])) } else { (off, up) };
        let rel = draw.pick(&[1.0]);
        let half = draw.pick(&[1e-9, 1e-6, 1e-4, 1e-2, 0.05, 0.05, 0.2]);
        let pose = (r, lean, turn, off, up, from, long, arc, which, rel);
        let bracket = Bracket::open();
        let got = run(Interval::from_bounds(-half, half), pose);
        let log = bracket.finish();
        let Some(got) = got else { continue };
        if log.left_open().any() { continue }
        // Which of the proofs parts the members: read off the members' records.
        let mut keys: std::collections::BTreeSet<Vec<String>> = Default::default();
        let mut wrong = None; let mut refused = false; let mut mid = false;
        for i in -20..=20 {
            let p = half * f64::from(i) / 20.0;
            let bracket = Bracket::open();
            let one = run(p, pose);
            let rec = bracket.finish();
            if i == 0 { mid = one.as_ref() == Some(&got) && rec.verdicts == log.verdicts; }
            let mut roads: Vec<_> = rec.verdicts.iter().map(|v| format!("{:?}", v.predicate)).filter(|v| ["FoundOne", "FoundRun", "Bend", "Turn", "PastEnd", "TouchZero", "EndSide", "EndChord", "SpanClear"].iter().any(|n| v.contains(n))).collect();
            roads.sort(); roads.dedup();
            keys.insert(roads);
            match one { None => refused = true, Some(one) if one != got => { wrong.get_or_insert((p, one)); } _ => {} }
        }
        let mut open: Vec<_> = keys.iter().flatten().filter(|k| !keys.iter().all(|s| s.contains(*k))).map(|s| s.replace("geom_brep::EdgePairPose::", "")).collect();
        open.sort(); open.dedup();
        let row = said.entry(format!("{open:?}")).or_default();
        row[0] += 1; row[1] += usize::from(wrong.is_some()); row[2] += usize::from(refused); row[3] += usize::from(wrong.is_some() && mid);
        if let Some((p, one)) = wrong { shown += 1; if shown < 12 { println!("{open:?} {pose:?} ±{half:e} box {got} at {p:e} {one}"); } }
    }
    for (k, v) in said { println!("Q {k}: answered {} wrong {} refused {} certified falsely {}", v[0], v[1], v[2], v[3]); }
}
