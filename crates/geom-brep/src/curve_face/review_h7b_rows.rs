//! Second-round review probes: a line's run on a spheroid against its true
//! signed distance. They print; nothing here gates but what it asserts.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::expect_used)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;

use super::carrier_distance::{Run, RunReading, run_reading};
use super::cross;
use crate::curve_pair::Span;

const SHAPES: [(f64, f64); 10] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
    (1.0, 1000.0),
    (0.001, 1.0),
    (1000.0, 1.0),
    (1.0, 0.001),
];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn placed() -> Frame<f64> {
    let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    Frame::new(Point3::new(0.3, -0.2, 0.5), n, u)
}
fn home() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
/// The signed distance of `(rho, h)` from the ellipse, by bisection on the
/// foot's multiplier (Eberly).
fn truth((a, c): (f64, f64), rho: f64, h: f64) -> f64 {
    let (y0, y1) = (rho.abs(), h.abs());
    // e0 >= e1
    let ((e0, y0), (e1, y1)) = if a >= c { ((a, y0), (c, y1)) } else { ((c, y1), (a, y0)) };
    let inside = (y0 / e0).powi(2) + (y1 / e1).powi(2) < 1.0;
    let d = if y1 > 0.0 {
        if y0 > 0.0 {
            let (z0, z1) = (y0 / e0, y1 / e1);
            let r0 = (e0 / e1).powi(2);
            let n0 = r0 * z0;
            let (mut s0, mut s1) = (z1 - 1.0, if inside { 0.0 } else { n0.hypot(z1) - 1.0 });
            for _ in 0..1100 {
                let s = 0.5 * (s0 + s1);
                if s == s0 || s == s1 {
                    break;
                }
                let g = (n0 / (s + r0)).powi(2) + (z1 / (s + 1.0)).powi(2) - 1.0;
                if g > 0.0 {
                    s0 = s
                } else {
                    s1 = s
                }
            }
            let s = 0.5 * (s0 + s1);
            // The offsets p - foot, formed without a difference.
            ((y0 * s / (s + r0)).hypot(y1 * s / (s + 1.0))).abs()
        } else {
            (y1 - e1).abs()
        }
    } else {
        let (n, de) = (e0 * y0, e0 * e0 - e1 * e1);
        if n < de {
            let x = n / de;
            (e0 * x - y0).hypot(e1 * (1.0 - x * x).sqrt())
        } else {
            (y0 - e0).abs()
        }
    };
    if inside { -d } else { d }
}
fn signed(shape: (f64, f64), f: &Frame<f64>, p: Point3<f64>) -> f64 {
    let (x, y, z) = f.local(p);
    truth(shape, x.hypot(y), z)
}
/// The least signed distance over the run: convex along the line.
fn least(g: &impl Fn(f64) -> f64, (mut lo, mut hi): (f64, f64)) -> (f64, f64) {
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    let (a, b) = (lo, hi);
    for _ in 0..200 {
        let (m, n) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if g(m) < g(n) {
            hi = n
        } else {
            lo = m
        }
    }
    let t = 0.5 * (lo + hi);
    [a, b, t].into_iter().map(|t| (g(t), t)).fold((f64::INFINITY, 0.0), |x, y| if y.0 < x.0 { y } else { x })
}
fn at_height(g: &impl Fn(f64) -> f64, h: f64, (from, to): (f64, f64)) -> Option<f64> {
    let (mut lo, mut hi) = (from, to);
    if !(g(lo) < h && g(hi) > h) {
        return None;
    }
    for _ in 0..90 {
        let m = 0.5 * (lo + hi);
        if g(m) < h {
            lo = m
        } else {
            hi = m
        }
    }
    Some(hi)
}
fn word(r: &RunReading) -> &'static str {
    match r {
        RunReading::On => "on",
        RunReading::Off => "off",
        RunReading::EndInGap(_) => "end in gap",
        RunReading::Uncertified(_) => "undecided",
        RunReading::Unread => "unread",
        #[allow(unreachable_patterns)]
        _ => "other",
    }
}
fn surface(f: Frame<f64>, (a, c): (f64, f64)) -> Surface<f64> {
    Surface::Spheroid { frame: f, radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()) }
}

