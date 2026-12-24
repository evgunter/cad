//! Reviewer's probes of `ConeLine` (child module of `carrier_distance`,
//! mounted by `#[cfg(test)] #[path = ...] mod review_probe;`). Not part of
//! the unit: lifted rows are in the report.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]

use super::*;
use geom::{Curve3, Frame, Surface};
use geom_core::{Interval, Tol, UnitVec3};

pub(super) struct Rng(pub u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.f()).exp()
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }
    fn sign(&mut self) -> f64 {
        if self.next() & 1 == 0 { 1.0 } else { -1.0 }
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn frames() -> [Frame<f64>; 3] {
    let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    [
        Frame::new(Point3::new(3.0, -2.0, 5.0), n, u),
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        Frame::new(Point3::new(1.0e3, -2.0e3, 5.0e2), n, u),
    ]
}

fn cone(frame: Frame<f64>, a: f64) -> Surface<f64> {
    Surface::Cone {
        frame,
        half_angle: geom::HalfAngle::fixture(a),
    }
}

fn elev(s: &Surface<f64>, c: &Curve3<f64>, t: f64) -> f64 {
    crate::implicit_residual(s, c.eval(t))
}

/// (min, max) of the elevation over [lo, hi], by the convexity of each side
/// of the apex's plane, and by samples: the two must agree, or the convexity
/// claim is false (returned as the third member, the worst sample excess).
fn oracle(s: &Surface<f64>, c: &Curve3<f64>, frame: &Frame<f64>, (lo, hi): (f64, f64)) -> (f64, f64, f64) {
    let line = c.as_line().unwrap();
    let h0 = (line.origin - frame.origin()).dot(frame.axis());
    let sg = line.dir.get().dot(frame.axis());
    let tc = -h0 / sg;
    let mut cuts = vec![lo];
    if tc.is_finite() && tc > lo && tc < hi {
        cuts.push(tc);
    }
    cuts.push(hi);
    let (mut mn, mut mx) = (f64::INFINITY, f64::NEG_INFINITY);
    for w in cuts.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        mx = mx.max(elev(s, c, a)).max(elev(s, c, b));
        mn = mn.min(elev(s, c, a)).min(elev(s, c, b));
        for _ in 0..200 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            if elev(s, c, p) < elev(s, c, q) { b = q } else { a = p }
        }
        mn = mn.min(elev(s, c, 0.5 * (a + b)));
    }
    let mut excess = 0.0f64;
    let n = 2000;
    for i in 0..=n {
        let t = lo + (hi - lo) * (i as f64) / (n as f64);
        let e = elev(s, c, t);
        excess = excess.max(e - mx).max(mn - e);
    }
    (mn, mx, excess)
}

/// First parameter past 0, `way` along, where |elevation - at0| passes off.
fn leaves_by(s: &Surface<f64>, c: &Curve3<f64>, way: f64, off: f64, cap: f64) -> f64 {
    let over = |t: f64| elev(s, c, way * t).abs() > off;
    let mut hi = 1e-12;
    while !over(hi) {
        hi *= 2.0;
        if hi > cap {
            return way * cap;
        }
    }
    let mut lo = 0.0;
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if over(mid) { hi = mid } else { lo = mid }
    }
    way * lo
}

#[derive(Clone, Debug)]
struct Case {
    class: &'static str,
    fi: usize,
    a: f64,
    origin: Point3<f64>,
    dir: Vec3<f64>,
    root: f64,
    end: f64,
}

fn make(rng: &mut Rng, eps: f64) -> Case {
    let fs = frames();
    let fi = (rng.next() % 3) as usize;
    let frame = fs[fi];
    let a = rng.pick(&[1e-6, 1e-3, 0.05, 0.2, 0.7, 1.3, 1.5, core::f64::consts::FRAC_PI_2 - 1e-3, core::f64::consts::FRAC_PI_2 - 1e-6, core::f64::consts::FRAC_PI_4]);
    let way = rng.sign();
    let (n, u) = (frame.axis() * way, frame.u_ref());
    let (sin, cos) = a.sin_cos();
    let ruling = n * cos + u * sin;
    let normal = u * cos - n * sin;
    let across = ruling.cross(normal);
    let s = surface_of(fi, a);
    let class = rng.pick(&["beside", "beside", "apex", "steep", "axis", "square", "chordapex", "random"]);
    let depths = [0.0, 0.0, 0.3, -0.3, 0.9, -0.9, 1.1, -1.1, 5.0, -5.0, 11.0, -11.0, 100.0, -100.0];
    let (origin, dir) = match class {
        "beside" => {
            let slant = rng.log(1e-3, 1e3);
            let sl = rng.log(1e-6, 1.0);
            let lean = rng.pick(&[0.0, 0.0, 1e-12, -1e-12, 1e-9, -1e-9, 1e-6, -1e-6, 1e-3, -1e-3]);
            let depth = rng.pick(&depths) * eps;
            (frame.origin() + ruling * slant + normal * depth, across * sl + ruling * (1.0 - sl * sl).sqrt() + normal * lean)
        }
        "apex" => {
            let aside = rng.pick(&[0.0, 0.5, 0.9, 1.1, 5.0, 9.0, 11.0, 30.0]) * eps;
            let off = (across * rng.range(-1.0, 1.0) + normal * rng.range(-1.0, 1.0) + ruling * rng.range(-1.0, 1.0)).normalize() * aside;
            let d = match rng.next() % 4 {
                0 => ruling + normal * rng.pick(&[0.0, 0.02, -0.02, 1e-9]),
                1 => frame.u_ref() + frame.axis() * rng.pick(&[0.0, 0.01, -0.01, 1e-12, 1e-16]),
                2 => frame.axis() + frame.u_ref() * rng.range(0.0, 2.0) * sin / cos.max(1e-9),
                _ => Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)),
            };
            (frame.origin() + off, d)
        }
        "steep" => {
            let slant = rng.log(1e-2, 1e2);
            let lean = rng.pick(&[0.0, 1e-16, -1e-16, 1e-15, -1e-15, 1e-12, -1e-12, 1e-9, -1e-9, 1e-7, -1e-7, 1e-6, -1e-6]);
            let skew = rng.pick(&[0.0, 0.0, 1e-12, 1e-9, 1e-6, 1e-4]);
            let depth = rng.pick(&depths) * eps;
            let aside = rng.pick(&[0.0, 0.0, 1e-9, 1e-6, 1e-4]);
            (frame.origin() + ruling * slant + normal * depth + across * aside, ruling + normal * lean + across * skew)
        }
        "axis" => {
            let off = rng.pick(&[0.0, 0.5 * eps, 5.0 * eps, 1e-3, 1.0]);
            (frame.origin() + frame.u_ref() * off + frame.axis() * rng.range(-1.0, 1.0), frame.axis() + frame.u_ref() * rng.pick(&[0.0, 1e-16, 1e-9, 1e-3]))
        }
        "square" => {
            let h = rng.pick(&[0.0, 0.5 * eps, 5.0 * eps, 30.0 * eps, 1e-3, 1.0, -1.0]);
            let off = rng.pick(&[0.0, 0.5 * eps, 5.0 * eps, 1e-3, 0.5]);
            (frame.origin() + frame.axis() * h + frame.u_ref().cross(frame.axis()) * off, frame.u_ref() + frame.axis() * rng.pick(&[0.0, 0.0, 1e-17, 1e-13, 1e-9]))
        }
        "chordapex" => {
            let h = rng.pick(&[0.5, 2.0, 8.0, 30.0, 1000.0]) * eps * rng.sign();
            (frame.origin() + frame.axis() * h, frame.u_ref() + frame.axis() * rng.pick(&[0.0, 0.01, -0.01, 0.3, -0.3]))
        }
        _ => {
            let p = frame.origin() + ruling * rng.log(1e-3, 10.0);
            (p, Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)))
        }
    };
    let c = Curve3::line(origin, UnitVec3::squared(dir));
    let mut end_of = |rng: &mut Rng| match rng.next() % 4 {
        0 => rng.sign() * rng.log(1e-12, 1e2),
        1 => 0.0,
        2 => leaves_by(&s, &c, rng.sign(), rng.pick(&[0.5, 0.9, 0.99, 1.01, 5.0, 9.9, 10.1, 30.0]) * eps, 200.0),
        _ => rng.sign() * rng.pick(&[0.3, 3.0, 30.0]) * eps,
    };
    let (root, end) = (end_of(rng), end_of(rng));
    Case { class, fi, a, origin, dir, root, end }
}

