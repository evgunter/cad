//! Review probes: boxes and members of a run beside a face, and the clearance's
//! truth against sampled distances. Not for merging.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]

use geom::{Curve3, Surface};
use geom_core::{Band, Interval, Point3, Real, Sign, Tol, Vec3};

use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use test_utils::fuzz::Rng;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[derive(Debug, PartialEq, Clone)]
struct Said {
    meetings: Option<usize>,
    pose: String,
    record: Vec<(String, Sign)>,
    open: Vec<String>,
}

fn read<T: geom_brep::ScalarLanes>(c: &Curve3<T>, span: (T, T), s: &Surface<T>) -> Said {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = cross(&Span::new(c, span), s, band());
    let log = bracket.finish();
    let pose = match &got {
        Ok(f) => format!("{:?}", f.pose).chars().take_while(|c| c.is_alphabetic()).collect(),
        Err(r) => {
            let w = format!("{:?}", r.windows.iter().map(|w| w.why).collect::<Vec<_>>());
            format!("refused {}", w.chars().take(160).collect::<String>())
        }
    };
    Said {
        meetings: got.as_ref().ok().map(|f| f.meetings.len()),
        pose,
        record: log.verdicts.iter().map(|v| (format!("{:?}", v.predicate), v.sign)).collect(),
        open: log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect(),
    }
}

/// Start `(x, y, z)` and direction `(dx, dy, dz)` in the wall's frame (unit
/// radius times `r`), the run's length, the wall's rotation.
#[derive(Debug, Clone, Copy)]
struct Line {
    p: [f64; 6],
    h: [f64; 6],
    len: f64,
    r: f64,
    axis: [f64; 3],
    at: [f64; 3],
}

fn frame<T: Real>(axis: [f64; 3], at: [f64; 3]) -> (geom::Frame<T>, [Vec3<T>; 3]) {
    let n = Vec3::new(axis[0], axis[1], axis[2]).normalize();
    let seed = if n.x.abs() < 0.7 { Vec3::unit_x() } else { Vec3::unit_y() };
    let u = (seed - n * seed.dot(n)).normalize();
    let v = n.cross(u);
    let t = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
    let o = Point3::new(T::from_f64(at[0]), T::from_f64(at[1]), T::from_f64(at[2]));
    (geom::Frame::new(o, t(n), t(u)), [t(u), t(v), t(n)])
}

fn line<T: geom_brep::ScalarLanes>(l: &Line, q: [T; 6]) -> Said {
    let (f, [u, v, n]) = frame::<T>(l.axis, l.at);
    let start = f.origin() + u * q[0] + v * q[1] + n * q[2];
    let dir = geom_core::UnitVec3::squared(u * q[3] + v * q[4] + n * q[5]);
    let c = Curve3::line(start, dir);
    let w = Surface::Cylinder {
        frame: f,
        radius: geom::Radius::fixture(T::from_f64(l.r), Tol::witness()),
    };
    read(&c, (T::zero(), T::from_f64(l.len)), &w)
}

/// The least distance of the run from the wall, in the wall's own frame.
fn least(l: &Line, q: [f64; 6]) -> f64 {
    let d = Vec3::new(q[3], q[4], q[5]).normalize();
    let g = |t: f64| (q[0] + d.x * t).hypot(q[1] + d.y * t) - l.r;
    let a = d.x * d.x + d.y * d.y;
    let foot = if a > 0.0 { (-(q[0] * d.x + q[1] * d.y) / a).clamp(0.0, l.len) } else { 0.0 };
    let v = [g(0.0), g(l.len), g(foot)];
    if v.iter().any(|&x| x > 0.0) && v.iter().any(|&x| x < 0.0) { return 0.0; }
    v.iter().fold(f64::INFINITY, |m, x| m.min(x.abs()))
}

fn size(r: &mut Rng) -> f64 {
    let e = band().escalate();
    let z = band().zero();
    [0.0, 0.5 * z, z, 2.0 * z, 0.5 * e, e, 1.5 * e, 2.0 * e, 2.6 * e, 10.0 * e, 1e-4, 1e-2, 0.3][r.below(13)]
        * r.range(0.9, 1.1) * [-1.0, 1.0][r.below(2)]
}

fn width(r: &mut Rng) -> f64 {
    let e = band().escalate();
    let w = [0.0, 1e-9, 0.05 * e, 0.5 * e, 1e-7, 1e-6, 1e-5, 1e-3, 1e-2, 1e-1][r.below(10)];
    w * r.unit()
}

