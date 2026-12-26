//! Review probe: a line and an arc whose stored vertex is on the line and off the arc's circle
//! by less than the zero, as `Consistency::Decide` accepts.
use super::*;

/// Where the line from `v` along the unit `u` crosses the circle: both roots.
fn roots(v: (f64, f64), u: (f64, f64), c: (f64, f64), r: f64) -> Option<[f64; 2]> {
    let w = (c.0 - v.0, c.1 - v.1);
    let b = w.0 * u.0 + w.1 * u.1;
    let far = w.0.hypot(w.1);
    let k = (far - r) * (far + r);
    let root = b * b - k;
    (root > 0.0).then(|| {
        let big = b + b.signum() * root.sqrt();
        [k / big, big]
    })
}

#[test]
fn a_vertex_off_its_arc() {
    let eps = band().zero();
    let mut rng = fuzz::Rng::from_seed(std::env::var("SEED").map_or(7, |s| s.parse().unwrap()));
    let pt = |(x, y): (f64, f64)| Point2::new(x, y);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut far: BTreeMap<&str, (f64, String)> = BTreeMap::new();
    for k in 0..40_000 {
        let r = rng.log_uniform(0.01, 1e3);
        let host_is_line = k % 2 == 0;
        let _ = k;
        let v = (0.0, 0.0);
        // The circle is off `v` by `d`, its tangent there along x, bent up.
        let d = (if rng.unit() < 0.5 { -1.0 } else { 1.0 }) * rng.log_uniform(1e-2, 0.95) * eps;
        let c = (0.0, r + d);
        let long = rng.log_uniform(1e-2, 1.0).min(2.0 * r);
        // The arc from the vertex on toward +x, or up to it from there.
        let there = (r * (long / r).sin(), c.1 - r * (long / r).cos());
        let turn = (if rng.unit() < 0.5 { -1.0 } else { 1.0 }) * rng.log_uniform(1e-3, 1e4) * (2.0 * eps / r).sqrt();
        let len = rng.log_uniform(1e-2, 1.0);
        let u = (turn.cos(), turn.sin());
        let far_end = (len * u.0, len * u.1);
        let arc = |a, b, sweep| {
            build_seg::<f64>(pt(a), pt(b), Segment::Arc(Arc2 { centre: pt(c), radius: r, sweep }), Consistency::Decide, band()).ok()
        };
        let line = |a, b| build_seg::<f64>(pt(a), pt(b), Segment::Line, Consistency::Decide, band()).ok();
        let (p, q) = if host_is_line {
            (line(far_end, v), arc(v, there, long / r))
        } else {
            (arc(there, v, -long / r), line(v, far_end))
        };
        let (Some(p), Some(q)) = (p, q) else { *tally.entry("not built".into()).or_default() += 1; continue };
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band()).unwrap();
        let vertex = (SpanEnd::Stop, SpanEnd::Start);
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let met = InOnePlane::in_sketch(one, two).sharing(&[vertex], band()).meet(band());
        let excused = met.as_ref().is_ok_and(|m| !m.shares_a_run() && m.joined.is_empty() && m.points.len() == 1);
        // A third segment, so that the two share one vertex and not two.
        let third = line((5.0, 5.0), (6.0, 5.0)).unwrap();
        let seg = crate::validate::judge_pair(&[vec![p, q, third]], (0, 0), (0, 1), band());
        // Inside both, by its angle on the arc, and more than a zero deep past it.
        let on = |x: f64| {
            let (x, y) = (x * u.0, x * u.1);
            let at = x.atan2(c.1 - y);
            0.0 < at && at < 0.99 * long / r
        };
        let height = |x: f64| {
            let w = (x * u.0 - c.0, x * u.1 - c.1);
            w.0.hypot(w.1) - r
        };
        let past = |x: f64| (1..=40).map(|k| height(x + (len - x) * f64::from(k) / 40.0).abs()).fold(0.0, f64::max);
        let crosses = roots(v, u, c, r)
            .map(|x| x.into_iter().filter(|&x| x > 20.0 * eps && x < 0.99 * len && on(x) && past(x) > 10.0 * eps).fold(0.0, f64::max))
            .unwrap_or(0.0);
        let what = if crosses > 0.0 { "crosses away" } else { "does not" };
        let how = match &met { Err(_) => "refuses", Ok(_) if excused => "excuses", Ok(_) => "names more" };
        *tally.entry(format!("{what}: the instance {how}, seg {}", if seg.is_ok() { "excuses" } else { "refuses" })).or_default() += 1;
        if excused && crosses > 0.0 {
            let key = if seg.is_ok() { "seg excuses too" } else { "seg refuses" };
            let told = format!("r {r:e} d {:.3}eps turn {turn:e} long {long:e} len {len:e} line first {host_is_line}: crosses {crosses:e} m off; seg {:?}", d / eps, seg.err().map(|e| format!("{e:?}").chars().take(160).collect::<String>()));
            let at = far.entry(key).or_insert((0.0, String::new()));
            if crosses > at.0 { *at = (crosses, told); }
        }
    }
    println!("{tally:#?}\n{far:#?}");
}

