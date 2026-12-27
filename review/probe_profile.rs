//! Scratch probe of the review.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Arc2, Decide, Ellipse2, Interval, Point2, Real, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane, SegmentShape};

fn tol() -> Tol { Tol::witness() }
fn pt<T: Decide>(x: f64, y: f64) -> Point2<T> { Point2::new(T::from_f64(x), T::from_f64(y)) }
fn arc<T: Decide>(c: Point2<T>, gap: T, sweep: f64) -> Ellipse2<T> {
    Ellipse2 { centre: c, principal: UnitVec2::exact_x(), semi_u: T::one() + gap, semi_v: T::one(), sweep: T::from_f64(sweep) }
}
fn on<T: Decide>(e: Ellipse2<T>, a: f64) -> Point2<T> { e.on_phase(UnitVec2::of_angle(T::from_f64(a))) }

/// Loops by the gap of a unit ellipse from round.
fn loops<T: Decide>(which: usize, gap: T) -> Option<(&'static str, Vec<ProfileLoop<T>>)> {
    let o = pt::<T>(0.0, 0.0);
    let k = T::from_f64;
    let left = |turn: f64, sweep: f64| {
        let e = arc(o, gap, sweep);
        let (s, c) = (k(turn).sin(), k(turn).cos());
        let t = Vec2::new(-(e.semi_u * k(sweep.sin())), e.semi_v * k(sweep.cos()));
        let out = Vec2::new(t.x * c - t.y * s, t.x * s + t.y * c);
        let to = on(e, sweep);
        vec![RawLoop::new([(on(e, 0.0), Segment::Ellipse(e)), (to, Segment::Line), (to + out * k(3.0), Segment::Line)])]
    };
    let into = |to: f64, rho: f64, dc: T| {
        let from = -0.6;
        let e = arc(o, gap, to - from);
        let end = on(e, to);
        let along = Vec2::new(-(e.semi_u * k(to.sin())), e.semi_v * k(to.cos())).normalize();
        let centre = end + Vec2::new(-along.y, along.x) * (k(rho) + dc);
        let next = Arc2 { centre, radius: k(rho.abs()), sweep: k(0.4 * rho.signum()) };
        vec![RawLoop::new([(on(e, from), Segment::Ellipse(e)), (end, Segment::Arc(next)), (next.landing(end), Segment::Line), (pt(-0.3, 0.0), Segment::Line)])]
    };
    Some(match which {
        0 => { let e = arc(o, gap, PI); ("half on chord", vec![RawLoop::new([(on(e, 0.0), Segment::Ellipse(e)), (on(e, PI), Segment::Line)])]) }
        1 => ("smooth into a line", left(0.0, FRAC_PI_4)),
        2 => ("a corner far from smooth", left(0.4, FRAC_PI_4)),
        3 => ("a corner near the band", left(-(tol().k() + 0.6) * tol().eps(), FRAC_PI_2)),
        4 => ("into the same circle", into(FRAC_PI_4, 1.0, T::zero())),
        5 => ("into radius 1.05", into(FRAC_PI_4, 1.05, T::zero())),
        6 => ("into radius 0.8", into(FRAC_PI_4, 0.8, T::zero())),
        7 => ("into radius -0.9", into(FRAC_PI_4, -0.9, T::zero())),
        8 => { let e = arc(o, gap, PI); ("two halves", vec![RawLoop::new([(on(e, 0.0), Segment::Ellipse(e)), (on(e, PI), Segment::Ellipse(e))])]) }
        9 => { // one leg the ellipse, its other half the circle of the short axis
            let e = arc(o, gap, PI);
            let c = Arc2 { centre: o, radius: T::one(), sweep: k(PI) };
            ("half ellipse and half circle", vec![RawLoop::new([(on(e, 0.0), Segment::Ellipse(e)), (on(e, PI), Segment::Arc(c))])]) }
        10 => { // slot: two ellipse ends smooth
            let e = |y: f64, s: f64| Ellipse2 { centre: pt::<T>(0.0, y), principal: UnitVec2::exact_x(), semi_u: T::one(), semi_v: T::one() + gap, sweep: k(s) };
            let (lo, hi) = (e(0.0, PI), e(5.0, PI));
            ("slot", vec![RawLoop::new([(on(lo, PI), Segment::Ellipse(lo)), (on(lo, 2.0 * PI), Segment::Line), (on(hi, 0.0), Segment::Ellipse(hi)), (on(hi, PI), Segment::Line)])]) }
        11 => { // the first leg exactly round, the second by the gap
            let (a, b) = (arc(o, T::zero(), FRAC_PI_2), arc(o, T::zero(), FRAC_PI_2));
            let b = Ellipse2 { semi_u: T::one() + gap, ..b };
            ("round then the gap", vec![RawLoop::new([(on(a, 0.0), Segment::Ellipse(a)), (on(a, FRAC_PI_2), Segment::Ellipse(b)), (on(b, PI), Segment::Line)])]) }
        12 => ("clockwise half", { let e = arc(o, gap, -PI); vec![RawLoop::new([(on(e, PI), Segment::Ellipse(e)), (on(e, 0.0), Segment::Line)])] }),
        13 => { // two loops: outer polygon round a hole? refuses containment; two far ellipses
            ("no ellipse", vec![RawLoop::new([(pt(-3.0, -3.0), Segment::Line), (pt(3.0, -3.0), Segment::Line), (pt(3.0, 3.0), Segment::Line), (pt(-3.0, 3.0), Segment::Line)]),
              RawLoop::new([(pt(1.0, 0.0), Segment::Arc(Arc2 { centre: o, radius: T::one(), sweep: k(PI) })), (pt(-1.0, 0.0), Segment::Line)])]) }
        _ => return None,
    })
}
const NAMES: usize = 14;