fn surface_of(fi: usize, a: f64) -> Surface<f64> {
    cone(frames()[fi], a)
}

thread_local! {
    pub(super) static FORCE_SPLIT: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

fn fuzz(seed: u64, n: usize) {
    let (eps, esc) = (band().zero(), band().escalate());
    let mut rng = Rng(seed);
    let mut stats: std::collections::BTreeMap<String, usize> = Default::default();
    let mut bad = Vec::new();
    let mut convex_bad = 0usize;
    let mut diff = Vec::new();
    for i in 0..n {
        let k = make(&mut rng, eps);
        let s = surface_of(k.fi, k.a);
        let frame = frames()[k.fi];
        let c = Curve3::line(k.origin, UnitVec3::squared(k.dir));
        let (lo, hi) = if k.root <= k.end { (k.root, k.end) } else { (k.end, k.root) };
        let (mn, mx, excess) = oracle(&s, &c, &frame, (lo, hi));
        let scale = k.origin.x.abs().max(k.origin.y.abs()).max(k.origin.z.abs()).max(lo.abs()).max(hi.abs()).max(1.0);
        let noise = 1e-3 * eps + 256.0 * f64::EPSILON * scale;
        if excess > noise {
            convex_bad += 1;
            if convex_bad < 5 { println!("CONVEXITY? excess {excess:e} {k:?}"); }
        }
        let worst = mx.abs().max(mn.abs());
        let run = Run { root: k.root, end: k.end };
        let read = |force: bool| {
            FORCE_SPLIT.with(|f| f.set(force));
            let r = (run_reading(&s, &c, run, band()), run_on(&s, &c, run, band()), between(&s, &c, (k.root, k.end), band()));
            FORCE_SPLIT.with(|f| f.set(false));
            r
        };
        let (rr, on, bt) = read(false);
        let forced = read(true);
        let tag = |r: &RunReading| match r { RunReading::On => "On", RunReading::Off => "Off", RunReading::Uncertified(Some(_)) => "Unc", RunReading::Uncertified(None) => "UncNone", RunReading::Unread => "Unread" };
        let btag = |b: &Between| match b { Between::Stays => "Stays", Between::Leaves => "Leaves", Between::Undecided(Some(_)) => "Und", Between::Undecided(None) => "UndNone" };
        let truth = if worst <= eps - noise { "in" } else if worst >= esc + noise { "out" } else if worst < eps + noise || worst > esc - noise { "edge" } else { "gap" };
        let root_on = elev(&s, &c, k.root).abs() <= eps;
        *stats.entry(format!("{:9} root_on={:5} truth={:4} rr={:6} on={:5} bt={}", k.class, root_on, truth, tag(&rr), on, btag(&bt))).or_default() += 1;
        let mut note = |what: &str| bad.push(format!("{what}: worst {:.4}eps mn {:.4} mx {:.4} | {k:?} | rr {rr:?} on {on} bt {bt:?} forced {forced:?}", worst / eps, mn / eps, mx / eps));
        if on && worst > eps + noise { note("UNSOUND run_on"); }
        if bt == Between::Stays && root_on && worst > eps + noise { note("UNSOUND between Stays"); }
        if bt == Between::Leaves && worst < esc - noise { note("UNSOUND between Leaves"); }
        if rr == RunReading::On && root_on && worst > eps + noise { note("UNSOUND run_reading On"); }
        if rr == RunReading::Unread { note("UNREAD"); }
        if forced.1 && worst > eps + noise { note("UNSOUND forced run_on"); }
        if forced.2 == Between::Stays && root_on && worst > eps + noise { note("UNSOUND forced Stays"); }
        if forced.2 == Between::Leaves && worst < esc - noise { note("UNSOUND forced Leaves"); }
        if truth == "in" && (!on || bt != Between::Stays) { *stats.entry(format!("INCOMPLETE-in {}", k.class)).or_default() += 1; note("INCOMPLETE-in"); }
        if truth == "out" && bt != Between::Leaves { *stats.entry(format!("INCOMPLETE-out {} bt={}", k.class, btag(&bt))).or_default() += 1; }
        if root_on && (tag(&rr), on, btag(&bt)) != (tag(&forced.0), forced.1, btag(&forced.2)) {
            diff.push(format!("{} truth {truth} worst {:.3}eps: default ({}, {on}, {}) forced ({}, {}, {}) | {k:?}", k.class, worst / eps, tag(&rr), btag(&bt), tag(&forced.0), forced.1, btag(&forced.2)));
        }
        let _ = i;
    }
    println!("== fuzz seed {seed} n {n} eps {eps:e}");
    for (k, v) in &stats { println!("{v:8}  {k}"); }
    println!("convexity excess cases: {convex_bad}");
    println!("default-vs-forced-split differences: {}", diff.len());
    for d in diff.iter().take(25) { println!("  DIFF {d}"); }
    println!("violations: {}", bad.len());
    for b in bad.iter().take(40) { println!("  {b}"); }
}

#[test]
fn probe_fuzz_f64() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(20000);
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    fuzz(seed, n);
}

