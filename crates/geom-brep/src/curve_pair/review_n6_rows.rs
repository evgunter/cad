//! Review probes of the spans-apart stage. Not for merge.
#![allow(clippy::all, clippy::pedantic, missing_docs, unused)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use super::meet_rows::{circle, line, u_for};
use super::pose::{EdgePairPose, some_apart_bound};
use super::{MeetFault, Meetings, Span, meet, pose};
use geom::{Circle, Conic, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use geom_core::test_support::RawEnds;
use std::fmt::Write as _;
use test_utils::fuzz::Rng;

type Side = (Curve3<f64>, (f64, f64));

fn n(name: &str, d: u64) -> u64 { std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }
fn sph(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.));
        let l = v.norm();
        if l > 0.1 && l < 1.0 { return v * (1.0 / l); }
    }
}
/// A span through `p`, tangent `t`, plane normal `m`, my own spelling.
fn side(r: &mut Rng, kind: usize, p: Point3<f64>, t: Vec3<f64>, m: Vec3<f64>, big: f64) -> Side {
    let reach = |r: &mut Rng, most: f64| match r.below(6) {
        0 | 1 => 0.0,
        2 => r.log_uniform(1e-9, 1e-3),
        _ => r.range(0.0, most),
    };
    if kind == 0 {
        let len = r.log_uniform(1e-3, 50.0);
        let far = if r.below(3) == 0 { r.range(-1., 1.) * big } else { r.range(-5., 5.) };
        let l = Curve3::line(p - t * far, geom::stated_direction(t));
        let (x, y) = (reach(r, len), reach(r, len));
        let (x, y) = if x + y < 1e-7 { (x, y + len) } else { (x, y) };
        return (l, (far - x, far + y));
    }
    let a = r.log_uniform(1e-3, big);
    let b = if kind == 1 { a } else { let e = r.log_uniform(1e-4, 1.0); if r.below(2) == 0 { a * e } else { a / e.max(1e-3) } };
    let th = match r.below(5) { 0 => r.below(8) as f64 * PI / 4.0, _ => r.range(-7.0, 7.0) };
    let (s, c) = th.sin_cos();
    let v = m.cross(t);
    let (tx, ty) = (-a * s, b * c);
    let l = tx.hypot(ty);
    let (tx, ty) = (tx / l, ty / l);
    // u*tx + w*ty = t with (u,w,m) right handed
    let u = t * tx - v * ty;
    let w = t * ty + v * tx;
    let held = kind == 2 && r.below(3) == 0;
    let centre = p - u * (a * c) - w * (b * s);
    let carrier = if kind == 1 {
        Curve3::Circle(Circle::new(Frame::new(centre, m, u), Size::fixture(a)))
    } else if held {
        // anchor at theta 0: vertex
        let sgn = 1.0;
        Curve3::Ellipse(Ellipse::anchored(centre + u * (a * sgn), m, u, Size::fixture(a), Size::fixture(b)))
    } else {
        Curve3::Ellipse(Ellipse::new(Frame::new(centre, m, u), Size::fixture(a), Size::fixture(b)))
    };
    let span = match r.below(8) {
        0 => { let k = r.range(0.0, TAU); (th - k, th - k + TAU) }
        1 => { let e = r.log_uniform(1e-9, 1e-2); let k = r.range(0.0, TAU - e); (th - k, th - k + TAU - e) }
        _ => {
            let (x, y) = (reach(r, PI * 0.98), reach(r, PI * 0.98));
            if (x + y) * a.max(b) < 1e-6 { (th, th + 1.0) } else { (th - x, th + y) }
        }
    };
    (carrier, span)
}
fn terms(s: &Side) -> f64 { s.0.conic().map_or(s.1.0.abs() + s.1.1.abs(), |k| k.speed_hi()) }
fn up(s: &Side) -> (Curve3<Interval>, (Interval, Interval)) {
    let i = <Interval as Real>::from_f64;
    (s.0.fixture_at(Stated(i)), (i(s.1.0), i(s.1.1)))
}
fn bounds<T: StoresFoot>(a: (&Curve3<T>, (T, T)), b: (&Curve3<T>, (T, T)), band: Band) -> Vec<T> {
    let ax = |c: &Curve3<T>| c.conic().map(Conic::axis);
    let (na, nb) = (ax(a.0), ax(b.0));
    let mut out = vec![];
    some_apart_bound((&Span::new(a.0, a.1), na.or(nb).unwrap()), (&Span::new(b.0, b.1), nb.or(na).unwrap()), band, |g| { out.push(g); false });
    out
}
fn cls<T: StoresFoot>(a: (&Curve3<T>, (T, T)), b: (&Curve3<T>, (T, T)), band: Band) -> String {
    match meet(&Span::new(a.0, a.1), &Span::new(b.0, b.1), band) {
        Ok(m) => format!("ok {} {:?}", m.points.len(), m.shared.map(|_| ())),
        Err(r) => "refused".to_string(),
    }
}
const KINDS: [(usize, usize); 9] = [(0, 1), (0, 2), (1, 1), (1, 1), (1, 2), (2, 2), (1, 0), (2, 1), (2, 0)];

