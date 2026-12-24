use super::rows::{held, knotted, lifted, many_spans, run_edge, shifted, wave};
use super::*;
use geom_core::Interval;
use geom_core::test_support::RawEnds as _;
use std::sync::Arc as Rc;
use test_utils::fuzz::{self, Rng};

type C = Curve3<f64>;
type I = Curve3<Interval>;

fn nurbs(degree: usize, inner: Vec<f64>, control: Vec<Point3<f64>>, w: Vec<f64>) -> Option<C> {
    let mut k = vec![0.0; degree + 1];
    k.extend(inner);
    k.extend(vec![1.0; degree + 1]);
    Some(Curve3::Nurbs(Rc::new(
        geom::NurbsCurve3::new(geom_core::KnotVector::clamped(k, degree).ok()?, control, w).ok()?,
    )))
}

const KINDS: usize = 11;
fn draw(r: &mut Rng, kind: usize) -> Option<(C, (f64, f64))> {
    let scale = [1e-3, 1.0, 50.0][r.below(3)];
    let p = |r: &mut Rng| {
        Point3::new(r.range(-scale, scale), r.range(-scale, scale), r.range(-scale, scale))
    };
    match kind {
        0..=4 => super::super::locus_fuzz::carrier(r, kind),
        5 => {
            let (a, b) = (p(r), p(r));
            let (d, l) = UnitVec3::chord(b - a);
            Some((Curve3::line(a, d), (0.0, l)))
        }
        6 => {
            let x = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), 1.0);
            let u = x.cross(Vec3::new(0.3, 1.0, 0.2));
            let c = Curve3::circle(p(r), x.normalize(), geom_core::Size::fixture(scale * r.range(0.1, 2.0)), u.normalize());
            let a = r.range(-7.0, 7.0);
            Some((c, (a, a + r.range(0.01, 6.28))))
        }
        // random knots, repeated, weights
        7 | 8 => {
            let degree = 2 + r.below(3);
            let n = r.below(20);
            let mut inner = Vec::new();
            let mut last = 0.0;
            for i in 0..n {
                let x = (i as f64 + r.range(0.1, 0.9)) / n as f64;
                let m = if r.unit() < 0.3 { 1 + r.below(degree) } else { 1 };
                assert!(x > last);
                last = x;
                inner.extend(vec![x; m]);
            }
            let count = inner.len() + degree + 1;
            let smooth = r.unit() < 0.5;
            let mut control: Vec<_> = (0..count)
                .map(|i| {
                    if smooth {
                        let t = 5.0 * i as f64 / count as f64;
                        Point3::new(scale * t.cos(), scale * t.sin(), scale * 0.2 * t)
                    } else {
                        p(r)
                    }
                })
                .collect();
            if kind == 8 {
                *control.last_mut().unwrap() = control[0];
            }
            let w = (0..count).map(|_| if smooth { 1.0 } else { r.log_uniform(0.02, 50.0) }).collect();
            nurbs(degree, inner, control, w).map(|c| {
                (c, if kind == 8 || r.unit() < 0.3 { (0.0, 1.0) } else { (r.range(0.0, 0.5), r.range(0.5, 1.0)) })
            })
        }
        // turns back along its chord
        9 => {
            let u = (p(r) - p(r)) * 0.3;
            let o = p(r);
            let eps = r.log_uniform(1e-9, 1e-1);
            let n = 4 + r.below(6);
            let control: Vec<_> = (0..n).map(|_| o + u * r.range(-1.0, 1.0) + (p(r) - o) * eps).collect();
            let inner: Vec<f64> = (1..n - 3).map(|i| i as f64 / (n - 3) as f64).collect();
            nurbs(3, inner, control, vec![1.0; n]).map(|c| (c, (0.0, 1.0)))
        }
        _ => {
            let c = many_spans([5, 60, 400][r.below(3)], scale);
            let a = r.range(0.0, 0.9);
            Some((c, (a, r.range(a, 1.0))))
        }
    }
}