/// C6: dump the closed form's numbers for an exact-arithmetic check
/// (`exact_check.py`).
#[test]
fn probe_dump_arith() {
    use std::io::Write;
    let path = std::env::var("PROBE_OUT").unwrap();
    let mut out = std::fs::File::create(path).unwrap();
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(3000);
    let mut rng = Rng(77);
    let eps = band().zero();
    writeln!(out, "# eps {eps:?} esc {:?} eps_min {:?} floor {:?}", band().escalate(), geom_core::tolerance::EPS_MIN, geom_core::tolerance::ADMISSION_FLOOR).unwrap();
    let nn = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let uu = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    let fr = [
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        Frame::new(Point3::new(3.0, -2.0, 5.0), nn, uu),
        Frame::new(Point3::new(577.0, -577.0, 577.0), nn, uu),
        Frame::new(Point3::new(-900.0, 900.0, 100.0), Vec3::new(0.3, -0.1, 0.9), Vec3::new(1.0, 0.2, 0.0)),
    ];
    let hp = core::f64::consts::FRAC_PI_2;
    for i in 0..n {
        let frame = fr[(rng.next() % 4) as usize];
        let a = rng.pick(&[1e-6, 1e-3, 0.2, 0.7, 1.3, hp - 1e-3, hp - 1e-6]);
        let way = rng.sign();
        let (nv, u) = (frame.axis() * way, frame.u_ref());
        let (sin, cos) = a.sin_cos();
        let ruling = nv * cos + u * sin;
        let normal = u * cos - nv * sin;
        let across = ruling.cross(normal);
        let slant = rng.log(1e-2, 300.0);
        let depth = rng.pick(&[0.0, 0.0, 0.5, -0.5, 0.9, -0.9, 3.0, -3.0]) * eps;
        let aside = rng.pick(&[0.0, 1e-9, 1e-6, 1e-3]);
        let (class, dir) = match rng.next() % 3 {
            0 => ("steep", ruling + normal * (rng.sign() * rng.pick(&[0.0, 1e-16, 1e-15, 1e-12, 1e-9, 1e-7, 1e-6])) + across * rng.pick(&[0.0, 0.0, 1e-12, 1e-9, 1e-6])),
            1 => {
                let sl = rng.log(1e-6, 1.0);
                ("tangent", across * sl + ruling * (1.0 - sl * sl).sqrt() + normal * (rng.sign() * rng.pick(&[0.0, 1e-9, 1e-6, 1e-4, 9e-4])))
            }
            _ => ("general", Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))),
        };
        let origin = frame.origin() + ruling * slant + normal * depth + across * aside;
        let c = Curve3::line(origin, UnitVec3::squared(dir));
        let s = cone(frame, a);
        let (lo, hi) = match rng.next() % 3 {
            0 => (0.0, 100.0),
            1 => (-rng.log(1e-6, 100.0), rng.log(1e-6, 100.0)),
            _ => (0.0, leaves_by(&s, &c, 1.0, 0.9 * eps, 100.0)),
        };
        let line = c.as_line().unwrap();
        let axis = geom::Line { origin: frame.origin(), dir: frame.axis_unit() };
        let k = ConeLine::new(line, axis, a);
        let (h_lo, h_hi) = (k.height_at(lo), k.height_at(hi));
        let single = h_lo * h_hi > 0.0;
        let sgn = if h_lo + h_hi > 0.0 { 1.0 } else { -1.0 };
        let climb = sgn * k.along;
        let free = k.least_at(climb);
        let least = if free.is_finite() { k.dist(free.max(lo).min(hi)) } else { f64::NAN };
        let lowest = k.lowest(climb, hi);
        let run = Run { root: lo, end: hi };
        let (rr, on, bt) = (run_reading(&s, &c, run, band()), run_on(&s, &c, run, band()), between(&s, &c, (lo, hi), band()));
        let tag = |r: &RunReading| match r { RunReading::On => "On", RunReading::Off => "Off", RunReading::Uncertified(_) => "Unc", RunReading::Unread => "Unread" };
        let btag = |b: &Between| match b { Between::Stays => "Stays", Between::Leaves => "Leaves", Between::Undecided(_) => "Und" };
        let ap = frame.origin();
        let ax = frame.axis_unit().get();
        let d = line.dir.get();
        writeln!(out, "{class} {i} {:?} {:?} {:?} {:?} {:?} {:?} {a:?} {:?} {:?} {:?} {:?} {:?} {:?} {lo:?} {hi:?} {} {sgn:?} {:?} {:?} {free:?} {least:?} {lowest:?} {:?} {:?} {} {} {}",
            ap.x, ap.y, ap.z, ax.x, ax.y, ax.z, line.origin.x, line.origin.y, line.origin.z, d.x, d.y, d.z,
            single as u8, k.dist(lo), k.dist(hi), elev(&s, &c, lo), elev(&s, &c, hi), tag(&rr), on as u8, btag(&bt)).unwrap();
    }
}

/// First parameter past `from`, `way` along, where the elevation is over `off`.
fn rises_to(s: &Surface<f64>, c: &Curve3<f64>, (from, way): (f64, f64), off: f64) -> f64 {
    let over = |t: f64| elev(s, c, from + way * t) > off;
    let mut hi = 1e-9;
    while !over(hi) { hi *= 2.0; if hi > 1e6 { return f64::NAN; } }
    let mut lo = 0.0;
    for _ in 0..200 { let mid = 0.5 * (lo + hi); if over(mid) { hi = mid } else { lo = mid } }
    from + way * hi
}