fn pinned(p: geom_core::Predicate) -> bool { profile::validate::PINNED_UNDER_GUIDANCE.contains(&p) }
fn stripped(r: &Recorded) -> Vec<geom_core::k_stats::Verdict> { r.verdicts.iter().copied().filter(|v| !pinned(v.predicate)).collect() }

#[test]
fn u9_point() {
    let eps = tol().eps();
    let mut bad = 0;
    for w in 0..NAMES {
        let (mut kept, mut circle, mut refused, mut inband) = (0, 0, 0, 0);
        let mut why = String::new();
        for g in [-1e6, -40.0, -5.0, -1.0, -0.51, -0.3, 0.0, 0.05, 0.1, 0.2, 0.3, 0.45, 0.5, 0.51, 0.6, 0.8, 1.5, 3.0, 4.9, 5.1, 11.0, 1e3, 1e6, 1e8] {
            let (name, l) = loops::<f64>(w, g * eps).unwrap();
            let p = Profile::new(SketchPlane::xy(), l);
            let b = Bracket::open();
            let got = p.validate_recording(tol());
            let free = b.finish();
            let (v, s) = match got { Ok(x) => x, Err(e) => { refused += 1; why = format!("{g}: {e}"); continue } };
            let e = v.loops().iter().flat_map(|l| l.segments()).any(|s| matches!(s.kind, SegmentKind::Ellipse { .. }));
            if e { kept += 1 } else { circle += 1 }
            eprintln!("DUMP {name} {g} ellipse={e} {:?}", free);
            if !free.escalations.is_empty() { inband += 1; }
            let b = Bracket::open();
            let again = p.validate_guided(tol(), &s);
            let rep = b.finish();
            if let Err(e) = &again { eprintln!("REPLAY REFUSED {name} {g}: {e}"); bad += 1; }
            if stripped(&free) != rep.verdicts || free.escalations.len() != rep.escalations.len() {
                bad += 1;
                eprintln!("F64 LOG PARTS {name} {g}: free {:?} / {:?}\n  rep {:?} / {:?}", stripped(&free), free.escalations, rep.verdicts, rep.escalations);
            }
            let (_, li) = loops::<Interval>(w, Interval::from_f64(g * eps)).unwrap();
            let b = Bracket::open();
            let again = Profile::new(SketchPlane::xy(), li).validate_guided(tol(), &s);
            let rep = b.finish();
            if again.is_err() || stripped(&free) != rep.verdicts {
                eprintln!("INTERVAL {name} {g}: {:?}\n  free {:?}\n  rep  {:?} esc {:?}", again.err().map(|e| e.to_string()), stripped(&free), rep.verdicts, rep.escalations);
            }
        }
        eprintln!("SUM {}: kept {kept} circle {circle} refused {refused} with-escalations {inband} {why}", loops::<f64>(w, 0.0).unwrap().0);
    }
    assert_eq!(bad, 0);
}