fn boxed_by(c: &C, w: f64) -> I {
    let i = Interval::from_bounds(-w, w);
    let by = Vec3::new(i, i, i);
    let l = lifted(c);
    if w == 0.0 {
        return l;
    }
    match &l {
        Curve3::Nurbs(n) => Curve3::Nurbs(Rc::new(n.map_points(|q| q + by))),
        Curve3::Periodic(n) => Curve3::Periodic(Rc::new(n.map_points(|q| q + by))),
        _ => l.translated(by).unwrap(),
    }
}
fn member(c: &C, w: f64, seed: f64) -> C {
    if w == 0.0 {
        return c.clone();
    }
    let d = |x: f64| 0.999 * w * (if (seed * 13.0).sin() > 0.0 { x.signum() } else { x });
    match c {
        Curve3::Nurbs(n) => Curve3::Nurbs(Rc::new(n.map_points(|q| {
            let h = q.x * 1e7 + q.y * 3e7 + q.z * 7e7 + seed;
            q + Vec3::new(d(h.sin()), d((h * 1.7).sin()), d((h * 2.3).sin()))
        }))),
        _ => shifted(c, Vec3::new(d(seed.sin()), d((seed * 1.7).sin()), d((seed * 2.3).sin()))),
    }
}
fn lift(q: Point3<f64>) -> Point3<Interval> {
    q.map(Interval::from_f64)
}
fn sub(r: &mut Rng, (a, b): (f64, f64)) -> Option<(f64, f64)> {
    let (a, b) = (a.min(b), a.max(b));
    let l = if r.unit() < 0.3 { b - a } else { (b - a) * r.log_uniform(1e-7, 1.0) };
    let s = a + (b - a - l) * r.unit();
    let e = (s + l).min(b);
    (s < e).then_some((s, e))
}
/// least sampled distance q..c, refined
fn least_to(c: &C, (a, b): (f64, f64), q: Point3<f64>, n: usize) -> f64 {
    let f = |t: f64| (c.eval(t.clamp(a, b)) - q).norm();
    let (mut t, mut h) = (a, (b - a) / n as f64);
    let mut best = f(a);
    for k in 1..=n {
        let s = a + (b - a) * k as f64 / n as f64;
        if f(s) < best {
            best = f(s);
            t = s;
        }
    }
    for _ in 0..50 {
        for s in [t - h, t + h] {
            if f(s) < best {
                best = f(s);
                t = s;
            }
        }
        h *= 0.6;
    }
    best
}
fn seed_rng(name: &'static str, _k: u64) -> Rng {
    fuzz::start(name)
}

