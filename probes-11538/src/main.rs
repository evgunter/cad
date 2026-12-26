//! Review probe for PR 11538. Each stdin line is a case (key=value); each
//! is built, moved, and held to a reference by quadrature and to points
//! placed by the walls' own closed forms, none of which is kernel code.
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};
use std::io::BufRead;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, SolidContainment};

type V = [f64; 3];
fn add(a: V, b: V, s: f64) -> V { [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

struct Case(HashMap<String, String>);
impl Case {
    fn f(&self, k: &str, d: f64) -> f64 { self.0.get(k).map_or(d, |v| v.parse().unwrap()) }
    fn s(&self, k: &str, d: &str) -> String { self.0.get(k).cloned().unwrap_or_else(|| d.into()) }
}

/// A tool: axis through `c` along `d`, frame (u, v); radius r + k s at s;
/// from s0 to s1 (material of the tool).
#[derive(Clone)]
struct Tool { c: V, d: V, u: V, v: V, r: f64, k: f64, s0: f64, s1: f64, spin: f64, n: usize, about: f64, off: f64, zc: f64 }
/// The outer: radius R - K z over |z| <= H.
#[derive(Clone, Copy)]
struct Outer { r: f64, k: f64, h: f64 }
impl Outer {
    fn inset(self, t: f64, ends: f64) -> Outer { Outer { r: self.r - t * self.k.hypot(1.0), k: self.k, h: self.h - ends } }
    fn vol(self) -> f64 { let (a, b) = (self.r + self.k * self.h, self.r - self.k * self.h); PI * 2.0 * self.h * (a * a + a * b + b * b) / 3.0 }
    /// Signed distance-like: positive inside.
    fn side(self, p: V) -> f64 { (((self.r - self.k * p[2]) - p[0].hypot(p[1])) / self.k.hypot(1.0)).min(self.h - p[2].abs()) }
    /// Parameters of the lateral wall along p + s q.
    fn chord(self, p: V, q: V) -> Option<(f64, f64)> {
        let (a0, a1) = (self.r - self.k * p[2], -self.k * q[2]);
        let a = q[0] * q[0] + q[1] * q[1] - a1 * a1;
        let b = p[0] * q[0] + p[1] * q[1] - a0 * a1;
        let c = p[0] * p[0] + p[1] * p[1] - a0 * a0;
        let disc = b * b - a * c;
        if disc <= 0.0 || a <= 0.0 { return None; }
        Some(((-b - disc.sqrt()) / a, (-b + disc.sqrt()) / a))
    }
}
impl Tool {
    fn grown(&self, t: f64, cut: bool, ends: f64) -> Tool {
        let mut g = self.clone();
        let w = t * self.k.hypot(1.0);
        if cut { g.r += w; g.s0 -= ends; g.s1 += ends } else { g.r -= w; g.s0 += ends; g.s1 -= ends }
        g
    }
    fn side(&self, p: V) -> f64 {
        let q = add(p, self.c, -1.0);
        let s = dot(q, self.d);
        let rho = dot(q, self.u).hypot(dot(q, self.v));
        ((self.r + self.k * s - rho) / self.k.hypot(1.0)).min(s - self.s0).min(self.s1 - s)
    }
    /// Volume of the tool inside `o`'s wall (cut) or outside it (boss).
    /// Lines through the tool's own apex (or parallel), over the disc.
    fn share(&self, o: Outer, cut: bool) -> Option<f64> {
        let (nr, na) = (96, 1536);
        let mut sum = 0.0;
        for i in 0..nr {
            // Gauss-Chebyshev-like: midpoint in a smooth substitution.
            let x = (i as f64 + 0.5) / nr as f64;
            let (rho, w) = gauss(i, nr);
            let _ = x;
            let rho = rho * self.r;
            for j in 0..na {
                let th = 2.0 * PI * (j as f64 + 0.5) / na as f64;
                let (s, c) = th.sin_cos();
                let e = add([c * self.u[0], c * self.u[1], c * self.u[2]], self.v, s);
                let p = add(self.c, e, rho);
                let q = add(self.d, e, self.k * rho / self.r);
                let (a, b) = o.chord(p, q)?;
                let f = |s: f64| { let k = self.k / self.r; if k == 0.0 { s } else { ((1.0 + k * s).powi(3)) / (3.0 * k) } };
                let len = if cut { f(b.min(self.s1)) - f(a.max(self.s0)) } else if self.s0 > a { f(self.s1) - f(b) } else { f(self.s1) - f(b) + f(a) - f(self.s0) };
                sum += len * rho * w * self.r * 2.0 * PI / na as f64;
            }
        }
        Some(sum)
    }
}
/// Gauss-Legendre node i of n on [0, 1].
fn gauss(i: usize, n: usize) -> (f64, f64) {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    T.get_or_init(|| (0..n).map(|i| {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 0.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n { let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64; p0 = p1; p1 = p2; }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            x -= p1 / dp;
        }
        (0.5 * (1.0 - x), 1.0 / ((1.0 - x * x) * dp * dp))
    }).collect())[i]
}

fn placed(b: &Body<f64>, m: Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = geom_core::test_support::rigid(&m, tol);
    finished("placed", topo::transform_rigid(b, &m).unwrap(), tol)
}
fn rot(axis: Vec3<f64>, by: f64) -> Affine3<f64> { Affine3::rotation_about_axis(Point3::origin(), axis, by) }

/// A rod or frustum about z, radius r + k z over [a, b], with n seams.
fn rod(r: f64, k: f64, a: f64, b: f64, n: usize) -> Body<f64> {
    let tol = Tol::witness();
    if k == 0.0 && n > 1 {
        let bulge = (2.0 * PI / n as f64 / 4.0).tan();
        let vs = (0..n).map(|i| { let th = PI + 2.0 * PI * i as f64 / n as f64;
            (if n == 2 { Point2::new(if i == 0 { -r } else { r }, 0.0) } else { Point2::new(r * th.cos(), r * th.sin()) }, bulge) }).collect();
        return prism_at(vs, a, b - a, tol);
    }
    let turn = vec![(0.0, a), (r + k * a, a), (r + k * b, b), (0.0, b)];
    let b = revolved_about_y(turn.into_iter().map(|(x, y)| (Point2::new(x, y), 0.0)).collect(), sweep::Revolution::Full, tol);
    // y -> z
    (*placed(&b, rot(Vec3::unit_x(), FRAC_PI_2))).clone()
}

struct Setup { outer: Outer, tools: Vec<Tool>, cut: bool, pose: Affine3<f64>, sr: f64, nr: usize }

fn setup(c: &Case) -> Setup {
    let mm = 1e-3;
    let outer = Outer { r: c.f("R", 10.0) * mm, k: c.f("K", 0.0), h: c.f("H", 60.0) * mm };
    let cut = c.s("op", "cut") == "cut";
    let mut tools = vec![];
    for i in ["", "2", "3"] {
        let g = |k: &str, d: f64| c.f(&format!("{k}{i}"), d);
        if !i.is_empty() && !c.0.contains_key(&format!("r{i}")) { continue; }
        let deg = g("deg", 90.0).to_radians();
        let az = g("az", 0.0);
        let far = g("far", 60.0) * mm;
        let d0 = [deg.sin(), 0.0, deg.cos()];
        let u0 = [deg.cos(), 0.0, -deg.sin()];
        let v0 = [0.0, 1.0, 0.0];
        let tz = |p: V| { let (s, co) = az.sin_cos(); [co * p[0] - s * p[1], s * p[0] + co * p[1], p[2]] };
        let (off, zc) = (g("off", 0.0) * mm, g("z", 0.0) * mm);
        let ctr = add(tz([0.0, off, 0.0]), [0.0, 0.0, 1.0], zc);
        tools.push(Tool { c: ctr, d: tz(d0), u: tz(u0), v: tz(v0), r: g("r", 1.5) * mm, k: g("k", 0.0),
            s0: g("from", -far / mm) * mm, s1: far, spin: g("sh", 0.0), n: g("nh", 2.0) as usize, about: az, off, zc });
    }
    let p = c.f("pose", 0.0);
    let pose = if p == 0.0 { Affine3::translation(Vec3::new(0.0, 0.0, 0.0)) } else {
        Affine3::translation(Vec3::new(0.013 * p.sin(), -0.007 * p, 0.031 * p.cos()))
            * rot(Vec3::new(1.0, 0.0, 0.0), 0.7 * p) * rot(Vec3::new(0.0, 1.0, 0.0), 1.9 * p) * rot(Vec3::new(0.0, 0.0, 1.0), 2.3 * p) };
    Setup { outer, tools, cut, pose, sr: c.f("sr", 0.0), nr: c.f("nr", 2.0) as usize }
}

fn build(s: &Setup) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let o = placed(&rod(s.outer.r, -s.outer.k, -s.outer.h, s.outer.h, s.nr), rot(Vec3::unit_z(), s.sr));
    let mut body = o;
    for t in &s.tools {
        let m = Affine3::translation(Vec3::new(0.0, 0.0, t.zc)) * rot(Vec3::unit_z(), t.about)
            * Affine3::translation(Vec3::new(0.0, t.off, 0.0)) * rot(Vec3::unit_y(), t.d_angle()) * rot(Vec3::unit_z(), t.spin);
        let tool = placed(&rod(t.r, t.k, t.s0, t.s1, t.n), m);
        let got = if s.cut { topo::subtract(&body, &tool, tol) } else { topo::union(&body, &tool, tol) };
        body = match got { Ok(BooleanResult::Body(u)) => u.body, o => return Err(format!("{o:?}").chars().take(160).collect()) };
    }
    Ok(placed(&body, s.pose))
}
impl Tool { fn d_angle(&self) -> f64 { self.d[0].hypot(self.d[1]).atan2(self.d[2]) } }