/// A pair with two known points `d` apart.
fn pair(r: &mut Rng, d: f64, big: f64) -> (Side, Side) {
    let k = KINDS[r.below(KINDS.len())];
    let off = [0.0, 5.0, 900.0][r.below(3)];
    let p = Point3::new(r.range(-1., 1.) * off, r.range(-1., 1.) * off, r.range(-1., 1.) * off);
    let t = sph(r);
    let m = t.cross(sph(r)).normalize();
    let a = side(r, k.0, p, t, m, big);
    let tilt = r.log_uniform(1e-12, 1.0);
    let (t2, m2) = match r.below(4) {
        0 => { let t2 = sph(r); (t2, t2.cross(sph(r)).normalize()) }
        1 => (t, m),
        2 => { let m2 = (m + m.cross(t) * tilt).normalize(); (t, m2) }
        _ => { let t2 = (t + m.cross(t) * tilt).normalize(); (t2, t2.cross(m.cross(t2)).normalize() * -1.0) }
    };
    let t2 = if r.below(2) == 0 { t2 } else { t2 * -1.0 };
    let along = match r.below(4) { 0 => sph(r), 1 => m, _ => m.cross(t) };
    let q = p + along * d;
    let b = if r.below(6) == 0 && k.0 == k.1 && k.0 > 0 {
        // nearly the same carrier, moved by d
        let c = a.0.conic().unwrap();
        let f = c.frame();
        let cc = f.origin() + along * d;
        let (x, y) = c.semi_axes();
        let nc = if k.0 == 1 { Curve3::Circle(Circle::new(Frame::new(cc, f.axis(), f.u_ref()), Size::fixture(x))) }
                 else { Curve3::Ellipse(Ellipse::new(Frame::new(cc, f.axis(), f.u_ref()), Size::fixture(x), Size::fixture(y))) };
        let th = a.1.0;
        let len = r.range(0.01, 3.0);
        if r.below(2) == 0 { (nc, (th, th + len)) } else { (nc, (th - len, th)) }
    } else { side(r, k.1, q, t2, m2, big) };
    (a, b)
}
fn show(s: &Side) -> String { format!("{s:?}") }