fn holds(name: &'static str, trials: usize) {
    let mut r = seed_rng(name, 0);
    let mut n = [[0usize; 3]; KINDS];
    let (mut bad_foot, mut bad_reach, mut bad_low, mut bad_f64) = (0, 0, 0, 0);
    let mut worst: [f64; 4] = [0.0; 4];
    let mut lows = 0usize;
    let mut poison = [0usize; KINDS];
    for trial in 0..trials {
        let kind = trial % KINDS;
        let Some((c, s)) = draw(&mut r, kind) else { continue };
        let Some(span) = sub(&mut r, s) else { continue };
        let out = [0.0, 1.0, 1000.0][r.below(3)];
        let c = shifted(&c, Vec3::new(out, -0.7 * out, 0.3 * out));
        let w = [0.0, 1e-12, 1e-9, 1e-7][r.below(4)];
        let bx = boxed_by(&c, w);
        // the ends held as points or as boxes
        let pad = if r.unit() < 0.3 { 0.2 * r.unit() * (span.1 - span.0) } else { 0.0 };
        let ends = (Interval::from_bounds(span.0, span.0 + pad), Interval::from_bounds(span.1 - pad, span.1));
        let Some(cover) = bx.cover_over(ParamWindow::new(ends.0, ends.1)).ok() else { continue };
        let straight = kind == 5;
        let piece = RunPiece::of(&bx, None, ends);
        let _ = &piece;
        let chord = if straight { piece.chord.clone() } else { Chord::curved(&bx, ends, Some(cover.clone())) };
        n[kind][0] += 1;
        if chord.dir.get().x.unasked_ends().is_none() {
            poison[kind] += 1;
        }
        let (pi, qi) = (bx.eval(ends.0), bx.eval(ends.1));
        let rp = cover.range_about(&Around::Point(pi)).1;
        let rq = cover.range_about(&Around::Point(qi)).1;
        for m in 0..3 {
            let mem = member(&c, w, r.range(0.0, 1e3));
            let f = [0.0, 1.0, r.unit()][m];
            let g = [0.0, 1.0, r.unit()][m];
            let t = (span.0 + pad * f, span.1 - pad * g);
            let (p0, q0) = (mem.eval(t.0), mem.eval(t.1));
            let size = 1e3 * f64::EPSILON * 0.0 + 8.0 * f64::EPSILON * (out + (p0 - Point3::origin()).norm());
            let pts: Vec<_> = (0..=64).map(|k| mem.eval((t.0 + (t.1 - t.0) * k as f64 / 64.0).min(t.1))).collect();
            for x in &pts {
                for (reach, from) in [(rp, p0), (rq, q0)] {
                    let d = (*x - from).norm();
                    if !(d <= reach.hi() + size) {
                        bad_reach += 1;
                        worst[0] = worst[0].max(d - reach.hi());
                    }
                }
            }
            let u = q0 - p0;
            if u.norm() == 0.0 {
                n[kind][1] += 1;
                continue;
            }
            let u = u.normalize();
            let along = (qi - pi).norm();
            if chord.dir.get().x.unasked_ends().is_some() && along.lo() > 0.0 {
                // the ends, read along the chord from the piece's own first point
                let d = chord.dir.get();
                let hi = (chord.b - pi).dot(d).hi();
                let lo = (chord.a - pi).dot(d).lo();
                for x in &pts {
                    let foot = (*x - p0).dot(u);
                    let slack = size * (1.0 + (*x - p0).norm() / (q0 - p0).norm());
                    if foot > hi + slack || foot < lo - slack {
                        bad_foot += 1;
                        worst[1] = worst[1].max((foot - hi).max(lo - foot));
                    }
                }
                n[kind][2] += 1;
            }
            // targets just past the extreme feet, and about the piece
            let far = pts.iter().copied().reduce(|x, y| if (y - x).dot(u) > 0.0 { y } else { x }).unwrap();
            let back = pts.iter().copied().reduce(|x, y| if (y - x).dot(u) < 0.0 { y } else { x }).unwrap();
            let l = (q0 - p0).norm();
            let gap = r.log_uniform(1e-10, 1.0).min(10.0 * l);
            let any = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * gap;
            for target in [far + u * gap, back - u * gap, q0 + u * gap, p0 - u * gap, far + any, pts[r.below(65)] + any] {
                let truth = least_to(&mem, t, target, 128);
                with_near_run_start(r.below(3) as u32, || {
                    // interval, spans' ends boxed or not
                    let Some(mut run) = NearRun::of(RunFrom::Edge(&run_edge(&bx, ends)), &[RunPart::Vertex(lift(target))]) else { return };
                    for _ in 0..5 {
                        let low = key_lo(run.low());
                        lows += 1;
                        // the interval's low end is a proof; the sampled points round
                        if low > truth + size {
                            bad_low += 1;
                            worst[2] = worst[2].max(low - truth);
                            if bad_low < 4 {
                                println!("BAD low {low:e} truth {truth:e} kind {kind} w {w:e} out {out} span {span:?} pad {pad:e}");
                            }
                        }
                        if !run.step() {
                            break;
                        }
                    }
                });
                // at f64, the member itself
                with_near_run_start(r.below(3) as u32, || {
                    let mut run = NearRun::of(RunFrom::Edge(&run_edge(&mem, t)), &[RunPart::Vertex(target)]).unwrap();
                    for _ in 0..4 {
                        let low = run.low();
                        if low > truth + 32.0 * size {
                            bad_f64 += 1;
                            worst[3] = worst[3].max(low - truth);
                            if bad_f64 < 4 {
                                println!("BAD f64 {low:e} truth {truth:e} kind {kind} out {out} span {t:?} l {l:e} size {size:e}");
                            }
                        }
                        if !run.step() {
                            break;
                        }
                    }
                });
            }
        }
    }
    println!("{name}: pieces[kind]=[drawn, zero-chord members, feet checked] {n:?}\n poison dir {poison:?}\n lows {lows} BAD reach {bad_reach} foot {bad_foot} low {bad_low} f64 {bad_f64} worst {worst:?}");
    if std::env::var("NR_MODE").is_err() {
        assert_eq!((bad_reach, bad_foot, bad_low, bad_f64), (0, 0, 0, 0));
    }
}
fn trials(n: usize) -> usize {
    std::env::var("NR_TRIALS").ok().and_then(|x| x.parse().ok()).unwrap_or(n)
}
#[test]
fn pr_holds_a() { holds("pa", trials(1100)) }
#[test]
fn pr_holds_b() { holds("pb", trials(1100)) }