fn draw_line(r: &mut Rng) -> Line {
    let e = band().escalate();
    let radius = [1.0, 1.0, 0.01, 30.0][r.below(4)];
    let len = [1.0, 1.0, 0.1, 5.0, 3.0 * e, 100.0][r.below(6)] * r.range(0.8, 1.2);
    // A tangent line at (R + off, 0), started `s` along the tangent.
    let off = size(r);
    let lean = [0.0, 0.5 * e / len, 1.2 * e / len, 1.7 * e / len, 5.0 * e / len, 1e-3, 0.5, 1e3][r.below(8)]
        * r.range(0.9, 1.1);
    let tilt = if r.below(2) == 0 { 0.0 } else { size(r) * [1.0, 1.0 / len][r.below(2)] };
    let rate = lean / (1.0 + lean * lean).sqrt();
    // How far along the tangent the run starts: near the graze's reach, an end
    // on the wall, or anywhere.
    let s = match r.below(5) {
        0 => 0.0,
        1 => (2.0 * radius * r.range(0.5, 3.0) * e).sqrt(),
        2 => -r.unit() * rate * len,
        3 => -rate * len + (if off < 0.0 { (2.0 * radius * -off).sqrt() } else { 0.0 }) + size(r),
        _ => r.range(-3.0, 3.0) * radius,
    };
    let turned = r.below(2) == 1;
    let mut h = [0.0; 6];
    for _ in 0..1 + r.below(2) {
        h[[0, 1, 3, 4][r.below(4)]] = width(r);
    }
    let at = if turned { [r.range(-9.0, 9.0), 3.0, r.range(-300.0, 300.0)] } else { [0.0; 3] };
    let axis = if turned { [r.range(-1.0, 1.0), r.range(-1.0, 1.0), 0.3] } else { [0.0, 0.0, 1.0] };
    Line { p: [radius + off, s, 0.0, tilt, lean, 1.0], h, len, r: radius, axis, at }
}

fn boxed(p: &[f64; 6], h: &[f64; 6]) -> [Interval; 6] {
    core::array::from_fn(|i| Interval::from_bounds(p[i] - h[i], p[i] + h[i]))
}

fn member(r: &mut Rng, p: &[f64; 6], h: &[f64; 6]) -> [f64; 6] {
    let k = [-1.0, 1.0, 0.0, 9.0];
    core::array::from_fn(|i| {
        let u = k[r.below(4)];
        p[i] + h[i] * if u == 9.0 { r.range(-1.0, 1.0) } else { u }
    })
}

fn clear(s: &Said) -> bool {
    s.record.iter().any(|(n, v)| n.contains("Clearance") && *v == Sign::Positive)
}

struct Tally(std::collections::BTreeMap<String, (usize, String)>);
impl Tally {
    fn add(&mut self, k: String, eg: impl FnOnce() -> String) {
        self.0.entry(k).or_insert_with(|| (0, eg())).0 += 1;
    }
    fn show(&self) {
        for (k, (n, eg)) in &self.0 {
            println!("{n:>8}  {k}\n            {eg}");
        }
    }
}

fn parts(whole: &Said, one: &Said) -> Option<String> {
    if !whole.open.is_empty() { return None; }
    let short = |s: &Said| format!("{}/{:?}{}", s.pose.chars().take(60).collect::<String>(), s.meetings, if s.open.is_empty() {""} else {" OPEN"});
    if whole.meetings != one.meetings { return Some(format!("ANSWER box {} member {}", short(whole), short(one))); }
    if !one.open.is_empty() { return Some(format!("MEMBER OPEN box {} member {}", short(whole), short(one))); }
    if whole.record != one.record { return Some(format!("RECORD box {} member {}", short(whole), short(one))); }
    None
}