/// Claims 1 and 2 at three bands and both scalars.
#[test]
fn n6_search() {
    let count = n("N6", 2000);
    let mut r = Rng::from_seed(n("N6SEED", 77));
    let (mut tested, mut answered_none, mut stagebad, mut near) = (0u64, 0u64, 0u64, 0u64);
    let mut by = std::collections::BTreeMap::<String, u64>::new();
    for i in 0..count {
        let eps = [1e-6, 1e-9, 1e-12][(i % 3) as usize];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let big = [1e3, 1e3, 30.0][(i % 3) as usize] * if i % 7 == 0 { 100.0 } else { 1.0 };
        let d = eps * [0.0, 0.0, 0.5, 0.9, 2.0, 5.0, 9.0][r.below(7)];
        let (a, b) = pair(&mut r, d, big);
        let place = 3e-16 * (terms(&a) + terms(&b) + 900.0);
        if place > 0.8 * eps { *by.entry("skipped placement".into()).or_default() += 1; continue; }
        if !(terms(&a).is_finite() && terms(&b).is_finite()) { continue; }
        tested += 1;
        let e = band.escalate();
        let (ai, bi) = (up(&a), up(&b));
        let bf = bounds((&a.0, a.1), (&b.0, b.1), band);
        let bi_ = bounds((&ai.0, ai.1), (&bi.0, bi.1), band);
        for g in bf.iter().copied().chain(bi_.iter().map(|x| RawEnds::lo(*x))) {
            if g.is_nan() { continue; }
            if g > 0.5 * d && d > 0.0 { near += 1; }
            if g > d + place { stagebad += 1; if stagebad < 6 { println!("BOUND {g:e} d {d:e} place {place:e} {} {}", show(&a), show(&b)); } }
        }
        let c = [cls((&a.0, a.1), (&b.0, b.1), band), cls((&b.0, b.1), (&a.0, a.1), band),
                 cls((&ai.0, ai.1), (&bi.0, bi.1), band), cls((&bi.0, bi.1), (&ai.0, ai.1), band)];
        for (j, c) in c.iter().enumerate() {
            let lane = if j < 2 { "f64" } else { "Interval" };
            *by.entry(format!("{lane} d/eps={} {c}", (d / eps * 10.0).round() / 10.0)).or_default() += 1;
            if c == "ok 0 None" && d < 1.0 * eps - place {
                answered_none += 1;
                if answered_none < 6 { println!("MEET none, d {d:e} eps {eps:e} way {j}: {} {}", show(&a), show(&b)); }
            }
        }
        if (c[0] != c[1]) || (c[2] != c[3]) { *by.entry("ORDER differs".into()).or_default() += 1; }
        if c[0] != c[1] && c[0] != "refused" && c[1] != "refused" { println!("ORDER {:?}: {} {}", c, show(&a), show(&b)); }
        if c[0] != c[2] && c[0] != "refused" && c[2] != "refused" { println!("LANE {:?} d {d:e} eps {eps:e}: {} {}", c, show(&a), show(&b)); }
    }
    println!("tested {tested} none-with-meeting {answered_none} bound violations {stagebad} near bounds {near}\n{by:#?}");
    assert!(stagebad == 0 && answered_none == 0);
}