/// Volume with the outer's wall moved in by `a`, its ends by `e`, the
/// tools' walls by `b` and their ends by `be` (into the material).
fn want(s: &Setup, a: f64, e: f64, b: f64, be: f64) -> Option<f64> {
    let o = s.outer.inset(a, e);
    let mut v = o.vol();
    for t in &s.tools {
        let g = t.grown(b, s.cut, be);
        let x = g.share(o, s.cut)?;
        v += if s.cut { -x } else { x };
    }
    Some(v)
}
fn material(s: &Setup, a: f64, e: f64, b: f64, be: f64, p: V) -> f64 {
    let o = s.outer.inset(a, e).side(p);
    s.tools.iter().fold(o, |m, t| { let g = t.grown(b, s.cut, be).side(p); if s.cut { m.min(-g) } else { m.max(g) } })
}

struct Rng(u64);
impl Rng { fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }

/// Points about the loops of the moved walls, half of them at the tips.
fn points(s: &Setup, a: f64, b: f64, n: usize) -> Vec<V> {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut out = vec![];
    let o = s.outer.inset(a, 0.0);
    while out.len() < n {
        let t = &s.tools[(r.f() * s.tools.len() as f64) as usize].grown(b, s.cut, 0.0);
        let th = if r.f() < 0.5 { (if r.f() < 0.5 { 0.0 } else { PI }) + 0.3 * (r.f() - 0.5) } else { 2.0 * PI * r.f() };
        let e = add([th.cos() * t.u[0], th.cos() * t.u[1], th.cos() * t.u[2]], t.v, th.sin());
        let p = add(t.c, e, t.r);
        let q = add(t.d, e, t.k);
        let Some((x, y)) = o.chord(p, q) else { continue };
        let at = if t.s0 > x || r.f() < 0.5 { y } else { x };
        let w = 1.5 * a.abs().max(b.abs()).max(2e-4);
        let mut c = add(p, q, at);
        for v in &mut c { *v += w * (2.0 * r.f() - 1.0); }
        out.push(c);
    }
    out
}