/// A chord through or close by the centre is no run on the wall.
#[test]
fn h7b_chords_by_the_centre() {
    let eps = band().zero();
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut g = Rng(77);
    for shape in SHAPES {
        for f in [home(), placed()] {
            let s = surface(f, shape);
            for by in [0.0, 1e-19, 1e-17, 1e-16, 1e-15, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-7, 1e-4] {
                for way in 0..6 {
                    let (dir, off) = match way {
                        0 => (f.axis(), f.u_ref()),
                        1 => (f.u_ref(), f.v_ref()),
                        2 => (f.u_ref(), f.axis()),
                        _ => {
                            let v = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)).normalize();
                            let w = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
                            (v, (w - v * w.dot(v)).normalize())
                        }
                    };
                    let line = geom::Line { origin: f.origin() + off * by, dir: UnitVec3::along(dir) };
                    let c = Curve3::line(line.origin, line.dir);
                    let q = |t: f64| signed(shape, &f, c.eval(t));
                    let far = 1.1 * shape.0.max(shape.1);
                    let (Some(t2), Some(t1)) = (at_height(&q, 0.0, (0.0, far)), at_height(&q, 0.0, (0.0, -far))) else { continue };
                    let read = run_reading(&s, &c, Run { root: t1, end: t2 }, band());
                    *t.entry(format!("off centre {by:e} run: {}", word(&read))).or_default() += 1;
                    if word(&read) == "on" {
                        *t.entry(format!("  on, shape {shape:?} by {by:e}")).or_default() += 1;
                    }
                    let kind = match cross(&Span::new(&c, (-far, t2)), &s, band()) {
                        Ok(x) => format!("{} meetings", x.meetings.len()),
                        Err(e) => format!("refused {}", e.windows.len()),
                    };
                    *t.entry(format!("off centre {by:e} cross: {kind}")).or_default() += 1;
                }
            }
        }
    }
    let _ = eps;
    for (k, n) in t {
        println!("{n:5} {k}");
    }
}