/// Claims 4, 5, 6: random pairs near touching or apart, the stage on and off.
#[test]
fn n6_on_off() {
    let count = n("N6", 2000);
    let mut r = Rng::from_seed(n("N6SEED", 78));
    let mut by = std::collections::BTreeMap::<String, u64>::new();
    for i in 0..count {
        let eps = 1e-9;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let d = eps * [0.0, 0.7, 1.5, 5.5, 9.5, 20.0][r.below(6)];
        let (mut a, mut b) = pair(&mut r, d, 100.0);
        // Move the spans off the known point, half the time each.
        for s in [&mut a, &mut b] {
            if r.below(3) > 0 {
                let k = if s.0.conic().is_some() { r.range(0.0, TAU) } else { r.range(-3.0, 3.0) };
                s.1 = (s.1.0 + k, s.1.1 + k);
            }
        }
        let run = |off: bool, swap: bool, iv: bool| {
            pose::STAGE_OFF.with(|c| c.set(off));
            let br = Bracket::open();
            let c = if iv { let (x, y) = (up(&a), up(&b)); if swap { cls((&y.0, y.1), (&x.0, x.1), band) } else { cls((&x.0, x.1), (&y.0, y.1), band) } }
                    else if swap { cls((&b.0, b.1), (&a.0, a.1), band) } else { cls((&a.0, a.1), (&b.0, b.1), band) };
            let log = br.finish();
            pose::STAGE_OFF.with(|c| c.set(false));
            (c, log)
        };
        for iv in [false, true] {
            let (on, lon) = run(false, false, iv);
            let (off, loff) = run(true, false, iv);
            let (sw, _) = run(false, true, iv);
            *by.entry(format!("iv={iv} off [{off}] -> on [{on}]")).or_default() += 1;
            if sw != on { *by.entry(format!("iv={iv} order [{on}] vs [{sw}]")).or_default() += 1; }
            let clear = lon.verdicts.iter().filter(|v| v.predicate == EdgePairPose::SpanClear.erased()).count();
            let esc = lon.escalations.iter().filter(|v| v.predicate() == EdgePairPose::SpanClear.erased()).count();
            assert_eq!(esc, 0);
            let tally = |l: &geom_core::k_stats::Recorded| {
                let mut t = std::collections::BTreeMap::<String, i64>::new();
                for v in &l.verdicts { *t.entry(format!("{:?}", v.predicate)).or_default() += 1; }
                for v in &l.escalations { *t.entry(format!("ESC {:?}", v.predicate())).or_default() += 1; }
                t
            };
            if clear == 0 {
                let (x, mut y) = (tally(&lon), tally(&loff));
                for (k, c) in x { let extra = c - y.remove(&k).unwrap_or(0); if extra != 0 { *by.entry(format!("iv={iv} EXTRA LEFT BY AN UNANSWERING STAGE {k}: pairs")).or_default() += 1; *by.entry(format!("iv={iv} EXTRA {k}: readings")).or_default() += extra as u64; } }
                assert!(y.values().all(|v| *v == 0));
                let same = lon.verdicts.len() == loff.verdicts.len() && lon.escalations.len() == loff.escalations.len()
                  && lon.verdicts.iter().zip(&loff.verdicts).all(|(x, y)| x.predicate == y.predicate && x.sign == y.sign);
                *by.entry(format!("iv={iv} not answered, log same={same}")).or_default() += 1;
            } else {
                assert_eq!(clear, 1);
                let oc = lon.verdicts.iter().any(|v| v.predicate == EdgePairPose::OneCurve.erased()) || lon.escalations.iter().any(|v| v.predicate() == EdgePairPose::OneCurve.erased());
                *by.entry(format!("iv={iv} answered once, OneCurve on log={oc}, off refused on OneCurve={}", loff.escalations.iter().any(|v| v.predicate() == EdgePairPose::OneCurve.erased()))).or_default() += 1;
            }
            if off != "refused" && off != on { println!("CHANGED iv={iv} {off} -> {on}: {} {}", show(&a), show(&b)); }
        }
    }
    println!("{by:#?}");
}

/// Claims 5 and 7: spans of ONE stored circle, apart, by radius and band.
#[test]
fn n6_one_circle() {
    let q = |x: f64| 2f64.powi(x as i32);
    for eps in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let mut last = String::new();
        for k in 0..400 {
            let rad = 10f64.powf(k as f64 * 0.025 - 1.0);
            let ax = Vec3::new(0.3, -0.5, 0.8).normalize();
            let c = Curve3::Circle(Circle::new(Frame::new(Point3::new(1.0, 2.0, 3.0), ax, u_for(ax)), Size::fixture(rad)));
            for (what, sb) in [("apart", (3.0, 4.0)), ("overlap", (0.5, 1.5))] {
                let (a, b): (Side, Side) = ((c.clone(), (0.0, 1.0)), (c.clone(), sb));
                let (ai, bi) = (up(&a), up(&b));
                let f = cls((&a.0, a.1), (&b.0, b.1), band);
                let i = cls((&ai.0, ai.1), (&bi.0, bi.1), band);
                pose::STAGE_OFF.with(|c| c.set(true));
                let f0 = cls((&a.0, a.1), (&b.0, b.1), band);
                let i0 = cls((&ai.0, ai.1), (&bi.0, bi.1), band);
                pose::STAGE_OFF.with(|c| c.set(false));
                if what == "apart" {
                    let s = format!("f64 [{f}] Interval [{i}]   stage off: f64 [{f0}] Interval [{i0}]");
                    if s != last { println!("eps {eps:e} r {rad:.3e} {what}: {s}"); last = s; }
                }
            }
        }
    }
}