/// two edges against brute force: ends, inside, along a stretch.
fn pairs(name: &'static str, trials: usize) {
    let mut r = seed_rng(name, 0);
    let (mut bad, mut count, mut runs) = (0, [0usize; 4], 0);
    let mut worst: f64 = 0.0;
    let mut tight = [0usize; 4];
    for trial in 0..trials {
        let kind = trial % KINDS;
        let Some((c, s)) = draw(&mut r, kind) else { continue };
        let Some(span) = sub(&mut r, s) else { continue };
        let out = [0.0, 1.0, 1000.0][r.below(3)];
        let c = shifted(&c, Vec3::new(out, -0.7 * out, 0.3 * out));
        let w = [0.0, 1e-12, 1e-9, 1e-7][r.below(4)];
        let l = (c.eval(span.1) - c.eval(span.0)).norm();
        if l == 0.0 { continue }
        let gap = r.log_uniform(1e-9, 1.0) * l.max(1e-6);
        let shape = trial / KINDS % 4;
        let dir = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize();
        let (d, other) = match shape {
            // the next stretch of the same curve: least at the ends
            0 => {
                let m = 0.5 * (span.0 + span.1);
                let k = (span.1 - span.0) * r.log_uniform(1e-7, 0.4);
                (c.clone(), (m + k, span.1.max(m + 2.0 * k)))
            }
            // the same curve moved: least along a whole stretch
            1 => (shifted(&c, dir * gap), span),
            // another carrier through a point beside an inner point: least inside
            2 => {
                let Some((e, es)) = draw(&mut r, r_kind(trial)) else { continue };
                let Some(es) = sub(&mut r, es) else { continue };
                let at = c.eval(0.5 * (span.0 + span.1)) + dir * gap;
                let by = at - e.eval(0.5 * (es.0 + es.1));
                (shifted(&e, by), es)
            }
            // end to end across a gap along the chord
            _ => {
                let Some((e, es)) = draw(&mut r, r_kind(trial)) else { continue };
                let Some(es) = sub(&mut r, es) else { continue };
                let u = (c.eval(span.1) - c.eval(span.0)).normalize();
                let by = c.eval(span.1) + u * gap - e.eval(es.0);
                (shifted(&e, by), es)
            }
        };
        let span = if shape == 0 { (span.0, 0.5 * (span.0 + span.1)) } else { span };
        if !(other.0 < other.1) { continue }
        let (bc, bd) = (boxed_by(&c, w), boxed_by(&d, w));
        let (mc, md) = (member(&c, w, r.range(0.0, 1e3)), member(&d, w, r.range(0.0, 1e3)));
        // brute: alternate refinement from a 40x40 grid
        let mut best = (f64::INFINITY, 0.0);
        for k in 0..=40 {
            let t = (span.0 + (span.1 - span.0) * k as f64 / 40.0).min(span.1);
            let q = mc.eval(t);
            let x = least_to(&md, other, q, 40);
            if x < best.0 { best = (x, t) }
        }
        let mut h = (span.1 - span.0) / 40.0;
        for _ in 0..25 {
            for t in [best.1 - h, best.1 + h] {
                let t = t.clamp(span.0, span.1);
                let x = least_to(&md, other, mc.eval(t), 40);
                if x < best.0 { best = (x, t) }
            }
            h *= 0.5;
        }
        let size = 16.0 * f64::EPSILON * (out + 1.0 + (mc.eval(span.0) - Point3::origin()).norm());
        with_near_run_start(r.below(4) as u32, || {
            let mut run = NearRun::of(RunFrom::Edge(&run_edge(&bc, held(span))), &[RunPart::Edge(&run_edge(&bd, held(other)))]).unwrap();
            runs += 1;
            count[shape] += 1;
            loop {
                let low = key_lo(run.low());
                if low > best.0 + size {
                    bad += 1;
                    worst = worst.max(low - best.0);
                    if bad < 4 { println!("BAD pair {low:e} truth {:e} kind {kind} shape {shape} w {w:e} out {out} cuts {}", best.0, run.cuts()) }
                }
                if low >= 0.98 * best.0 { tight[shape] += 1; break }
                if run.cuts() >= 60 || !run.step() { break }
            }
        });
    }
    println!("{name}: runs {runs} per shape {count:?} tight within 2% {tight:?} BAD {bad} worst {worst:e}");
    if std::env::var("NR_MODE").is_err() { assert_eq!(bad, 0) }
}
fn r_kind(trial: usize) -> usize { (trial * 7 + 3) % KINDS }
#[test]
fn pr_pairs_a() { pairs("pc", trials(1100)) }
#[test]
fn pr_pairs_b() { pairs("pd", trials(1100)) }

