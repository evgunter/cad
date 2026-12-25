//! Review probe for PR 10924 (never merged): the end window against an oracle.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::restriction)]
use geom::{Curve3, Surface};
use geom_brep::curve_face::end_root::{EndRootRefusal, EndWindow, REV, SpanEnd, end_window};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};
use geom_core::test_support::RawEnds;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn log(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}
fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn perp(a: Vec3<f64>, rng: &mut Rng) -> Vec3<f64> { a.cross(rng.dir()).normalize() }

/// Distance to the skeleton (or the cone's angle), the frame moved by `c`.
fn skel(kind: usize, c: Point3<f64>, a: Vec3<f64>, big: f64, p: Point3<f64>) -> f64 {
    let w = p - c;
    let h = w.dot(a);
    let rho = (w - a * h).norm();
    match kind {
        1 => w.norm(),
        2 => rho,
        3 => rho.atan2(h.abs()),
        _ => ((rho - big).powi(2) + h * h).sqrt(),
    }
}
fn surf(kind: usize, c: Point3<f64>, a: Vec3<f64>, u: Vec3<f64>, big: f64, s: f64) -> Surface<f64> {
    let t = Tol::witness();
    let frame = geom::Frame::new(c, a, u);
    match kind {
        0 => Surface::Plane { frame },
        1 => Surface::Sphere { frame, radius: geom::Radius::fixture(s, t) },
        2 => Surface::Cylinder { frame, radius: geom::Radius::fixture(s, t) },
        3 => Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(s) },
        _ => Surface::Torus { frame, ring: geom::RingTorus::fixture(big, s, t) },
    }
}
const K: [&str; 5] = ["plane", "sphere", "cyl", "cone", "torus"];