/// Does an `f64` answer turn on `lowest`? A dip of `depth` bands (in the
/// gap) between a root on the cone and an end within the zero is neither on
/// nor off. Counts what `run_reading` and `between` say.
#[test]
fn probe_lowest_decides() {
    let (eps, k) = (band().zero(), band().escalate() / band().zero());
    let nn = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let uu = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    let fr = [
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        Frame::new(Point3::new(3.0, -2.0, 5.0), nn, uu),
        Frame::new(Point3::new(-400.0, 300.0, 100.0), Vec3::new(0.3, -0.1, 0.9), Vec3::new(1.0, 0.2, 0.0)),
    ];
    let mut tally: std::collections::BTreeMap<String, (usize, usize, usize)> = Default::default();
    let mut shown = 0;
    for (fi, frame) in fr.iter().enumerate() {
        for a in [1e-5, 1e-4, 1e-3, 0.0175, 0.05, 0.2, 0.7] {
            for slant in [1.0, 10.0, 100.0, 600.0] {
                for sl in [1e-3, 1e-2, 0.1, 0.5] {
                    for depth in [2.0, 5.0, 0.8 * k] {
                        for way in [1.0, -1.0] {
                            let (nv, u) = (frame.axis() * way, frame.u_ref());
                            let (sin, cos) = a.sin_cos();
                            let ruling = nv * cos + u * sin;
                            let normal = u * cos - nv * sin;
                            let across = ruling.cross(normal);
                            let origin = frame.origin() + ruling * slant - normal * (depth * eps);
                            let c = Curve3::line(origin, UnitVec3::squared(across * sl + ruling * (1.0 - sl * sl).sqrt()));
                            let s = cone(*frame, a);
                            let root = rises_to(&s, &c, (0.0, -1.0), 0.0);
                            let end = rises_to(&s, &c, (0.0, 1.0), 0.5 * eps);
                            if !(root.is_finite() && end.is_finite()) { continue; }
                            let at0 = elev(&s, &c, 0.0);
                            if !(at0 < -1.5 * eps && at0 > -0.95 * k * eps) { continue; }
                            let run = Run { root, end };
                            let rr = run_reading(&s, &c, run, band());
                            let bt = between(&s, &c, (root, end), band());
                            let key = format!("frame {fi} a {a:e} slant {slant}");
                            let e = tally.entry(key).or_default();
                            match rr { RunReading::On => e.0 += 1, RunReading::Uncertified(_) => e.1 += 1, _ => e.2 += 1 }
                            if rr == RunReading::On && shown < 6 {
                                shown += 1;
                                let l = c.as_line().unwrap();
                                println!("WRONG-ON a {a:?} slant {slant} sl {sl} depth {depth}eps way {way} frame {fi}: E(root) {:e} E(0) {:e} E(end) {:e} bt {bt:?}\n   origin {:?} dir {:?} root {root:?} end {end:?}", elev(&s, &c, root), at0, elev(&s, &c, end), l.origin, l.dir.get());
                            }
                        }
                    }
                }
            }
        }
    }
    println!("eps {eps:e}: (on, neither, off) per cone; a dip in the gap is neither");
    for (key, v) in &tally { if v.0 + v.2 > 0 { println!("  {key}: {v:?}"); } }
    let tot = tally.values().fold((0, 0, 0), |x, v| (x.0 + v.0, x.1 + v.1, x.2 + v.2));
    println!("total {tot:?}");
}