fn short(e: impl std::fmt::Display) -> String { let s = e.to_string().replace('\n', " "); s.chars().take(420).collect() }

fn holds(s: &Setup, out: &AtRestBody<f64>, want: f64, inside: impl Fn(V) -> f64, pts: &[V], label: &str) -> String {
    let tol = Tol::witness();
    let mut msg = format!("{label}:");
    if let Err(e) = topo::validate_geometric(out, tol) { msg += &format!(" TIER3-RED {}", format!("{e:?}").chars().take(200).collect::<String>()); }
    let read = topo::mass_properties(out, tol, topo::test_support::pinned_resolution(tol));
    match read { Ok(m) => { let e = m.enclosure; let rel = (e.volume - want) / want;
            let bad = (e.volume - want).abs() > e.volume_pad + 1e-7 * want;
            msg += &format!(" {} rel={rel:.1e}", if bad { "VOLUME-WRONG" } else { "vol-ok" }); }
        Err(e) => msg += &format!(" no-volume {e:?}") }
    let band = Band::linear(tol).unwrap();
    let (mut wrong, mut unread, mut asked) = (0, 0, 0);
    for &p in pts {
        let m = inside(p);
        if m.abs() < 2e-6 { continue; }
        asked += 1;
        let q = s.pose.transform_point(Point3::new(p[0], p[1], p[2]));
        match topo::point_in_solid(out, q, band, tol) {
            Ok(SolidContainment::In) if m > 0.0 => {}
            Ok(SolidContainment::Out) if m < 0.0 => {}
            Ok(_) => wrong += 1,
            Err(_) => unread += 1,
        }
    }
    msg + &format!(" pts={asked} {}unread={unread}", if wrong > 0 { format!("POINTS-WRONG={wrong} ") } else { String::new() })
}