/// Claim 1: a carrier ends on the surface and meets it again near the window's far end.
fn claim1(seed: u64, n: usize) {
    let mut rng = Rng(seed);
    let b = band();
    let eps = b.zero();
    let mut tally: BTreeMap<(usize, bool, &str), usize> = BTreeMap::new();
    let (mut bad, mut close, mut mint) = (0, 0, f64::MAX);
    for _ in 0..n {
        let kind = (rng.u() * 5.0) as usize;
        let circ = rng.u() < 0.7;
        let size = if rng.u() < 0.3 { rng.log(20.0 * eps, 1e4 * eps) } else { rng.log(1e-3, 30.0) };
        let far = if circ && rng.u() < 0.8 { std::f64::consts::FRAC_PI_2 } else { rng.r(0.05, 1.5) };
        // second root this far past `far`, span this far past the root
        let s1 = if rng.u() < 0.5 { 1.0 } else { -1.0 };
        let s2 = if rng.u() < 0.8 { 1.0 } else { -1.0 };
        let gap = rng.log(0.1, 40.0) * eps * s1 / size;
        let past = rng.log(0.1, 20.0) * eps * s2 / size;
        let root = far + gap;
        let stop = root + past;
        if root <= 0.0 || stop <= 0.0 { continue; }
        let (ax, o) = (rng.dir(), Point3::new(0., 0., 0.) + rng.dir() * size);
        let u = perp(ax, &mut rng);
        let end = if rng.u() < 0.5 { SpanEnd::Start } else { SpanEnd::End };
        let t0 = rng.r(-1.0, 1.0);
        let c: Curve3<f64> = if circ {
            Curve3::circle(o, ax, geom_core::Size::fixture(size), u)
        } else {
            Curve3::Line(geom::Line { origin: o, dir: geom_core::UnitVec3::squared(ax) })
        };
        let sc = if circ { 1.0 } else { size };
        let at = |x: f64| if end == SpanEnd::Start { t0 + x * sc } else { t0 - x * sc };
        let (p, q) = (c.eval(at(0.0)), c.eval(at(root)));
        // a surface through both
        let a = rng.dir();
        let (cen, axis, big, s) = if kind == 0 {
            (p, (q - p).cross(rng.dir()).normalize(), 0.0, 0.0)
        } else {
            let big = rng.log(0.8, 8.0) * size;
            let start = p + rng.dir() * (size * rng.log(0.2, 6.0));
            let step = rng.dir() * size;
            let f = |l: f64| { let c = start + step * l; skel(kind, c, a, big, p) - skel(kind, c, a, big, q) };
            let mut found = None;
            let mut l = -6.0;
            while l < 6.0 { if f(l) * f(l + 0.25) < 0.0 { found = Some(l); if rng.u() < 0.5 { break; } } l += 0.25; }
            let Some(l0) = found else { continue };
            let (mut lo, mut hi) = (l0, l0 + 0.25);
            for _ in 0..80 { let m = 0.5 * (lo + hi); if f(lo) * f(m) <= 0.0 { hi = m } else { lo = m } }
            let c = start + step * lo;
            (c, a, big, skel(kind, c, a, big, p))
        };
        if kind == 3 && !(0.02..1.5).contains(&s) { continue; }
        if kind == 4 && s >= 0.999 * big { continue; }
        let uu = perp(axis, &mut rng);
        let Some(su) = quiet(|| surf(kind, cen, axis, uu, big, s)) else { continue };
        let span = if end == SpanEnd::Start { (at(0.0), at(stop)) } else { (at(stop), at(0.0)) };
        let Some(got) = quiet(|| end_window(&c, span, end, &su, b)) else {
            *tally.entry((kind, circ, "panic")).or_default() += 1; continue };
        let w = match got { Ok(w) => w, Err(_) => { *tally.entry((kind, circ, "refused")).or_default() += 1; continue } };
        *tally.entry((kind, circ, if w.whole { "whole" } else { "part" })).or_default() += 1;
        let reach = (w.at - at(0.0)).abs();
        let holds = if w.whole { past > 0.0 } else { reach > root * sc + 1e-13 * (1.0 + sc) };
        let m = size / sc;
        if w.whole && past > 0.0 && gap.abs() * size < 40.0 * eps { close += 1; }
        // is q a root of its own, past the spread?
        if holds && root * size > w.spread * (1.0 + 1e-6) + 1e-3 * eps {
            bad += 1;
            if bad <= 6 { println!("  LOST {} circ={circ} size={size:e} s={s:e} root={:e} past={:e} spread={:e} {w:?} m={m}", K[kind], gap * size / eps, past * size / eps, w.spread); }
        }
        if !w.whole { mint = mint.min((root * sc - reach) * m / eps); }
    }
    println!("claim1 rev={} bad={bad} whole-with-root-near={close} least(root-at)/eps={mint:.3} {tally:?}", REV.load(Relaxed));
}