/// C4: at `Interval`, widen a case's numbers and check each answer on
/// sampled members at `f64`.
#[test]
fn probe_interval_members() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
    let (eps, esc) = (band().zero(), band().escalate());
    let mut rng = Rng(std::env::var("PROBE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(5));
    let mut stats: std::collections::BTreeMap<String, usize> = Default::default();
    let mut bad = Vec::new();
    let mut made = 0;
    while made < n {
        let k = make(&mut rng, eps);
        let s = surface_of(k.fi, k.a);
        let frame = frames()[k.fi];
        let c = Curve3::line(k.origin, UnitVec3::squared(k.dir));
        if !(elev(&s, &c, k.root).abs() <= eps && elev(&s, &c, k.end).abs() <= 3.0 * eps) { continue; }
        made += 1;
        // what is widened, and by how much
        let w_pos = rng.pick(&[0.0, 0.0, 1e-3, 0.1, 1.0, 5.0]) * eps;
        let w_apex = rng.pick(&[0.0, 0.0, 1e-3, 0.1, 1.0, 5.0]) * eps;
        let w_ang = rng.pick(&[0.0, 0.0, 1e-13, 1e-10, 1e-7, 1e-4]);
        let w_dir = rng.pick(&[0.0, 0.0, 1e-13, 1e-10, 1e-7, 1e-4]);
        let len = (k.end - k.root).abs();
        let w_root = rng.pick(&[0.0, 0.0, 1e-3, 0.1, 0.5, 1.0, 3.0]) * rng.pick(&[len, eps, 30.0 * eps]);
        let w_end = rng.pick(&[0.0, 0.0, 0.0, 0.1 * eps]);
        let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        let p3 = |p: Point3<f64>, w: f64| Point3::new(iv(p.x, w), iv(p.y, w), iv(p.z, w));
        let v3 = |p: Vec3<f64>, w: f64| Vec3::new(iv(p.x, w), iv(p.y, w), iv(p.z, w));
        let point = |x: f64| Interval::from_bounds(x, x);
        let lifted_frame = Frame::new(p3(frame.origin(), w_apex), v3(frame.axis(), 0.0), v3(frame.u_ref(), 0.0));
        let si = Surface::Cone { frame: lifted_frame, half_angle: geom::HalfAngle::fixture(iv(k.a, w_ang)) };
        let unit = c.as_line().unwrap().dir.get();
        let ci = Curve3::line(p3(k.origin, w_pos), UnitVec3::squared(v3(unit, w_dir)));
        let run = Run { root: iv(k.root, w_root), end: iv(k.end, w_end) };
        let rr = run_reading(&si, &ci, run, band());
        let on = run_on(&si, &ci, run, band());
        let bt = between(&si, &ci, (run.root, run.end), band());
        let tag = match rr { RunReading::On => "On", RunReading::Off => "Off", RunReading::Uncertified(_) => "Unc", RunReading::Unread => "Unread" };
        let btag = match bt { Between::Stays => "Stays", Between::Leaves => "Leaves", Between::Undecided(_) => "Und" };
        let wide = if w_pos + w_apex + w_ang + w_dir + w_root + w_end == 0.0 { "point" } else { "wide" };
        *stats.entry(format!("{:9} {wide:5} rr={tag:4} on={on:5} bt={btag}", k.class)).or_default() += 1;
        if !(rr == RunReading::On || on || bt != Between::Undecided(None) && !matches!(bt, Between::Undecided(_))) { continue; }
        // members
        for m in 0..24 {
            let mut pick = |x: f64, w: f64| match m { 0 => x, _ => { let u = rng.f() * 2.0 - 1.0; x + w * rng.pick(&[-1.0, 1.0, 0.0, u]) } };
            let apex = Point3::new(pick(frame.origin().x, w_apex), pick(frame.origin().y, w_apex), pick(frame.origin().z, w_apex));
            let fm = Frame::new(apex, frame.axis(), frame.u_ref());
            let a = pick(k.a, w_ang);
            if !(a > 0.0 && a < core::f64::consts::FRAC_PI_2) { continue; }
            let sm = cone(fm, a);
            let om = Point3::new(pick(k.origin.x, w_pos), pick(k.origin.y, w_pos), pick(k.origin.z, w_pos));
            let dm = Vec3::new(pick(unit.x, w_dir), pick(unit.y, w_dir), pick(unit.z, w_dir));
            let cm = Curve3::line(om, UnitVec3::squared(dm));
            let end = pick(k.end, w_end);
            let (r0, r1) = (k.root - w_root, k.root + w_root);
            // run_on: every point of the hull
            let (lo, hi) = (r0.min(end), r1.max(end));
            let (mn, mx, _) = oracle(&sm, &cm, &fm, (lo, hi));
            let worst = mn.abs().max(mx.abs());
            let scale = om.x.abs().max(om.y.abs()).max(om.z.abs()).max(lo.abs()).max(hi.abs()).max(1.0);
            let noise = 1e-3 * eps + 256.0 * f64::EPSILON * scale;
            let ctx = || format!("{k:?} w_pos {w_pos:e} w_apex {w_apex:e} w_ang {w_ang:e} w_dir {w_dir:e} w_root {w_root:e} w_end {w_end:e} member {m}");
            if on && worst > eps + noise { bad.push(format!("UNSOUND run_on: member worst {:.3}eps | {}", worst / eps, ctx())); }
            if bt == Between::Leaves && worst < eps - noise { bad.push(format!("UNSOUND Leaves: member's hull worst {:.3}eps | {}", worst / eps, ctx())); }
            // held root: the member's own root in the enclosure, where it has one
            let mut best = (f64::INFINITY, r0);
            for i in 0..=400 {
                let t = r0 + (r1 - r0) * (i as f64) / 400.0;
                let e = elev(&sm, &cm, t).abs();
                if e < best.0 { best = (e, t); }
            }
            if best.0 <= eps {
                let (lo, hi) = (best.1.min(end), best.1.max(end));
                let (mn, mx, _) = oracle(&sm, &cm, &fm, (lo, hi));
                let worst = mn.abs().max(mx.abs());
                if (rr == RunReading::On || bt == Between::Stays) && worst > eps + noise {
                    bad.push(format!("UNSOUND held ({tag}, {btag}): member worst {:.3}eps from its root {:e} | {}", worst / eps, best.1, ctx()));
                }
            }
        }
    }
    println!("== interval members, eps {eps:e}");
    for (k, v) in &stats { println!("{v:8}  {k}"); }
    println!("violations: {}", bad.len());
    for b in bad.iter().take(30) { println!("  {b}"); }
}

/// C8: every end `cross` joins a root to on a cone, against the oracle: the
/// joined run within the zero throughout, the end included.
#[test]
fn probe_cross_joined() {
    use crate::curve_face::{OnSpan, cross};
    use crate::curve_pair::{Span, SpanEnd};
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40000);
    let eps = band().zero();
    let mut rng = Rng(909);
    let (mut spans, mut joined, mut inside_owed, mut refused, mut bad) = (0, 0, 0, 0, Vec::new());
    for _ in 0..n {
        let k = make(&mut rng, eps);
        if k.root == k.end { continue; }
        let s = surface_of(k.fi, k.a);
        let frame = frames()[k.fi];
        let c = Curve3::line(k.origin, UnitVec3::squared(k.dir));
        let (lo, hi) = (k.root.min(k.end), k.root.max(k.end));
        spans += 1;
        let found = match cross(&Span::new(&c, (lo, hi)), &s, band()) { Ok(f) => f, Err(_) => { refused += 1; continue; } };
        let scale = k.origin.x.abs().max(k.origin.y.abs()).max(k.origin.z.abs()).max(lo.abs()).max(hi.abs()).max(1.0);
        let noise = 1e-3 * eps + 256.0 * f64::EPSILON * scale;
        for m in &found.meetings {
            match m.on_span {
                OnSpan::Joined { end, run, .. } => {
                    joined += 1;
                    let (a, b) = (run.0.min(run.1), run.0.max(run.1));
                    let (mn, mx, _) = oracle(&s, &c, &frame, (a, b));
                    let worst = mn.abs().max(mx.abs());
                    let at_end = elev(&s, &c, if end == SpanEnd::Start { lo } else { hi }).abs();
                    if worst > eps + noise || at_end > eps + noise {
                        bad.push(format!("joined {end:?} run ({a:e},{b:e}) worst {:.3}eps end {:.3}eps | {k:?}", worst / eps, at_end / eps));
                    }
                }
                OnSpan::Inside => {
                    // an inside root with a run truly on the cone to an end within the zero
                    let t = m.place.value();
                    let near = |end: f64| { let (a, b) = (t.min(end), t.max(end)); let (mn, mx, _) = oracle(&s, &c, &frame, (a, b)); mn.abs().max(mx.abs()) };
                    let (w0, w1) = (near(lo), near(hi));
                    if (w0 < 0.5 * eps) != (w1 < 0.5 * eps) && w0.max(w1) > 1.5 * eps {
                        inside_owed += 1;
                        if inside_owed <= 4 { println!("INSIDE-OWED t {t:e} span ({lo:e},{hi:e}) worst to start {:.3}eps to stop {:.3}eps pose {:?} | {k:?}", w0 / eps, w1 / eps, found.pose); }
                    }
                }
                OnSpan::End(_) => {}
            }
        }
    }
    println!("eps {eps:e}: {spans} spans, {refused} refused, {joined} joined ends, {inside_owed} inside roots within half the zero of an end all the way, {} violations", bad.len());
    for b in bad.iter().take(20) { println!("  {b}"); }
}