/// old against new: the first bound, and the cuts to a bar.
#[test]
fn pr_old_new() {
    let mut r = seed_rng("pe", 0);
    let (mut n, mut first_worse, mut first_better, mut cuts_worse, mut cuts_better, mut lost, mut uncert) = (0, 0, 0, 0, 0, 0, 0);
    let mut worst: f64 = 0.0;
    let mut wc = 0i64;
    let mut fewer = 0;
    let mut only = (0usize, 0usize, 0f64);
    for trial in 0..trials(1650) {
        let kind = trial % KINDS;
        let Some((c, s)) = draw(&mut r, kind) else { continue };
        let Some(span) = sub(&mut r, s) else { continue };
        let Some((d, s)) = draw(&mut r, r_kind(trial / 3)) else { continue };
        let Some(other) = sub(&mut r, s) else { continue };
        let out = [0.0, 1.0, 1000.0][r.below(3)];
        let by = Vec3::new(out, -0.7 * out, 0.3 * out);
        let c = shifted(&c, by);
        let l = (c.eval(span.1) - c.eval(span.0)).norm();
        let gap = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * (l * r.log_uniform(1e-3, 3.0));
        let d = shifted(&d, c.eval(span.1) + gap - d.eval(other.0));
        let (bc, bd) = (lifted(&c), lifted(&d));
        let go = |mode: u32| in_mode(mode, || {
            let mut run = NearRun::of(RunFrom::Edge(&run_edge(&bc, held(span))), &[RunPart::Edge(&run_edge(&bd, held(other)))]).unwrap();
            let first = run.low();
            while run.cuts() < 300 && run.high().is_some_and(|(h, _)| key_lo(run.low()) < 0.9 * key_hi(h)) && run.step() {}
            let done = run.high().is_some_and(|(h, _)| key_lo(run.low()) >= 0.9 * key_hi(h));
            (first, run.cuts(), done, run.low())
        });
        let (o, w, own) = (go(1), go(0), go(2));
        n += 1;
        let (a, b) = (key_lo(o.0), key_lo(w.0));
        if b < a { println!("FIRST kinds {kind}/{} scale span {span:?} other {other:?} out {out} old {a:e} new {b:e} high {:?}", r_kind(trial / 3), w.3); first_worse += 1; worst = worst.max((a - b) / a); }
        if b > a { first_better += 1 }
        if o.2 && !w.2 { lost += 1; println!("LOST kind {kind} {o:?} {w:?}") }
        if o.2 && w.2 && w.1 > o.1 { println!("CUTS kinds {kind}/{} out {out} old {} new {}", r_kind(trial / 3), o.1, w.1); cuts_worse += 1; wc = wc.max(i64::from(w.1) - i64::from(o.1)); }
        if (w.2 && !o.2) || (w.2 && w.1 < o.1) { cuts_better += 1 }
        if o.3.is_certified() && !w.3.is_certified() { uncert += 1 }
        // the old range dropped
        if own.1 < w.1 { fewer += 1 }
        if own.1 > w.1 { println!("OWN kinds {kind}/{} new {} own {}", r_kind(trial / 3), w.1, own.1); only.0 += 1; only.2 = only.2.max(f64::from(own.1) / f64::from(w.1.max(1))) }
        if w.2 && !own.2 { only.1 += 1 }
    }
    println!("old/new: {n} runs; first bound worse {first_worse} (rel {worst:e}) better {first_better}; cuts worse {cuts_worse} (by {wc}) better {cuts_better}; lost {lost}; uncertified now {uncert}; WITHOUT the old range: more cuts {} (x{:.1}), lost {}, fewer {fewer}", only.0, only.2, only.1);
}

#[test]
fn pr_table() {
    for (what, c, out) in [
        ("60 spans 1mm", many_spans(60, 1e-3), 1.0),
        ("60 spans 1mm", many_spans(60, 1e-3), 100.0),
        ("60 spans 1mm", many_spans(60, 1e-3), 1e4),
        ("400 spans .7", many_spans(400, 0.7), 100.0),
        ("400 spans .7", many_spans(400, 0.7), 1e4),
        ("1 span", wave(0.0), 1e4),
        ("5 spans", knotted(), 1e4),
        ("ellipse", Curve3::ellipse(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), geom_core::Size::fixture(1.4), geom_core::Size::fixture(1.0), Vec3::new(1.0, 0.0, 0.0)).unwrap(), 1e4),
        ("ellipse", Curve3::ellipse(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), geom_core::Size::fixture(1.4), geom_core::Size::fixture(1.0), Vec3::new(1.0, 0.0, 0.0)).unwrap(), 100.0),
        ("1 span", wave(0.0), 100.0),
        ("5 spans", knotted(), 100.0),
    ] {
        let there = lifted(&shifted(&c, Vec3::new(out, -out, out)));
        let step = 1.1e-8 / c.deriv(0.45).norm();
        for mode in [0, 13] {
            in_mode(mode, || {
                let mut run = NearRun::of(
                    RunFrom::Edge(&run_edge(&there, held((0.15, 0.45 - step)))),
                    &[RunPart::Edge(&run_edge(&there, held((0.45, 0.75))))],
                ).unwrap();
                while run.cuts() < 300 && key_lo(run.low()) < 1.02e-8 && run.step() {}
                println!("{what} out {out:e} mode {mode}: low {:e} in {} cuts", key_lo(run.low()), run.cuts());
            });
        }
    }
}