/// The same in whole loops: a line, an arc off its first vertex, and a line back. What the
/// loop's validation says today, and whether the instance excuses the vertex.
#[test]
fn whole_loops() {
    let eps = band().zero();
    let tol = Tol::witness();
    let (mut rng, mut tally) = (fuzz::Rng::from_seed(3), BTreeMap::<String, usize>::new());
    let mut worst: BTreeMap<String, (f64, String)> = BTreeMap::new();
    for _ in 0..20_000 {
        let r = rng.log_uniform(0.05, 10.0);
        let sign = |rng: &mut fuzz::Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let d = sign(&mut rng) * rng.log_uniform(1e-2, 0.95) * eps;
        let c = Point2::new(0.0, r + d);
        let sweep = rng.range(0.1, 1.5);
        let there = Point2::new(r * sweep.sin(), c.y - r * sweep.cos());
        let turn = sign(&mut rng) * rng.log_uniform(1e-2, 1e3) * (2.0 * eps / r).sqrt();
        let len = r * rng.range(0.05, 0.5);
        let a = Point2::new(len * turn.cos(), len * turn.sin());
        let v = Point2::new(0.0, 0.0);
        let arc = Segment::Arc(Arc2 { centre: c, radius: r, sweep });
        let raw = <crate::ProfileLoop<f64> as crate::RawLoop<f64>>::new([(a, Segment::Line), (v, arc), (there, Segment::Line)]);
        let whole = crate::Profile::new(crate::SketchPlane::xy(), vec![raw]).validate(tol);
        let build = |a, b, s| build_seg::<f64>(a, b, s, Consistency::Decide, band()).ok();
        let (Some(p), Some(q), Some(third)) = (build(a, v, Segment::Line), build(v, there, arc), build(there, a, Segment::Line)) else { continue };
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band()).unwrap();
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let met = InOnePlane::in_sketch(one, two).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band()).meet(band());
        let excused = met.as_ref().is_ok_and(|m| !m.shares_a_run() && m.joined.is_empty() && m.points.len() == 1);
        let seg = crate::validate::judge_pair(&[vec![p, q, third]], (0, 0), (0, 1), band());
        let x = roots((0.0, 0.0), (turn.cos(), turn.sin()), (0.0, r + d), r).map_or(0.0, |x| x.into_iter().filter(|&x| x > 20.0 * eps && x < 0.99 * len && x * turn.cos() < 0.99 * there.x).fold(0.0, f64::max));
        let what = format!("{}, the instance {}, seg's pair {}, the loop {}",
            if x > 0.0 { "crosses" } else { "does not" }, if excused { "excuses" } else { "does not" },
            if seg.is_ok() { "clear" } else { "refused" },
            match &whole { Ok(_) => "validates".into(), Err(e) => format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>() });
        *tally.entry(what.clone()).or_default() += 1;
        let at = worst.entry(what).or_insert((0.0, String::new()));
        if x > at.0 { *at = (x, format!("a {a:?} v 0,0 there {there:?} r {r:?} c.y {:?} sweep {sweep:?}: d {:.3}eps, {x:e} m off; {:?}", c.y, d / eps, whole.err().map(|e| format!("{e:?}").chars().take(230).collect::<String>()))); }
    }
    for (what, n) in &tally { println!("{n:6} {what}\n        worst {:?}", worst[what]); }
}

/// **One loop, at ε 1e-9.** Its first vertex is `0.8ε` off the arc's circle. The first line passes
/// from one side of the circle to the other `8e-6` m from that vertex: at its start it is
/// `1e-4` m outside, at the vertex `0.8ε` inside (exact arithmetic in `review/exact.py`).
#[test]
fn one_loop() {
    if band().zero() != 1e-9 { return; }
    let (a, v) = (Point2::new(1.0, -1e-4), Point2::new(0.0, 0.0));
    let c = Point2::new(0.0, 10.0 - 0.8e-9);
    let sweep = 0.5f64;
    let there = Point2::new(10.0 * sweep.sin(), c.y - 10.0 * sweep.cos());
    let arc = Segment::Arc(Arc2 { centre: c, radius: 10.0, sweep });
    let raw = <crate::ProfileLoop<f64> as crate::RawLoop<f64>>::new([(a, Segment::Line), (v, arc), (there, Segment::Line)]);
    let whole = crate::Profile::new(crate::SketchPlane::xy(), vec![raw]).validate(Tol::witness());
    println!("validation today: {:?}", whole.map(|_| ()));
    let build = |a, b, s| build_seg::<f64>(a, b, s, Consistency::Decide, band()).ok().unwrap();
    let (p, q) = (build(a, v, Segment::Line), build(v, there, arc));
    for vertices in [vec![SharedEnds::EndToStart], vec![]] {
        let read = PairAsRead::of(&p, &q, &vertices, band()).unwrap();
        println!("seg, sharing {vertices:?}: {:?}", read.read);
        println!("the differential, sharing {vertices:?}: {:?}", judge_pair(&read, band()));
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let ends: &[_] = if vertices.is_empty() { &[] } else { &[(SpanEnd::Stop, SpanEnd::Start)] };
        let met = InOnePlane::in_sketch(one, two).sharing(ends, band()).meet(band()).unwrap();
        println!("the instance: points {:?}\n   joined {:?}", met.points, met.joined);
    }
}