/// MAJOR 1, searched densely and dumped for `exact_dip.py`: a dip in the gap
/// between a root on the cone and an end within the zero, read `On`.
#[test]
fn probe_lowest_dense() {
    use std::io::Write;
    let mut out = std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap();
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(200000);
    let (eps, k) = (band().zero(), band().escalate() / band().zero());
    let mut rng = Rng(31337);
    let (mut asked, mut wrong) = (0usize, 0usize);
    let mut by_angle: std::collections::BTreeMap<i32, (usize, usize)> = Default::default();
    for _ in 0..n {
        let apex = Point3::new(rng.range(-300.0, 300.0), rng.range(-300.0, 300.0), rng.range(-300.0, 300.0));
        let frame = Frame::new(apex, Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)), Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)));
        let wide = std::env::var("PROBE_WIDE").is_ok();
        let a = if wide { rng.log(1e-6, 1.5) } else { rng.log(1e-4, 0.3) };
        let slant = if wide { rng.log(1e-2, 1500.0) } else { rng.log(5.0, 600.0) };
        let sl_lo: f64 = std::env::var("PROBE_SL_LO").ok().and_then(|v| v.parse().ok()).unwrap_or(1e-6);
        let sl_hi: f64 = std::env::var("PROBE_SL_HI").ok().and_then(|v| v.parse().ok()).unwrap_or(0.999);
        let sl = if wide { rng.log(sl_lo, sl_hi) } else { rng.log(1e-3, 0.7) };
        let depth = if wide { rng.range(1.1, 0.95 * k) } else { rng.range(1.5, 0.9 * k) };
        let (end_at, turned) = if wide { (rng.range(-0.9, 0.9), rng.sign()) } else { (0.5, 1.0) };
        let way = rng.sign();
        let (nv, u) = (frame.axis() * way, frame.u_ref());
        let (sin, cos) = a.sin_cos();
        let ruling = nv * cos + u * sin;
        let normal = u * cos - nv * sin;
        let across = ruling.cross(normal);
        let origin = frame.origin() + ruling * slant - normal * (depth * eps);
        if origin.x.abs().max(origin.y.abs()).max(origin.z.abs()) > 1000.0 { continue; }
        let c = Curve3::line(origin, UnitVec3::squared(across * sl + ruling * (1.0 - sl * sl).sqrt()));
        let s = cone(frame, a);
        let root = rises_to(&s, &c, (0.0, -turned), 0.0);
        let end = rises_to(&s, &c, (0.0, turned), end_at * eps);
        if !(root.is_finite() && end.is_finite()) { continue; }
        let inside = |t: f64| { let q = c.eval(t); q.x.abs().max(q.y.abs()).max(q.z.abs()) <= 1000.0 };
        if !(inside(root) && inside(end)) { continue; }
        let at0 = elev(&s, &c, 0.0);
        if !(at0 < -1.05 * eps && at0 > -0.97 * k * eps) || elev(&s, &c, root).abs() > 0.2 * eps || elev(&s, &c, end).abs() > 0.95 * eps { continue; }
        asked += 1;
        let e = by_angle.entry(a.log10().floor() as i32).or_default();
        e.0 += 1;
        if run_reading(&s, &c, Run { root, end }, band()) == RunReading::On {
            wrong += 1;
            e.1 += 1;
            let (l, ax) = (c.as_line().unwrap(), frame.axis_unit().get());
            let (o, d) = (l.origin, l.dir.get());
            writeln!(out, "{:?} {:?} {:?} {:?} {:?} {:?} {a:?} {:?} {:?} {:?} {:?} {:?} {:?} {root:?} {end:?} {slant:?} {:?}", apex.x, apex.y, apex.z, ax.x, ax.y, ax.z, o.x, o.y, o.z, d.x, d.y, d.z, between(&s, &c, (root, end), band()) == Between::Stays).unwrap();
        }
    }
    println!("eps {eps:e}: {asked} dips in the gap asked, {wrong} read On; by floor(log10 half angle): {by_angle:?}");
}