/// Runs of every sort against the true least distance.
#[test]
fn h7b_runs_against_the_true_distance() {
    let (eps, kk) = (band().zero(), band().escalate() / band().zero());
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut g = Rng(4242);
    let n: usize = std::env::var("H7B_N").ok().and_then(|x| x.parse().ok()).unwrap_or(4000);
    let mut shown = 0;
    let exact = |x: f64| Interval::from_bounds(x, x);
    for shape in SHAPES {
        for i in 0..n {
            let f = if i % 2 == 0 { home() } else { placed() };
            let s = surface(f, shape);
            // A point of the wall: anywhere, near the pole, near the equator.
            let v = match i % 5 {
                0 => std::f64::consts::FRAC_PI_2 * (1.0 - 10f64.powf(g.r(-9.0, -1.0))),
                1 => 10f64.powf(g.r(-9.0, -1.0)),
                2 => (shape.0 / shape.1).atan() * g.r(0.3, 3.0),
                _ => g.r(-1.55, 1.55),
            };
            let u = g.r(0.0, 6.28);
            let (p, nn) = (s.eval(u, v), s.normal(u, v));
            let east = f.axis().cross(nn).normalize();
            let turn = if i % 3 == 0 { [0.0, 1.5707963267948966][i / 3 % 2] } else { g.r(0.0, 6.28) };
            let flat = east * turn.cos() + nn.cross(east) * turn.sin();
            let slope = if i % 7 < 4 { 0.0 } else { 10f64.powf(g.r(-7.0, 0.0)) };
            let way = (flat + nn * slope).normalize();
            let depth = match i % 11 {
                0 => 0.0,
                1 => -0.5,
                _ => 10f64.powf(g.r(-1.0, 6.0)),
            };
            let c = Curve3::line(p - nn * (depth * eps), UnitVec3::along(way));
            let q = |t: f64| signed(shape, &f, c.eval(t));
            let far = 2.2 * shape.0.max(shape.1);
            let (low, mid) = least(&q, (-far, far));
            if low >= 0.0 {
                continue;
            }
            for (from, to, name) in [(-far, far, "over"), (-far, -far, "beside"), (far, -far, "over back"), (far, far, "beside back")] {
                let Some(root) = at_height(&q, 0.0, (mid, from)) else { continue };
                let h = [0.0, 0.3, 0.9, -0.3, -0.9][(g.u() * 5.0) as usize] * eps;
                let Some(end) = (if h == 0.0 || low < h { at_height(&q, h, (mid, to)) } else { None }) else { continue };
                let (m, _) = least(&q, (root, end));
                // Rounding of the probe's own reading.
                let round = 4e-16 * (1.0 + shape.0.max(shape.1)) / eps;
                let m = m / eps;
                if (m.abs() - 1.0).abs() < 0.04 + round || (m.abs() / kk - 1.0).abs() < 0.04 + round {
                    continue;
                }
                let want = if m > -1.0 { "ON" } else if m > -kk { "GAP" } else { "OFF" };
                let run = Run { root, end };
                let read = run_reading(&s, &c, run, band());
                *t.entry(format!("{shape:?} {name:6} true {want:3} read {}", word(&read))).or_default() += 1;
                let bad = match (want, word(&read)) {
                    ("ON", "off") | ("OFF", "on") | ("GAP", "on") => true,
                    _ => false,
                };
                if bad && shown < 40 {
                    shown += 1;
                    println!("BAD {shape:?} {name} v {v} slope {slope} depth {depth} least {m} read {read:?}");
                }
                // The box: exact, and widened by a stretch of the run.
                for w in [0.0, 1e-3 * (end - root).abs(), 1e-1 * (end - root).abs()] {
                    let lifted = s.fixture_at(geom_core::lift::Stated(&exact));
                    let carrier = c.fixture_at(geom_core::lift::Stated(&exact));
                    let boxed = Run { root: Interval::from_bounds(root - w, root + w), end: exact(end) };
                    let read = run_reading(&lifted, &carrier, boxed, band());
                    *t.entry(format!("box {} true {want:3} read {}", if w == 0.0 { "exact" } else { "wide " }, word(&read))).or_default() += 1;
                    // A held root is on the surface wherever it is enclosed.
                    if (want == "ON" && word(&read) == "off") || (want != "ON" && word(&read) == "on") {
                        if shown < 40 {
                            shown += 1;
                            println!("BADBOX {shape:?} {name} w {w} least {m} v {v} slope {slope} depth {depth} {read:?}");
                        }
                        *t.entry("BADBOX".into()).or_default() += 1;
                    }
                }
            }
        }
    }
    for (k, n) in t {
        println!("{n:6} {k}");
    }
}

/// `beside_spheroid`'s plane is never above the true signed distance.
#[test]
fn h7b_height_is_no_more_than_the_distance() {
    let mut g = Rng(99);
    for shape in SHAPES {
        let f = home();
        let radii = geom::SpheroidRadii::fixture(shape.0, shape.1, Tol::witness());
        let (mut worst, mut at, mut wd) = (f64::NEG_INFINITY, (0.0, 0.0), 0.0f64);
        for i in 0..200_000 {
            let k = if i % 2 == 0 { g.r(0.0, 1.5) } else { 10f64.powf(g.r(-6.0, 0.2)) };
            let th = if i % 3 == 0 { 10f64.powf(g.r(-6.0, 0.0)) } else { g.r(0.0, 1.5708) };
            let (rho, h) = (k * shape.0 * th.cos(), k * shape.1 * th.sin());
            let p = f.origin() + f.u_ref() * rho + f.axis() * h;
            let (dist, foot, n) = geom::cover::beside_spheroid(f, radii, p);
            let d = truth(shape, rho, h);
            let over = (p - foot).dot(n) - d;
            if over > worst {
                worst = over;
                at = (rho / shape.0, h / shape.1);
            }
            wd = wd.max(if d.abs() < 0.5 * radii.least_curvature_radius() { (dist - d).abs() / d.abs().max(1e-12) } else { 0.0 });
        }
        println!("{shape:?}: height over the distance by at most {worst:e} at {at:?}; distance off by {wd:.4} of itself near the wall");
    }
}