/// Claim 3's population, printed for an exact oracle.
#[test]
fn n6_dump() {
    let count = n("N6", 2000);
    let mut r = Rng::from_seed(n("N6SEED", 79));
    let band = Band::new(1e-6, 1e-5).unwrap();
    let mut out = String::new();
    for _ in 0..count {
        let big = r.log_uniform(1.0, 1e9);
        let d = r.log_uniform(1e-5, 1e-2);
        let (a, b) = pair(&mut r, d, big);
        // The best raw bound, its charge put back.
        let charge = geom_core::rounding_charge(terms(&a) + terms(&b));
        let g = bounds((&a.0, a.1), (&b.0, b.1), band);
        let Some((w, best)) = g.iter().copied().enumerate().filter(|x| !x.1.is_nan()).max_by(|x, y| x.1.total_cmp(&y.1)) else { continue };
        if best <= 0.0 { continue; }
        for s in [&a, &b] {
            match &s.0 {
                Curve3::Line(l) => { let (o, v) = (l.origin, l.dir.get()); write!(out, "L {:?} {:?} {:?} {:?} {:?} {:?} ", o.x, o.y, o.z, v.x, v.y, v.z); }
                c => {
                    let k = c.conic().unwrap();
                    let f = match c { Curve3::Circle(c) => c.frame().clone(), _ => k.frame().clone() };
                    let held = matches!(c, Curve3::Ellipse(_)) && (c.eval(0.0) - k.point_at(0.0)).norm() > 1.0;
                    if held { panic!() }
                    let (o, x, u) = (f.origin(), f.axis(), f.u_ref());
                    let (p, q) = k.semi_axes();
                    write!(out, "C {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} ", o.x, o.y, o.z, x.x, x.y, x.z, u.x, u.y, u.z, p, q);
                }
            }
            write!(out, "{:?} {:?} ", s.1.0, s.1.1);
        }
        writeln!(out, "| {w} {:?} {:?} {:?}", best + charge, charge, d);
    }
    std::fs::write(std::env::var("N6OUT").unwrap_or("/tmp/n6.txt".into()), out).unwrap();
}

/// Claim 8: line-line answers and logs, a digest to compare with main's.
#[test]
fn n6_line_line_digest() {
    use std::hash::{Hash, Hasher};
    let mut r = Rng::from_seed(80);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut by = std::collections::BTreeMap::<String, u64>::new();
    for i in 0..n("N6", 20000) {
        let eps = [1e-6, 1e-9, 1e-12][(i % 3) as usize];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let p = Point3::new(r.range(-9., 9.), r.range(-9., 9.), r.range(-9., 9.));
        let t = sph(&mut r);
        let tilt = r.log_uniform(1e-13, 1.0);
        let side_ = t.cross(sph(&mut r)).normalize();
        let t2 = if r.below(5) == 0 { t } else { (t + side_ * tilt).normalize() };
        let off = eps * r.log_uniform(1e-2, 1e4) * if r.below(4) == 0 { 0.0 } else { 1.0 };
        let q = p + side_.cross(t) * off + t * r.range(-2., 2.);
        let (a, b) = (Curve3::line(p, geom::stated_direction(t)), Curve3::line(q, geom::stated_direction(t2)));
        let (sa, sb) = ((-r.log_uniform(1e-3, 3.), r.log_uniform(1e-3, 3.)), (-r.log_uniform(1e-3, 3.), r.log_uniform(1e-3, 3.)));
        let br = Bracket::open();
        let m = format!("{:?}", meet(&Span::new(&a, sa), &Span::new(&b, sb), band));
        let log = br.finish();
        m.hash(&mut h);
        for v in &log.verdicts { format!("{:?} {:?}", v.predicate, v.sign).hash(&mut h); }
        for v in &log.escalations { format!("{:?}", v.source).hash(&mut h); }
        *by.entry(cls((&a, sa), (&b, sb), band)).or_default() += 1;
    }
    println!("DIGEST {:x} {by:?}", h.finish());
}