fn secs() -> std::time::Duration {
    std::time::Duration::from_secs(std::env::var("PROBE_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(5))
}

#[test]
fn probe_lines() {
    let mut r = test_utils::fuzz::start("review-lines");
    let (mut n, mut closed, mut shown) = (0, 0, 0);
    let mut t = Tally(Default::default());
    let go = std::time::Instant::now();
    while go.elapsed() < secs() {
        n += 1;
        let l = draw_line(&mut r);
        let whole = line(&l, boxed(&l.p, &l.h));
        closed += usize::from(whole.open.is_empty());
        for _ in 0..4 {
            let q = member(&mut r, &l.p, &l.h);
            let one = line(&l, q);
            for (who, s) in [("box", &whole), ("member", &one)] {
                if clear(s) && s.open.is_empty() {
                    shown += 1;
                    let d = least(&l, q);
                    if d == 0.0 { t.add(format!("FALSE CLEAR {who}"), || format!("{l:?} at {q:?}")); }
                    else if d < 0.99 * band().zero() { t.add(format!("clear within zero {who}"), || format!("{d:e} {l:?} at {q:?} {s:?}")); }
                    else if d < 0.99 * band().escalate() { t.add(format!("clear within K-eps {who}"), || format!("{d:e} {l:?} at {q:?} {s:?}")); }
                }
            }
            if let Some(k) = parts(&whole, &one) { t.add(k, || format!("{l:?} at {q:?}\n   box {whole:?}\n   one {one:?}")); }
        }
    }
    println!("{n} boxes, {closed} closed, {shown} clear readings");
    t.show();
}

/// `(off, tilt y, tilt z)` of a plane beside the oval `x = 1` of the torus (2, 0.7).
fn spiric<T: geom_brep::ScalarLanes>(q: [T; 6], span: (f64, f64)) -> Said {
    let t = T::from_f64;
    let oval = Curve3::spiric(Point3::origin(), Vec3::unit_z(), Vec3::unit_x(),
        geom::RingTorus::fixture(2.0, 0.7, Tol::witness()), 1.0, band()).unwrap()
        .fixture_at(geom_core::lift::Embed);
    let n = Vec3::new(q[3], q[4], q[5]);
    let n = n * (T::one() / n.norm());
    let seed = if span.0.is_nan() { Vec3::unit_y() } else { Vec3::new(t(0.31), t(0.47), t(-0.82)) };
    let u = seed - n * seed.dot(n);
    let u = u * (T::one() / u.norm());
    let s = Surface::Plane { frame: geom::Frame::new(Point3::new(q[0], q[1], q[2]), n, u) };
    read(&oval, (t(span.0), t(span.1)), &s)
}

fn oval() -> Curve3<f64> {
    Curve3::spiric(Point3::origin(), Vec3::unit_z(), Vec3::unit_x(),
        geom::RingTorus::fixture(2.0, 0.7, Tol::witness()), 1.0, band()).unwrap()
}

#[test]
fn probe_spirics() {
    let mut r = test_utils::fuzz::start("review-spirics");
    let c = oval();
    let e = band().escalate();
    let (mut n, mut closed, mut shown) = (0, 0, 0);
    let mut t = Tally(Default::default());
    let go = std::time::Instant::now();
    while go.elapsed() < secs() {
        n += 1;
        let a = [-3.0, r.range(-3.0, 2.0), 0.3][r.below(3)];
        let span = (a, a + [6.0, 1.0, 0.1, 1e-3][r.below(4)] * r.range(0.8, 1.0));
        // A plane through a point of the carrier (an end, the middle, anywhere on
        // the turn), or through its tangent line there, `off` along the normal.
        let v = [span.0, span.1, 0.5 * (span.0 + span.1), r.range(-3.1, 3.1)][r.below(4)];
        let p = c.eval(v);
        let lean = [0.0, 0.3 * e, e, 2.0 * e, 1e-6, 1e-3, 0.3, 1.0, 1e3][r.below(9)] * r.range(0.8, 1.2);
        let tan = c.deriv(v);
        let side = Vec3::unit_x().cross(tan).normalize();
        let phi = r.range(0.0, 6.3);
        let w = if r.below(2) == 0 { side } else { Vec3::new(0.0, phi.cos(), phi.sin()) };
        let nn = (Vec3::unit_x() + w * lean).normalize();
        let base = p + nn * size(&mut r);
        let pose = [base.x, base.y, base.z, nn.x, nn.y, nn.z];
        let mut h = [0.0; 6];
        for _ in 0..1 + r.below(2) { h[r.below(6)] = width(&mut r); }
        let whole = spiric(boxed(&pose, &h), span);
        closed += usize::from(whole.open.is_empty());
        for _ in 0..3 {
            let q = member(&mut r, &pose, &h);
            let one = spiric(q, span);
            for (who, s) in [("box", &whole), ("member", &one)] {
                if clear(s) && s.open.is_empty() {
                    shown += 1;
                    let nq = Vec3::new(q[3], q[4], q[5]).normalize();
                    let o = Point3::new(q[0], q[1], q[2]);
                    let hs = (0..=400).map(|i| (c.eval(span.0 + (span.1 - span.0) * f64::from(i) / 400.0) - o).dot(nq));
                    let (lo, hi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
                    let d = if lo * hi <= 0.0 { 0.0 } else { lo.abs().min(hi.abs()) };
                    let key = if d == 0.0 { "FALSE CLEAR" } else if d < 0.99 * band().zero() { "clear within zero" } else if d < 0.99 * e { "clear within K-eps" } else { continue };
                    t.add(format!("{key} {who}"), || format!("{d:e} {pose:?} {h:?} {span:?} at {q:?} {s:?}"));
                }
            }
            if let Some(k) = parts(&whole, &one) { t.add(k, || format!("{pose:?} {h:?} {span:?} at {q:?}\n   box {whole:?}\n   one {one:?}")); }
        }
    }
    println!("{n} boxes, {closed} closed, {shown} clear readings");
    t.show();
}

/// **A touch past the run's end**: a line a metre long, nearly a generator,
/// that touches the wall far past its start and stands `1.5` to `2.4 Kε` off it
/// over the run, leaning by `1.5 Kε` in all.
#[test]
fn probe_touch_past() {
    let e = band().escalate();
    for depth in [1.5, 1.7, 1.75, 1.8, 2.0, 2.2, 2.4, 2.6] {
        let s = (2.0 * depth * e).sqrt();
        let l = Line { p: [1.0, s, 0.0, 0.0, 1.5 * e, 1.0], h: [0.0, 0.05 * s, 0.0, 0.0, 0.0, 0.0], len: 1.0, r: 1.0, axis: [0.0, 0.0, 1.0], at: [0.0; 3] };
        println!("depth {depth} Kε:\n  one {:?}\n  box {:?}", line(&l, l.p), line(&l, boxed(&l.p, &l.h)));
    }
}

/// One line per seeded pose, to compare two trees by `diff`.
#[test]
fn probe_dump() {
    let Ok(path) = std::env::var("PROBE_DUMP") else { return };
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut r = test_utils::fuzz::start("review-dump");
    let brief = |s: &Said| format!("{}|{:?}|{}", s.pose.split('{').next().unwrap(), s.meetings, s.open.len());
    for i in 0..60_000 {
        let l = draw_line(&mut r);
        let q = member(&mut r, &l.p, &l.h);
        writeln!(out, "L{i} one {} ;; box {} ;; {l:?} at {q:?}", brief(&line(&l, q)), brief(&line(&l, boxed(&l.p, &l.h)))).unwrap();
    }
}

/// The ray lane: a box of rays and its members.
#[test]
fn probe_rays() {
    use geom_brep::curve_face::line_quadric::{line_wall_roots, WallRoots};
    fn cast<T: geom_brep::ScalarLanes>(x: f64, dx: T, reach: f64) -> (String, Vec<(String, Sign)>, usize) {
        let ray = geom::Line {
            origin: Point3::new(T::from_f64(x), T::zero(), T::zero()),
            dir: geom_core::UnitVec3::squared(Vec3::new(dx, T::zero(), T::one())),
        };
        let wall = geom::Line { origin: Point3::origin(), dir: geom_core::UnitVec3::squared(Vec3::unit_z()) };
        let b = geom_core::k_stats::Bracket::open();
        let got = line_wall_roots(ray, wall, T::one(), T::from_f64(reach), band());
        let log = b.finish();
        let name = match got { Ok(WallRoots::AxisParallel) => "AxisParallel", Ok(WallRoots::Tangent) => "Tangent", Ok(WallRoots::Miss) => "Miss", Ok(WallRoots::Two(_)) => "Two", Err(_) => "refused" };
        (name.into(), log.verdicts.iter().map(|v| (format!("{:?}", v.predicate), v.sign)).collect(), log.escalations.len())
    }
    for x in [1.5, 0.5] {
        println!("x = {x}: box {:?}", cast(x, Interval::from_bounds(-1e-5, 1e-5), 1.0));
        for dx in [0.0, 5e-9, 1e-5, -1e-5] {
            println!("   member {dx:e}: {:?}", cast(x, dx, 1.0));
        }
    }
}

/// **RED at 18d0d02b (minor)**: a line that touches the wall past its run. The
/// clearance is open over the box, `Tangent` drops it as `Meets`, and a member
/// stands clear by it: the box refuses with nothing open, the member is `Apart`.
#[test]
fn a_touch_past_the_run_does_not_speak_for_the_run() {
    let e = band().escalate();
    // The touch `s` along the tangent before the run, the run `2.4 Kε` long
    // across the axis: its middle stands `s²/2r` off the wall.
    let mut wrong = Vec::new();
    for lean in [0.5, 1.0, 1e3] {
        let rate: f64 = lean / f64::hypot(1.0, lean);
        for depth in [2.1, 2.15, 2.18, 2.2, 2.22, 2.25, 2.3] {
            let s = (2.0 * depth * e).sqrt();
            let l = Line {
                p: [1.0, s, 0.0, 0.0, lean, 1.0],
                h: [0.02 * e, 0.0, 0.0, 0.0, 0.0, 0.0],
                len: 2.4 * e / rate, r: 1.0, axis: [0.0, 0.0, 1.0], at: [0.0; 3],
            };
            let whole = line(&l, boxed(&l.p, &l.h));
            for k in [-1.0, 1.0] {
                let mut q = l.p;
                q[0] += k * l.h[0];
                let one = line(&l, q);
                if let Some(what) = parts(&whole, &one) { wrong.push(format!("{lean} {depth} {k}: {what}")); }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