/// Whole chords through points anywhere inside: where one is read as a run.
#[test]
fn h7b_deep_chords() {
    let mut g = Rng(5150);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut far_on: BTreeMap<String, f64> = BTreeMap::new();
    for shape in SHAPES.into_iter().chain([(1.0, 1.0)]) {
        let name = if shape == (1.0, 1.0) { "SPHERE".to_string() } else { format!("{shape:?}") };
        for i in 0..std::env::var("H7B_N").ok().and_then(|x| x.parse().ok()).unwrap_or(1000usize) {
            let f = if i % 2 == 0 { home() } else { placed() };
            let s = if shape == (1.0, 1.0) {
                Surface::Sphere { frame: f, radius: geom::Radius::fixture(1.0, Tol::witness()) }
            } else {
                surface(f, shape)
            };
            let small = |g: &mut Rng| if g.u() < 0.5 { 10f64.powf(g.r(-19.0, 0.0)) } else { g.r(0.0, 0.9) };
            let (r, h, u) = (0.7 * shape.0 * small(&mut g), 0.7 * shape.1 * small(&mut g), g.r(0.0, 6.28));
            let p = f.origin() + (f.u_ref() * u.cos() + f.v_ref() * u.sin()) * r + f.axis() * h;
            let way = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)).normalize();
            let c = Curve3::line(p, UnitVec3::along(way));
            let q = |t: f64| signed(shape, &f, c.eval(t));
            let far = 2.2 * shape.0.max(shape.1);
            let (Some(t2), Some(t1)) = (at_height(&q, 0.0, (0.0, far)), at_height(&q, 0.0, (0.0, -far))) else { continue };
            let (low, at) = least(&q, (t1, t2));
            if low > -100.0 * band().zero() {
                continue;
            }
            let read = run_reading(&s, &c, Run { root: t1, end: t2 }, band());
            *t.entry(format!("{name:14} {}", word(&read))).or_default() += 1;
            if word(&read) != "off" {
                let (x, y, z) = f.local(c.eval(at));
                let k = (x.hypot(y) / shape.0).hypot(z / shape.1);
                let e = far_on.entry(format!("{name} {}", word(&read))).or_default();
                *e = e.max(k);
            }
        }
    }
    for (k, n) in t {
        println!("{n:6} {k}");
    }
    println!("furthest from the centre, in the image's radii: {far_on:?}");
}

/// The least input of a chord read as a run: along `u`, `by` off the centre
/// along `v`, from wall to wall; and the edge that ends there.
#[test]
fn h7b_one_chord() {
    for shape in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0), (1.0, 0.001)] {
        let s = surface(home(), shape);
        for by in [1e-17, 1e-13, 1e-12, 1e-11, 1.5e-11, 2e-11, 2.5e-11, 3e-11, 5e-11, 1e-10, 1e-9] {
            let c = Curve3::line(Point3::new(0.0, by, 0.0), UnitVec3::along(Vec3::unit_x()));
            let a = shape.0;
            let run = run_reading(&s, &c, Run { root: -a, end: a }, band());
            let met = cross(&Span::new(&c, (-1.5 * a, a)), &s, band()).map(|x| x.meetings.len()).map_err(|e| e.windows.len());
            let met2 = cross(&Span::new(&c, (-1.5 * a, 1.5 * a)), &s, band()).map(|x| x.meetings.len()).map_err(|e| e.windows.len());
            println!("{shape:?} off the centre by {by:e}: run {}, edge ending on the wall {met:?}, edge through {met2:?}", word(&run));
        }
    }
    let ball = Surface::Sphere { frame: home(), radius: geom::Radius::fixture(1.0, Tol::witness()) };
    for by in [0.0, 1e-17, 1e-12, 1e-11] {
        let c = Curve3::line(Point3::new(0.0, by, 0.0), UnitVec3::along(Vec3::unit_x()));
        println!("SPHERE by {by:e}: run {}, {:?}", word(&run_reading(&ball, &c, Run { root: -1.0, end: 1.0 }, band())), cross(&Span::new(&c, (-1.5, 1.0)), &ball, band()).map(|x| x.meetings.len()).map_err(|e| e.windows.len()));
    }
}