#[test]
fn u9_box() {
    let eps = tol().eps();
    let mut wrong = 0;
    for w in 0..NAMES - 1 {
        let (mut ok, mut open) = (0, 0);
        let mut why = String::new();
        // boxes [lo, hi] that hold a round member, by the witness in it.
        for (lo, hi, at) in [(-1.0, 40.0, 30.0), (-1.0, 3.0, 2.0), (0.0, 0.8, 0.7), (-1e6, 1e6, 9e5), (-1e8, 1e8, -5e7), (-2e8, 1e8, 9e7), (0.0, 2e8, 1e8)] {
            let (name, l) = loops::<f64>(w, at * eps).unwrap();
            let Ok((wit, s)) = Profile::new(SketchPlane::xy(), l).validate_recording(tol()) else { continue };
            if !s.loops.iter().flat_map(|l| &l.segments).any(|s| matches!(s, SegmentShape::Ellipse { .. })) { continue }
            let (_, li) = loops::<Interval>(w, Interval::from_bounds(lo * eps, hi * eps)).unwrap();
            let b = Bracket::open();
            let got = Profile::new(SketchPlane::xy(), li).validate_guided(tol(), &s);
            let rep = b.finish();
            let Ok(v) = got else { open += 1; why = got.err().unwrap().to_string(); continue };
            if !rep.escalations.is_empty() { open += 1; why = format!("esc {:?}", rep.escalations[0].predicate()); continue }
            ok += 1;
            for i in 0..=40 {
                let m = lo + (hi - lo) * f64::from(i) / 40.0;
                for m in [m, 0.0, 0.3, 0.6] {
                    if m < lo || m > hi { continue }
                    let p = Profile::new(SketchPlane::xy(), loops::<f64>(w, m * eps).unwrap().1);
                    let b = Bracket::open();
                    let g = p.validate_guided(tol(), &s);
                    let mr = b.finish();
                    let free = p.validate(tol());
                    let same = |x: &profile::ValidatedProfile<f64>| {
                        x.loops().len() == v.loops().len() && x.loops().iter().zip(v.loops()).all(|(a, b)| a.tangent_joints() == b.tangent_joints() && a.segments().len() == b.segments().len())
                    };
                    let g_ok = g.as_ref().is_ok_and(same);
                    let f_ok = free.as_ref().is_ok_and(same);
                    if !g_ok || !f_ok || mr.verdicts != rep.verdicts {
                        wrong += 1;
                        eprintln!("BOX PARTS {name} [{lo},{hi}]@{at} m={m}: guided {:?} free {:?}\n  {:?}\n  {:?}", g.err().map(|e| e.to_string()), free.err().map(|e| e.to_string()), rep.verdicts, mr.verdicts);
                    }
                }
            }
            let _ = &wit;
        }
        eprintln!("BOXSUM {}: certified {ok}, open/refused {open} {why}", loops::<f64>(w, 0.0).unwrap().0);
    }
    assert_eq!(wrong, 0);
}