/// D2, D3: a span on a line that passes at or beside a cone's apex, and
/// what `cross` answers of each of its ends. An answer is wrong where an
/// end stands in the band's gap with no meeting at it, where an end within
/// the zero is held by the apex though the line leaves the zero between
/// the two, or where an end within the zero is held by nothing.
#[test]
fn probe_apex_ends() {
    use crate::curve_face::{OnSpan, Pose, cross};
    use crate::curve_pair::{Span, SpanEnd};
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(60000);
    let (eps, esc) = (band().zero(), band().escalate());
    let mut rng = Rng(std::env::var("PROBE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(4242));
    let mut stats: std::collections::BTreeMap<String, usize> = Default::default();
    let mut bad = Vec::new();
    let hp = core::f64::consts::FRAC_PI_2;
    for _ in 0..n {
        let fi = (rng.next() % 3) as usize;
        let frame = frames()[fi];
        let a = rng.pick(&[1e-3, 0.05, 0.2, 0.7, 1.3, hp - 1e-3]);
        let s = surface_of(fi, a);
        let (nv, u) = (frame.axis() * rng.sign(), frame.u_ref());
        let (sin, cos) = a.sin_cos();
        let ruling = nv * cos + u * sin;
        let normal = u * cos - nv * sin;
        let across = ruling.cross(normal);
        let tilt = rng.pick(&[0.0, 1e-9, 1e-6, 1e-4, 1e-3, 1e-2, 0.1, 1.0]);
        let round = rng.range(0.0, 6.283);
        let side = normal * round.cos() + across * round.sin();
        let dir = (ruling * tilt.cos() + side * tilt.sin()) * rng.sign();
        let aside = rng.pick(&[0.0, 0.0, 0.3, 0.9, 1.1, 5.0, 11.0, 30.0]) * eps;
        let around = rng.range(0.0, 6.283);
        let off = dir.cross(side).normalize() * around.cos() + dir.cross(dir.cross(side)).normalize() * around.sin();
        let origin = frame.origin() + off * aside;
        let c = Curve3::line(origin, UnitVec3::squared(dir));
        // the end: where the elevation first passes a level, or a length
        let level = rng.pick(&[0.3, 0.9, 0.99, 1.5, 3.0, 5.0, 9.0, 12.0, 100.0]) * eps;
        let way = rng.sign();
        let far = match rng.next() % 3 {
            0 => way * rng.pick(&[3.0 * eps, 50.0 * eps, 500.0 * eps, 5000.0 * eps, 1e-3, 1.0]),
            _ => {
                let over = |t: f64| elev(&s, &c, way * t).abs() > level;
                let mut hi = eps * 1e-3;
                while !over(hi) && hi < 10.0 { hi *= 2.0; }
                let mut lo = 0.0;
                for _ in 0..80 { let mid = 0.5 * (lo + hi); if over(mid) { hi = mid } else { lo = mid } }
                way * hi
            }
        };
        let near = -way * rng.pick(&[0.0, 0.0, 0.5 * eps, 20.0 * eps, 1e3 * eps, 1e-3, 0.5]);
        if near == far { continue; }
        let (lo, hi) = (near.min(far), near.max(far));
        let scale = origin.x.abs().max(origin.y.abs()).max(origin.z.abs()).max(1.0);
        let noise = 1e-3 * eps + 256.0 * f64::EPSILON * scale;
        let found = cross(&Span::new(&c, (lo, hi)), &s, band());
        let ctx = || format!("fi {fi} a {a:e} tilt {tilt:e} aside {:.2}eps span ({lo:e},{hi:e}) origin {origin:?} dir {dir:?}", aside / eps);
        let found = match found {
            Ok(f) => f,
            Err(_) => { *stats.entry("refused".into()).or_default() += 1; continue; }
        };
        let pose = match found.pose { Pose::Through(_) => "Through", Pose::Lies(_) => "Lies", Pose::Apart => "Apart", Pose::Tangent(_) => "Tangent", Pose::Isolated(_) => "Isolated" };
        if pose == "Lies" { *stats.entry("Lies".into()).or_default() += 1; continue; }
        for (end, t) in [(SpanEnd::Start, lo), (SpanEnd::Stop, hi)] {
            let e = elev(&s, &c, t).abs();
            let at_end = found.meetings.iter().any(|m| match m.on_span {
                OnSpan::End(at) | OnSpan::Joined { end: at, .. } => at == end,
                OnSpan::Inside => (m.place.value() - t).abs() <= 2.0 * esc,
            });
            let class = if e <= eps - noise { "on" } else if e < eps + noise { "edge" } else if e < esc - noise { "gap" } else { "off" };
            let how = if at_end { "meeting".to_string() } else if class == "off" || class == "edge" { "-".to_string() } else if class == "gap" {
                bad.push(format!("GAP end {end:?} {:.3}eps answered with no meeting, pose {pose} | {}", e / eps, ctx()));
                "ANSWERED".to_string()
            } else if let Pose::Through(apex) = found.pose {
                let (p, q) = (apex.at.min(t), apex.at.max(t));
                let (mn, mx, _) = oracle(&s, &c, &frame, (p, q));
                let worst = mn.abs().max(mx.abs());
                if worst > eps + noise {
                    bad.push(format!("HELD end {end:?} by the apex at {:e}, the run's worst {:.3}eps | {}", apex.at, worst / eps, ctx()));
                }
                "apex".to_string()
            } else {
                bad.push(format!("UNHELD end {end:?} {:.3}eps on, pose {pose}, {} meetings | {}", e / eps, found.meetings.len(), ctx()));
                "NOTHING".to_string()
            };
            *stats.entry(format!("{pose:8} end {class:4} held by {how}")).or_default() += 1;
        }
    }
    println!("== apex ends, eps {eps:e}");
    for (k, v) in &stats { println!("{v:8}  {k}"); }
    println!("violations: {}", bad.len());
    for b in bad.iter().take(30) { println!("  {b}"); }
}

/// D3: an end in the gap is never joined, either way along the line, at
/// `f64` and at point `Interval`s: `run_reading` not `On`, `between` not
/// `Stays`. D1's neighbours ride along: every `On` is checked by the oracle.
#[test]
fn probe_gap_ends() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(100000);
    let (eps, esc) = (band().zero(), band().escalate());
    let mut rng = Rng(31337);
    let (mut asked, mut on_f, mut on_i, mut bad) = (0usize, 0usize, 0usize, Vec::new());
    let mut made = 0;
    while made < n {
        let k = make(&mut rng, eps);
        let s = surface_of(k.fi, k.a);
        let frame = frames()[k.fi];
        let c = Curve3::line(k.origin, UnitVec3::squared(k.dir));
        if elev(&s, &c, k.root).abs() > eps { continue; }
        // move the end out to a level in the gap, either way
        let way = if k.end >= k.root { 1.0 } else { -1.0 };
        let level = rng.range(1.2, 9.0) * eps;
        let over = |t: f64| elev(&s, &c, k.root + way * t).abs() > level;
        let mut hi = eps * 1e-3;
        while !over(hi) && hi < 1e3 { hi *= 2.0; }
        if !over(hi) { continue; }
        let mut lo = 0.0;
        for _ in 0..80 { let mid = 0.5 * (lo + hi); if over(mid) { hi = mid } else { lo = mid } }
        let end = k.root + way * hi;
        let e = elev(&s, &c, end).abs();
        let scale = k.origin.x.abs().max(k.origin.y.abs()).max(k.origin.z.abs()).max(end.abs()).max(1.0);
        let noise = 1e-3 * eps + 256.0 * f64::EPSILON * scale;
        if !(e > eps + noise && e < esc - noise) { continue; }
        made += 1;
        for flip in [false, true] {
            // the same line the other way along
            let (cc, root, end) = if flip {
                (Curve3::line(k.origin, UnitVec3::squared(k.dir * -1.0)), -k.root, -end)
            } else { (c.clone(), k.root, end) };
            asked += 1;
            let run = Run { root, end };
            let rr = run_reading(&s, &cc, run, band());
            let bt = between(&s, &cc, (root, end), band());
            if rr == RunReading::On || bt == Between::Stays || run_on(&s, &cc, run, band()) {
                on_f += 1;
                bad.push(format!("f64 flip {flip}: end {:.3}eps read {rr:?} {bt:?} | {k:?} end {end:e}", e / eps));
            }
            let point = |x: f64| Interval::from_bounds(x, x);
            let p3 = |p: Point3<f64>| Point3::new(point(p.x), point(p.y), point(p.z));
            let v3 = |p: Vec3<f64>| Vec3::new(point(p.x), point(p.y), point(p.z));
            let fi = Frame::new(p3(frame.origin()), v3(frame.axis()), v3(frame.u_ref()));
            let si = Surface::Cone { frame: fi, half_angle: geom::HalfAngle::fixture(point(k.a)) };
            let unit = cc.as_line().unwrap().dir.get();
            let ci = Curve3::line(p3(cc.as_line().unwrap().origin), UnitVec3::squared(v3(unit)));
            let run = Run { root: point(root), end: point(end) };
            let rr = run_reading(&si, &ci, run, band());
            let bt = between(&si, &ci, (run.root, run.end), band());
            if rr == RunReading::On || bt == Between::Stays {
                on_i += 1;
                bad.push(format!("Interval flip {flip}: end {:.3}eps read {rr:?} {bt:?} | {k:?} end {end:e}", e / eps));
            }
        }
    }
    println!("eps {eps:e}: {asked} runs to an end in the gap asked, {on_f} joined at f64, {on_i} at Interval");
    for b in bad.iter().take(20) { println!("  {b}"); }
}

/// D6, the lane's surviving mutant (a level run's end in the gap dropped):
/// it changes an answer only where `ConeLine::level` holds a run whose end
/// does not read within the zero. Counted here, at `f64` and over boxes.
#[test]
fn probe_level_open() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(400000);
    let eps = band().zero();
    let mut rng = Rng(2718);
    let (mut held_f, mut open_f, mut held_i, mut open_i) = (0usize, 0usize, 0usize, 0usize);
    let mut joined_open = 0usize;
    let mut shown = 0;
    for _ in 0..n {
        let a = rng.pick(&[1e-3, 0.2, 0.7, 1.3, 1.5]);
        let (sin, cos) = a.sin_cos();
        let frame = Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let s = cone(frame, a);
        // a level line at height h, passing the axis m off
        let h = rng.pick(&[0.0, 0.0, 1.0, -1.0]) * rng.range(0.0, 3.0) * eps / sin;
        let wall = h.abs() * sin / cos;
        let m = (wall + rng.range(-1.5, 1.5) * eps / cos).abs();
        let origin = Point3::new(0.0, m, h);
        let far = (wall + rng.range(0.0, 2.5) * eps / cos).max(m);
        let reach = (far * far - m * m).sqrt();
        let part = rng.f();
        let (root, end) = (rng.range(-1.0, 1.0) * reach, rng.sign() * reach * rng.pick(&[1.0, 1.0, 1.0 - 1e-15, 1.0 + 1e-15, 0.999, 1.001, part]));
        let line = geom::Line { origin, dir: UnitVec3::squared(Vec3::unit_x()) };
        let axis = geom::Line { origin: frame.origin(), dir: frame.axis_unit() };
        let c = Curve3::line(origin, UnitVec3::squared(Vec3::unit_x()));
        let run = Run { root, end };
        if ConeLine::new(line, axis, a).level(run, band()) {
            held_f += 1;
            if end_reading(&s, &c, end, band()) != RunReading::On {
                open_f += 1;
                if shown < 6 { shown += 1; println!("f64: level holds, end reads {:?}: E_end {:.17}eps a {a} h {h:e} m {m:e} run ({root:e},{end:e})", end_reading(&s, &c, end, band()), elev(&s, &c, end) / eps); }
            }
        }
        // over a box: every number a point, or widened a little
        let w = rng.pick(&[0.0, 0.0, 1e-6, 1e-3, 0.05, 0.3]) * eps;
        let wd = rng.pick(&[0.0, 1e-18, 1e-14, 1e-11]);
        let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        let fi = Frame::new(Point3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0)), Vec3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(1.0, 0.0)), Vec3::new(iv(1.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0)));
        let si = Surface::Cone { frame: fi, half_angle: geom::HalfAngle::fixture(iv(a, 0.0)) };
        let oi = Point3::new(iv(0.0, w), iv(m, w), iv(h, w));
        let di = UnitVec3::squared(Vec3::new(iv(1.0, 0.0), iv(0.0, 0.0), iv(0.0, wd)));
        let li = geom::Line { origin: oi, dir: di };
        let ai = geom::Line { origin: fi.origin(), dir: fi.axis_unit() };
        let ci = Curve3::line(oi, di);
        let runi = Run { root: iv(root, 0.0), end: iv(end, 0.0) };
        if ConeLine::new(li, ai, iv(a, 0.0)).level(runi, band()) {
            held_i += 1;
            if end_reading(&si, &ci, runi.end, band()) != RunReading::On {
                open_i += 1;
                if between(&si, &ci, (runi.root, runi.end), band()) == Between::Stays || run_reading(&si, &ci, runi, band()) == RunReading::On { joined_open += 1; }
                if shown < 2 { shown += 1; println!("Interval: level holds, end reads {:?}: E_end {:.17}eps a {a} h {h:e} m {m:e} w {w:e} wd {wd:e} run ({root:e},{end:e})", end_reading(&si, &ci, runi.end, band()), elev(&s, &c, end) / eps); }
            }
        }
    }
    println!("eps {eps:e}: level held {held_f} runs at f64, {open_f} with the end not read on; {held_i} over boxes, {open_i} with the end not read on, {joined_open} of those read as staying or on");
}

/// dm1's row, as offered to the fix pass.
#[test]
fn probe_level_row() {
    let eps = band().zero();
    let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    let p = |x: f64| iv(x, 0.0);
    let frame = Frame::new(
        Point3::new(p(0.0), p(0.0), p(0.0)),
        Vec3::new(p(0.0), p(0.0), p(1.0)),
        Vec3::new(p(1.0), p(0.0), p(0.0)),
    );
    let surface = Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(p(0.2)) };
    let w = 0.3 * eps;
    let from = Point3::new(iv(0.0, w), iv(0.430_867_248_570_956_6 * eps, w), iv(0.0, w));
    let dir = UnitVec3::squared(Vec3::new(p(1.0), p(0.0), iv(0.0, 1e-18)));
    let run = Run {
        root: p(-0.153_199_856_521_495_05 * eps),
        end: p(0.208_926_275_690_300_37 * eps),
    };
    let read = run_reading(&surface, &Curve3::line(from, dir), run, band());
    println!("LEVELROW eps {eps:e}: {}", match read { RunReading::Uncertified(Some(_)) => "neither (with a diagnosis)".to_string(), other => format!("{other:?}") });
    assert!(matches!(read, RunReading::Uncertified(Some(_))), "{read:?}");
}