fn run(c: &Case) -> String {
    let s = setup(c);
    let tol = Tol::witness();
    let t = c.f("t", 0.5) * 1e-3;
    let body = match build(&s) { Ok(b) => b, Err(e) => return format!("NO-OPERAND {e}") };
    let n = c.f("pts", 40.0) as usize;
    let mode = c.s("mode", "shell");
    let mut msg = String::new();
    if let Some(v) = want(&s, 0.0, 0.0, 0.0, 0.0) {
        let got = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).map(|m| m.enclosure.volume).unwrap_or(f64::NAN);
        if ((got - v) / v).abs() > 1e-6 || got.is_nan() { msg += &format!("[OPERAND-OFF rel={:.1e}] ", (got - v) / v); }
    } else { msg += "[no reference] "; }
    let one = |body: &AtRestBody<f64>, label: &str| -> String {
        let at = Instant::now();
        if mode == "shell" || mode == "open" {
            let open: Vec<_> = if mode == "open" { body.faces().map(|(k, _)| k).filter(|k| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { .. }))).collect() } else { vec![] };
            let got = topo::shell_open(body, t, &open, tol, WorkAllowance::ONE);
            let ms = at.elapsed().as_millis();
            let e = if mode == "open" { 0.0 } else { t };
            match got {
                Err(e) => format!("{label}: REFUSES ({ms}ms) {}", short(e)),
                Ok(out) => {
                    let (Some(v0), Some(v1)) = (want(&s, 0.0, 0.0, 0.0, 0.0), want(&s, t, e, t, e)) else { return format!("{label}: BUILDS, NO REFERENCE") };
                    let f = |p: V| material(&s, 0.0, 0.0, 0.0, 0.0, p).min(-material(&s, t, e, t, e, p));
                    format!("BUILDS ({ms}ms) {}", holds(&s, &out.body, v0 - v1, f, &points(&s, t, t, n), label))
                }
            }
        } else {
            // One wall alone: the outer's ("wall") or the first tool's ("hole"), by d outward of the material.
            // A chart moves along its own normal, out of a hole's axis.
            let d = if mode == "wall" { -t } else { t };
            let want_r = if mode == "wall" { s.outer.r } else { s.tools[0].r };
            let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(|k| match body.face_surface(*k) {
                Ok(geom::Surface::Cylinder { radius, .. }) => (radius.get() - want_r).abs() < 1e-9, _ => false }).collect();
            let mut b: Body<f64> = (**body).clone();
            let got = topo::replace_faces_offset(&mut b, &faces, d, tol, WorkAllowance::ONE);
            let ms = at.elapsed().as_millis();
            match got {
                Err(e) => format!("{label}: REFUSES ({ms}ms) {}", short(e)),
                Ok(_) => {
                    let (a, h) = if mode == "wall" { (t, 0.0) } else { (0.0, t) };
                    let out = match catch_unwind(AssertUnwindSafe(|| finished("moved", b, tol))) { Ok(o) => o, Err(_) => return format!("{label}: BUILDS, NOT-FINISHED") };
                    let Some(v) = want(&s, a, 0.0, h, 0.0) else { return format!("{label}: BUILDS, NO REFERENCE") };
                    format!("BUILDS ({ms}ms) {}", holds(&s, &out, v, |p| material(&s, a, 0.0, h, 0.0, p), &points(&s, a, h, n), label))
                }
            }
        }
    };
    msg += &one(&body, "native");
    if c.f("step", 0.0) == 1.0 {
        msg += " || ";
        match step_export::step_string(&body, &step_export::StepOptions::default(), tol) {
            Err(e) => msg += &format!("step: NO-EXPORT {e:?}"),
            Ok(text) => match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
                Ok(step_import::StepImport::Solid { body, .. }) => msg += &one(&body, "step"),
                Ok(_) => msg += "step: NO-SOLID",
                Err(e) => msg += &format!("step: NO-IMPORT {}", short(e.render())),
            },
        }
    }
    msg
}

fn main() {
    let cases: Vec<String> = std::io::stdin().lock().lines().map(|l| l.unwrap()).filter(|l| !l.trim().is_empty() && !l.starts_with('#')).collect();
    let jobs: usize = std::env::args().nth(1).map_or(4, |a| a.parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    let next = AtomicUsize::new(0);
    let out = Mutex::new(());
    std::thread::scope(|sc| for _ in 0..jobs {
        std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, || loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(line) = cases.get(i) else { break };
            let c = Case(line.split_whitespace().map(|kv| { let (k, v) = kv.split_once('=').unwrap(); (k.to_string(), v.to_string()) }).collect());
            let r = catch_unwind(AssertUnwindSafe(|| run(&c))).unwrap_or_else(|p| format!("PANIC {}", p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(300).collect::<String>()));
            let _g = out.lock().unwrap();
            println!("{line} => {r}");
        }).unwrap();
    });
}