fn tx<T: Real>(x: f64) -> T { T::from_f64(x) }
/// Poses whose end is on the surface for every value of the parameters.
fn pose<T: Decide>(k: usize, x: [T; 4]) -> (Curve3<T>, Surface<T>, (T, T), SpanEnd) {
    let t = Tol::witness();
    let z = T::zero();
    let [r, rho, a, l] = x;
    let wall = |r: T| Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, t),
    };
    let up = |x: T, y: T| Curve3::Line(geom::Line { origin: Point3::new(x, y, z), dir: geom_core::UnitVec3::exact_z() });
    match k {
        // a flare's arc on a rod
        0 => (Curve3::circle(Point3::new(r + rho, z, z), Vec3::unit_y(), geom_core::Size::fixture(rho), -Vec3::unit_x()), wall(r), (z, a), SpanEnd::Start),
        // an arc inside the wall (a fillet's, a dome's)
        1 => (Curve3::circle(Point3::new(r - rho, z, z), -Vec3::unit_y(), geom_core::Size::fixture(rho), Vec3::unit_x()), wall(r), (z, a), SpanEnd::Start),
        // a pipe's ruling on its elbow
        2 => (up(r * a.cos(), r * a.sin()), Surface::Torus {
            frame: geom::Frame::new(Point3::new(r + rho, z, l), Vec3::unit_y(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(r + rho, r, t) }, (z, l), SpanEnd::End),
        // a rod's ruling on its ball
        3 => (up(r * a.cos(), r * a.sin()), Surface::Sphere {
            frame: geom::Frame::new(Point3::new(z, z, l), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, t) }, (z, l), SpanEnd::End),
        // the elbow's arc at azimuth `a` on its pipe: a torus's latitude
        _ => (Curve3::circle(Point3::new(r + rho, r * a.sin(), z), Vec3::unit_y(), geom_core::Size::fixture(r + rho - r * a.cos()), -Vec3::unit_x()), wall(r), (z, l), SpanEnd::Start),
    }
}
fn ask<T: Decide>(k: usize, x: [T; 4], b: Band) -> Option<(Result<EndWindow<T>, EndRootRefusal>, Recorded)> {
    quiet(|| {
        let (c, s, span, end) = pose(k, x);
        let log = Bracket::open();
        let w = end_window(&c, span, end, &s, b);
        (w, log.finish())
    })
}
fn name<T>(r: &Result<EndWindow<T>, EndRootRefusal>) -> &'static str {
    match r {
        Ok(_) => "ok", Err(EndRootRefusal::NoLane) => "nolane", Err(EndRootRefusal::Order(_)) => "order",
        Err(EndRootRefusal::Spread(None)) => "spread-none", Err(EndRootRefusal::Spread(_)) => "spread?",
        Err(EndRootRefusal::LiesOn) => "lies", Err(EndRootRefusal::Window(None)) => "window-none",
        Err(EndRootRefusal::Window(Some(d))) => if d.predicate.map(|p| format!("{p:?}").contains("Whole")).unwrap_or(false) { "whole?" } else { "window?" },
    }
}
fn draw(rng: &mut Rng, k: usize, eps: f64) -> [f64; 4] {
    let r = rng.log(0.05, 20.0);
    let mut rho = r * rng.log(0.05, 20.0);
    if k == 1 && rng.u() < 0.5 { rho = r * (1.0 + rng.log(1e-6, 0.5) * if rng.u() < 0.5 { 1.0 } else { -1.0 }); }
    let q = std::f64::consts::FRAC_PI_2;
    let near = rng.log(eps, 0.3) * if rng.u() < 0.5 { 1.0 } else { -1.0 };
    let a = match k { 0 | 1 => if rng.u() < 0.4 { q + rng.r(-4.0, 4.0) * 1e-3 * rng.u() } else { rng.log(0.01, 3.0) },
        2 | 4 => if rng.u() < 0.6 { q + near } else { rng.r(0.0, 6.28) }, _ => rng.r(0.0, 6.28) };
    let l = if k == 4 { if rng.u() < 0.3 { q } else { rng.log(0.05, 3.0) } } else { r * rng.log(0.1, 10.0) };
    [r, rho, a, l]
}
/// Claims 2 to 4: a box against its members, and the head against the base.
fn boxes(seed: u64, n: usize) {
    let b = band();
    for w in [0.0, 1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
        for len in [false, true] {
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            let mut ex: BTreeMap<String, String> = BTreeMap::new();
            let mut rng = Rng(seed);
            for _ in 0..n {
                let k = (rng.u() * 5.0) as usize;
                let x = draw(&mut rng, k, b.zero());
                // the length exact unless asked for
                let bx: [Interval; 4] = core::array::from_fn(|i| {
                    let fix = !len && ((i == 3) || (i == 2 && k < 2));
                    if fix { Interval::from_f64(x[i]) } else { let h = x[i].abs() * w; Interval::from_bounds(x[i] - h, x[i] + h) }
                });
                let Some((bw, br)) = ask(k, bx, b) else { continue };
                let open = !br.escalations.is_empty();
                let term = br.escalations.first().is_some_and(|e| e.source.terminal_sliver);
                let mut note = |s: String, d: String| { *t.entry(s.clone()).or_default() += 1; ex.entry(s).or_insert(d); };
                note(format!("box {}{}{}", name(&bw), if open { " open" } else { "" }, if term { " terminal" } else { "" }), format!("{k} {x:?}"));
                for j in 0..4 {
                    let m: [f64; 4] = if j == 0 { x } else { core::array::from_fn(|i| { let (lo, hi) = (bx[i].lo(), bx[i].hi()); (lo + (hi - lo) * rng.u()).clamp(lo, hi) }) };
                    let Some((mw, mr)) = ask(k, m, b) else { continue };
                    let d = format!("{k} x={x:?} m={m:?} box={bw:?} mem={mw:?}");
                    match (&bw, &mw) {
                        (Ok(bw), Ok(mw)) => {
                            if !open {
                                if bw.whole != mw.whole { note("!! whole parts".into(), d.clone()); }
                                if bw.order != mw.order { note("!! order parts".into(), d.clone()); }
                                if br.verdicts != mr.verdicts { note("records part".into(), d.clone()); }
                                if br.verdicts == mr.verdicts && (bw.whole != mw.whole || bw.order != mw.order) { note("!! answers part, records same".into(), d.clone()); }
                                if br.verdicts == mr.verdicts && bw.pivot != mw.pivot { note("pivot parts, records same".into(), d.clone()); }
                                if bw.pivot != mw.pivot { note("pivot parts".into(), d.clone()); }
                                if bw.spread.hi() < mw.spread * (1.0 - 1e-9) { note("!! box spread less than member's".into(), d.clone()); }
                                if !(bw.at.lo() <= mw.at + 1e-12 && bw.at.hi() >= mw.at - 1e-12) { note("at apart (halved)".into(), d.clone()); }
                            }
                        }
                        (Err(_), Ok(_)) if !open => note(format!("!! box {} nothing open, member ok", name(&bw)), d),
                        (Err(_), Ok(_)) if term => note(format!("!! box {} terminal, member ok", name(&bw)), d),
                        (Ok(_), Err(_)) if !open => note(format!("box ok, member {}", name(&mw)), d),
                        _ => {}
                    }
                }
            }
            println!("boxes rev={} width={w:e} len={len} {t:?}", REV.load(Relaxed));
            for (s, d) in &ex { if s.starts_with("!!") { println!("   {s}: {d}"); } }
        }
    }
}
/// Every reading of `f64` that the head answers otherwise than the base.
fn f64s(seed: u64, n: usize) {
    let b = band();
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut ex: BTreeMap<String, String> = BTreeMap::new();
    let mut rng = Rng(seed);
    for _ in 0..n {
        let k = (rng.u() * 5.0) as usize;
        let x = draw(&mut rng, k, b.zero());
        REV.store(100, Relaxed);
        let Some((o, or)) = ask(k, x, b) else { continue };
        REV.store(0, Relaxed);
        let Some((h, hr)) = ask(k, x, b) else { continue };
        let s = format!("{} -> {}{}", name(&o), name(&h), match (or.escalations.len(), hr.escalations.len()) { (0, 0) => "", (_, 0) => " (open before, none now)", (0, _) => " (open now only)", _ => " (open both)" });
        *t.entry(s.clone()).or_default() += 1;
        ex.entry(s).or_insert(format!("{k} {x:?} before {:?} head {h:?}", or.escalations.iter().map(|e| (e.source.predicate, e.source.margin)).collect::<Vec<_>>()));
    }
    println!("f64 base -> head {t:?}");
    for (s, d) in ex { println!("   {s}: {d}"); }
}
/// An arc of a quarter turn whose angle is a box: leaves left undecided after halving to `depth`.
fn quarter() {
    let b = band();
    let q = std::f64::consts::FRAC_PI_2;
    for (what, k, r, rho) in [("flare on a rod", 0usize, 1.0, 3.0), ("ball end of a rod", 1, 1.0, 1.0), ("flare", 0, 1.0, 1.0), ("elbow's arc", 4, 1.0, 5.0)] {
        for (lo, hi) in [(q - 0.02, q + 0.02), (q, q + 0.02), (q - 0.02, q)] {
            let mut leaves = vec![(lo, hi)];
            let mut row = vec![];
            for _ in 0..30 {
                let mut next = vec![];
                for &(a, c) in &leaves {
                    let turn = Interval::from_bounds(a, c);
                    let x = [Interval::from_f64(r), Interval::from_f64(rho), if k == 4 { Interval::zero() } else { turn }, turn];
                    let Some((_, rec)) = ask(k, x, b) else { continue };
                    if let Some(e) = rec.escalations.first() {
                        let _ = e;
                        let m = 0.5 * (a + c);
                        next.push((a, m)); next.push((m, c));
                    }
                }
                row.push(next.len() / 2);
                leaves = next;
                if leaves.is_empty() { break; }
            }
            println!("quarter rev={} {what} [{:+.2}, {:+.2}] about pi/2: open leaves by depth {row:?}", REV.load(Relaxed), lo - q, hi - q);
        }
    }
    // f64: the length past a quarter turn, in band zeros
    for (k, r, rho) in [(0usize, 1.0, 3.0), (1, 1.0, 1.0), (1, 1e-3, 1e-3), (1, 1e3, 1e3), (4, 1.0, 5.0)] {
        let got: Vec<_> = [-3.0, 0.5, 1.5, 3.0, 9.0, 11.0, 30.0].iter().map(|n| {
            let radius = if k == 4 { rho } else { rho };
            let t = q + n * b.zero() / radius;
            let g = ask(k, [r, rho, if k == 4 { 0.0 } else { t }, t], b).unwrap();
            (*n, name(&g.0), g.0.ok().map(|w| w.whole))
        }).collect();
        println!("f64 past a quarter rev={} pose {k} r={r} rho={rho}: {got:?}", REV.load(Relaxed));
    }
}
/// Where the record of an `f64` member turns along one parameter of an everyday pose.
fn turns() {
    let b = band();
    let q = std::f64::consts::FRAC_PI_2;
    for (what, k, x, i, lo, hi) in [
        ("elbow R=3 r=1: the seam ruling's azimuth", 2usize, [1.0, 2.0, 0.0, 2.0], 2usize, 0.0, 3.1),
        ("elbow R=3 r=1: the seam arc's azimuth", 4, [1.0, 2.0, 0.0, q], 2, 0.0, 3.1),
        ("ruling on a ball: the rod's length", 3, [1.0, 1.0, 0.3, 1.0], 3, 0.05, 5.0),
        ("ruling on an elbow R=3 r=1: the rod's length", 2, [1.0, 2.0, 0.3, 1.0], 3, 0.05, 5.0),
        ("flare on a rod r=1: its radius", 0, [1.0, 1.0, q, 0.0], 1, 0.05, 6.0),
        ("fillet in a wall r=1: its radius", 1, [1.0, 1.0, q, 0.0], 1, 0.05, 6.0),
        ("ball end r=1: the arc's turn", 1, [1.0, 1.0, q, 0.0], 2, 0.05, 3.0),
    ] {
        let mut row: Vec<String> = vec![];
        let mut last = None;
        for j in 0..=20000 {
            let v = lo + (hi - lo) * j as f64 / 20000.0;
            let mut y = x; y[i] = v;
            let Some((w, r)) = ask(k, y, b) else { continue };
            let key = (format!("{:?}", r.verdicts.iter().map(|v| (format!("{:?}", v.predicate).replace("geom_brep::EndRootRead::", ""), format!("{v:?}"))).collect::<Vec<_>>()), w.as_ref().ok().map(|w| (w.whole, w.pivot)));
            if last.as_ref() != Some(&key) { row.push(format!("{v:.4}:{:?}", key.1)); last = Some(key); }
        }
        println!("turns rev={} {what}: {} pieces {}", REV.load(Relaxed), row.len(), row.iter().take(14).cloned().collect::<Vec<_>>().join("  "));
    }
    // how far off the neutral point a box about an elbow's azimuth parts from its middle
    for w in [1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
        for k in [2usize, 4] {
            let (mut hit, mut far, mut n) = (0, 0.0f64, 0);
            for j in 0..4000 {
                let off = 1e-7 * 10f64.powf(6.5 * j as f64 / 4000.0);
                let x = [1.0, 2.0, q + off, if k == 4 { q } else { 2.0 }];
                let bx: [Interval; 4] = core::array::from_fn(|i| if i == 3 { Interval::from_f64(x[i]) } else { Interval::from_bounds(x[i] * (1.0 - w), x[i] * (1.0 + w)) });
                let (Some((bw, br)), Some((mw, mr))) = (ask(k, bx, b), ask(k, x, b)) else { continue };
                if bw.is_ok() && mw.is_ok() { n += 1; if br.escalations.is_empty() && br.verdicts != mr.verdicts { hit += 1; far = far.max(off); } }
            }
            println!("parted elbow pose {k} width {w:e}: {hit} of {n} log-spaced offsets, the farthest {far:.3e} rad off the neutral point");
        }
    }
}
/// Two members either side of a turn, their records side by side; and an elbow whose seam is on the neutral point.
fn sides() {
    let b = band();
    let q = std::f64::consts::FRAC_PI_2;
    let row = |k, x: [f64; 4]| { let (w, r) = ask(k, x, b).unwrap(); format!("{} whole={:?} pivot={:?} {:?}", name(&w), w.as_ref().ok().map(|w| w.whole), w.as_ref().ok().map(|w| w.pivot), r.verdicts.iter().map(|v| (format!("{:?}", v.predicate), v.sign)).collect::<Vec<_>>()) };
    println!("rod 2.39 on an elbow: {}", row(2, [1.0, 2.0, 0.3, 2.39]));
    println!("rod 2.40 on an elbow: {}", row(2, [1.0, 2.0, 0.3, 2.40]));
    println!("azimuth 1.56: {}", row(2, [1.0, 2.0, 1.56, 2.0]));
    println!("azimuth pi/2: {}", row(2, [1.0, 2.0, q, 2.0]));
    for w in [0.0, 1e-9, 1e-6, 1e-4, 1e-3] {
        for k in [2usize, 4] {
            let x = [1.0, 2.0, q, if k == 4 { q } else { 2.0 }];
            let bx: [Interval; 4] = core::array::from_fn(|i| if i >= 2 { Interval::from_f64(x[i]) } else { Interval::from_bounds(x[i] * (1.0 - w), x[i] * (1.0 + w)) });
            let (bw, br) = ask(k, bx, b).unwrap();
            let (_, mr) = ask(k, x, b).unwrap();
            println!("seam on the neutral point, pose {k} width {w:e}: {} open {} same record {}", name(&bw), br.escalations.len(), br.verdicts == mr.verdicts);
        }
    }
    // the refusal whose undecided far end leaves the record
    let x = [0.06690805848960432, 0.4515079078565338, 1.5712479065321854, 0.008112871821107098];
    for m in [100, 0] { REV.store(m, Relaxed); let (w, r) = ask(2, x, b).unwrap(); println!("dropped rev={m}: {w:?} open {:?} verdicts {:?}", r.escalations.iter().map(|e| (e.source.predicate, e.source.margin)).collect::<Vec<_>>(), r.verdicts.iter().map(|v| (format!("{:?}", v.predicate), v.sign)).collect::<Vec<_>>()); }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let seed = a[2].parse().unwrap();
    let n = a[3].parse().unwrap();
    let _ = tx::<f64>(0.0);
    match a[1].as_str() { "claim1" => claim1(seed, n), "boxes" => boxes(seed, n), "quarter" => quarter(), "turns" => turns(), "sides" => sides(), _ => f64s(seed, n) }
}