/// What the instance and `seg` each say of one joint: `(excused, why not, seg excuses)`.
fn asked(host: Shape, leg: Shape, by: (f64, f64)) -> Option<(bool, &'static str, bool)> {
    let pt = |(x, y): (f64, f64)| Point2::new(x + by.0, y + by.1);
    let make = |s: Shape, a, b| {
        let segment = match s {
            Shape::Line { .. } => Segment::Line,
            Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 { centre: pt(c), radius: r, sweep }),
        };
        build_seg::<f64>(pt(a), pt(b), segment, Consistency::Decide, band()).ok()
    };
    let ([a, v], [_, b]) = (host.ends(), leg.ends());
    let (p, q, third) = (make(host, a, v)?, make(leg, v, b)?, make(host, a, v)?);
    let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band())?;
    let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
    let met = InOnePlane::in_sketch(one, two).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band()).meet(band());
    let seg = crate::validate::judge_pair(&[vec![p, q, third]], (0, 0), (0, 1), band()).is_ok();
    Some(match met {
        Err(_) => (false, "refuses", seg),
        Ok(m) if m.shares_a_run() => (false, "run", seg),
        Ok(m) if !m.joined.is_empty() => (false, "names more", seg),
        Ok(m) if m.points.len() > 1 => (false, "two meetings", seg),
        Ok(_) => (true, "", seg),
    })
}

/// Cusps drawn on two circles that touch at the vertex, moved off from the origin.
#[test]
fn cusps_far_off() {
    for off in [0.0, 10.0, 100.0, 1000.0] {
        let mut rng = fuzz::Rng::from_seed(5);
        let mut tally = BTreeMap::<String, usize>::new();
        for _ in 0..4000 {
            let r = rng.log_uniform(0.1, 10.0);
            let bend = 1.0 / r + if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.log_uniform(1e-4, 3.0);
            if bend < 0.02 { continue; }
            let (s, by) = (1.0 / bend, (off * rng.range(-1.0, 1.0), off * rng.range(-1.0, 1.0)));
            let t = rng.range(-3.0, 3.0);
            let v = (r * f64::cos(t), r * f64::sin(t));
            let host = Shape::Arc { c: (0.0, 0.0), r, start: t - 1.0, sweep: 1.0 };
            let c = (v.0 - s * f64::cos(t), v.1 - s * f64::sin(t));
            let leg = Shape::Arc { c, r: s, start: t, sweep: -rng.log_uniform(0.1, 1.0) };
            let Some((excused, why, seg)) = asked(host, leg, by) else { continue };
            *tally.entry(format!("instance {}, seg {}", if excused { "excuses" } else { why }, if seg { "excuses" } else { "refuses" })).or_default() += 1;
        }
        println!("{off} m off: {tally:?}");
    }
}

/// The table of `a-meeting-does-not-say-how-far-its-stretch-runs`, by this reviewer's measure.
#[test]
fn slivers() {
    let t = Tol::witness().get();
    let mut rng = fuzz::Rng::from_seed(9);
    let mut tally = BTreeMap::<(&str, bool), usize>::new();
    for k in 0..40_000 {
        let (host, leg) = if k % 2 == 0 { let (h, l, _) = joint(&mut rng, t.eps, t.k); (h, l) } else { legs(&mut rng, t.eps) };
        let Some((true, _, seg)) = asked(host, leg, (0.0, 0.0)) else { continue };
        let v = host.ends()[1];
        let on = |w: f64| match leg {
            Shape::Line { a, b } => (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w),
            Shape::Arc { c, r, start, sweep } => (c.0 + r * (start + sweep * w).cos(), c.1 + r * (start + sweep * w).sin()),
        };
        let off = |p: (f64, f64)| match host {
            Shape::Line { a, b } => if (p.1 - a.1) * (p.1 - b.1) <= 0.0 { (a.0 - p.0).abs() } else { (p.0 - v.0).hypot(p.1 - v.1) },
            Shape::Arc { c, r, start, sweep } => {
                let d = (p.0 - c.0, p.1 - c.1);
                if ((d.1.atan2(d.0) - start) * sweep.signum()).rem_euclid(TAU) <= sweep.abs() { (d.0.hypot(d.1) - r).abs() } else { (p.0 - v.0).hypot(p.1 - v.1) }
            }
        };
        let mut run = 0.0;
        for i in 0..=400 {
            let p = on((f64::from(i - 400) * 0.05).exp());
            if off(p) > t.eps { break; }
            run = (p.0 - v.0).hypot(p.1 - v.1);
        }
        *tally.entry((if run > 1e-5 { "over 1e-5 m" } else { "less" }, seg)).or_default() += 1;
    }
    println!("excused by the instance, by run and whether seg excuses (of 40,000 draws): {tally:?}");
}