#[test]
fn pr_time() {
    if std::env::var("NR_TIME").is_err() { return }
    let o = Point3::new(0.0, 0.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let line = |y: f64| Curve3::line(Point3::new(0.0, y, 0.0), UnitVec3::chord(Vec3::new(1.0, 0.1, 0.0)).0);
    let circle = |r: f64| Curve3::circle(o, z, geom_core::Size::fixture(r), x);
    let ell = |s: f64| Curve3::ellipse(o, z, geom_core::Size::fixture(2.0 * s), geom_core::Size::fixture(s), x).unwrap();
    let sets: Vec<(&str, C, (f64, f64), C, (f64, f64))> = vec![
        ("line/line", line(0.0), (0.0, 1.0), line(0.1), (0.0, 1.0)),
        ("circle/circle", circle(1.0), (0.0, 3.0), circle(1.01), (1.0, 4.0)),
        ("ellipse/ellipse", ell(1.0), (0.0, 3.0), ell(1.05), (1.0, 4.0)),
        ("spline5/spline5", knotted(), (0.0, 1.0), shifted(&knotted(), z * 0.05), (0.0, 1.0)),
        ("spline400", many_spans(400, 0.7), (0.0, 0.4), shifted(&many_spans(400, 0.7), z * 0.05), (0.0, 0.4)),
    ];
    for (what, a, s, b, t) in sets {
        let (a, b) = (lifted(&a), lifted(&b));
        let once = |mode: u32| in_mode(mode, || {
            let at = std::time::Instant::now();
            let mut cuts = 0;
            for _ in 0..5 {
                let mut run = NearRun::of(RunFrom::Edge(&run_edge(&a, held(s))), &[RunPart::Edge(&run_edge(&b, held(t)))]).unwrap();
                while run.cuts() < 40 && run.step() {}
                cuts = run.cuts();
            }
            (at.elapsed().as_secs_f64() * 2e5, cuts)
        });
        let mut v = vec![Vec::new(); 14];
        let mut cuts = [0; 14];
        for _ in 0..15 {
            for m in [1u32, 0, 13] { let (e, c) = once(m); v[m as usize].push(e); cuts[m as usize] = c; }
        }
        for x in &mut v { x.sort_by(f64::total_cmp) }
        println!("{what}: old {:.1} us ({} cuts), new {:.1} us ({} cuts), ratio {:.3}, rate unasked {:.3}", v[1][7], cuts[1], v[0][7], cuts[0], v[0][7] / v[1][7], v[13][7] / v[1][7]);
    }
}

#[test]
fn pr_past() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let spiric = Curve3::spiric(o, z, x, geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()), 0.3, geom_core::Band::linear(geom_core::Tol::witness()).unwrap()).unwrap();
    let ell = Curve3::ellipse(o, z, geom_core::Size::fixture(2.0), geom_core::Size::fixture(1.0), x).unwrap();
    for (what, c) in [("spline 5", knotted()), ("spline 60", many_spans(60, 1.0)), ("ellipse", ell), ("spiric", spiric)] {
        for k in 1..=5 {
            let t = (0.45, 0.45 + 0.4 * 0.25_f64.powi(k));
            let (p, q) = (c.eval(t.0), c.eval(t.1));
            let long = (q - p).norm();
            let cover = c.cover_over(ParamWindow::new(t.0, t.1)).unwrap();
            let far = |s| cover.range_about(&Around::Point(s)).1 - long;
            println!("PAST {what} long {long:.3e} past q {:.3e} past p {:.3e} over long^3 {:.3e}", far(p), far(q), far(p) / long.powi(3));
        }
    }
}
