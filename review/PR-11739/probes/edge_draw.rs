// Review probe: one draw of posed walls and printed edges, put to `analytic_pair`.
// Included by build.rs as a test module on both trees, so both answer the same cases.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::*;
use geom::{ConeSlope, Frame, Radius, RingTorus};
use geom_core::{RigidMotion, Size, Tol};

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    pub fn k(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
    pub fn sign(&mut self) -> f64 { if self.u() < 0.5 { -1.0 } else { 1.0 } }
}
pub type V = Vec3<f64>;
pub fn v(x: f64, y: f64, z: f64) -> V { Vec3::new(x, y, z) }
pub fn pt(a: V) -> Point3<f64> { Point3::origin() + a }

/// A wall as numbers, so it can be moved.
#[derive(Clone, Copy, Debug)]
pub enum W { Pl, Cy(f64), Co(f64), Sp(f64), To(f64, f64) }
#[derive(Clone, Copy, Debug)]
pub struct Wall { pub w: W, pub o: V, pub z: V }
impl Wall {
    pub fn surface(&self) -> Surface<f64> {
        let tol = Tol::witness();
        let z = UnitVec3::squared(self.z);
        let (x, _) = z.orthonormal_basis();
        let frame = Frame::of_motion(&RigidMotion::squared_about_stated(pt(self.o), z, x));
        match self.w {
            W::Pl => Surface::Plane { frame },
            W::Cy(r) => Surface::Cylinder { frame, radius: Radius::fixture(r, tol) },
            W::Co(h) => Surface::Cone { frame, slope: ConeSlope::fixture_half_angle(h) },
            W::Sp(r) => Surface::Sphere { frame, radius: Radius::fixture(r, tol) },
            W::To(a, r) => Surface::Torus { frame, ring: RingTorus::fixture(a, r, tol) },
        }
    }
    /// Signed distance (exact but for a cone near its apex) and unit normal.
    pub fn sd(&self, p: V) -> (f64, V) {
        let z = self.z.normalize();
        let d = p - self.o;
        let h = d.dot(z);
        let rad = d - z * h;
        let rho = rad.norm();
        let e = if rho > 0.0 { rad * (1.0 / rho) } else { v(0.0, 0.0, 0.0) };
        match self.w {
            W::Pl => (h, z),
            W::Cy(r) => (rho - r, e),
            W::Sp(r) => (d.norm() - r, d.normalize()),
            W::Co(a) => {
                let s = if h >= 0.0 { 1.0 } else { -1.0 };
                (rho * a.cos() - h.abs() * a.sin(), e * a.cos() - z * (s * a.sin()))
            }
            W::To(r0, r) => {
                let q = e * (rho - r0) + z * h;
                (q.norm() - r, q.normalize())
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Print { L(V, V), C(V, V, f64) }

fn rod_line(at: V, z: V) -> Print { Print::L(at, z) }
const Z: V = V { x: 0.0, y: 0.0, z: 1.0 };
const X: V = V { x: 1.0, y: 0.0, z: 0.0 };
const O: V = V { x: 0.0, y: 0.0, z: 0.0 };
fn w(w: W, o: V, z: V) -> Wall { Wall { w, o, z } }

pub const KINDS: usize = 26;
/// An exact pose: two walls and the curve they share there.
pub fn pose(k: usize, g: &mut Rng) -> (&'static str, Wall, Wall, Print) {
    let r = g.r(0.05, 1.0);
    let q = g.r(0.05, 1.0);
    let bend = |ring: f64, az: f64, t: f64| {
        let d = v(az.cos(), az.sin(), 0.0);
        w(W::To(ring, t), d * ring, Z.cross(d))
    };
    let ring = |g: &mut Rng, t: f64| t * g.r(1.2, 8.0);
    let c = |h: f64, rad: f64| Print::C(Z * h, Z, rad);
    match k {
        0 => ("plane-cyl", w(W::Pl, X * r + Z, X), w(W::Cy(r), O, Z), Print::L(X * r, Z)),
        1 => ("cyl-cyl ext", w(W::Cy(r), O, Z), w(W::Cy(q), X * (r + q), Z), Print::L(X * r, Z)),
        2 => ("cyl-cyl int", w(W::Cy(r), O, Z), w(W::Cy(r + q), X * -q, Z * -1.0), Print::L(X * r, Z)),
        3 => ("cyl-sph", w(W::Cy(r), O, Z), w(W::Sp(r), Z * q, Z), c(q, r)),
        4 => { let a = ring(g, r); let s = g.sign();
               ("plane-torus", w(W::Pl, Z * (s * r), Z), w(W::To(a, r), O, Z), c(s * r, a)) }
        5 => { let a = ring(g, r); let h = g.r(-0.8, 0.8); let d = a.hypot(h);
               // the ball at height h, touching the tube from inside the hole or holding it
               let s = g.sign(); let rad = d + s * r;
               let dir = v(a, 0.0, -h) * (1.0 / d);
               let p = Z * h + dir * rad;
               ("sph-torus", w(W::Sp(rad), Z * h, Z), w(W::To(a, r), O, Z), c(p.z, p.x)) }
        6 => { let a = ring(g, r); let s = g.sign();
               ("cyl-torus", w(W::Cy(a + s * r), O, Z), w(W::To(a, r), O, Z), c(0.0, a + s * r)) }
        7 => { let a = 1.0 + r + q; let th = g.r(0.0, 6.28); let (s2, c2) = th.sin_cos();
               let inside = g.u() < 0.5 && (r - q).abs() > 0.05;
               let d = if inside { r - q } else { r + q };
               let b = a + d * c2;
               ("torus-torus coax", w(W::To(a, r), O, Z), w(W::To(b, q), Z * (d * s2), Z), c(r * s2, a + r * c2)) }
        8 => { let h = g.r(0.1, 1.2); let l = g.r(0.3, 2.0);
               ("cone-sph", w(W::Co(h), O, Z * g.sign()), w(W::Sp(l * h.sin()), Z * l, Z), c(l * h.cos().powi(2), l * h.sin() * h.cos())) }
        9 => { let h = g.r(0.1, 1.2); let l = g.r(0.8, 3.0); let s = g.sign();
               let t = g.r(0.05, 0.6) * l * h.sin() * if s < 0.0 { 0.9 } else { 1.0 };
               let foot = (l * h.sin(), l * h.cos());
               let ctr = (foot.0 + s * t * h.cos(), foot.1 - s * t * h.sin());
               if ctr.0 > t * 1.05 {
                 ("cone-torus", w(W::Co(h), O, Z * g.sign()), w(W::To(ctr.0, t), Z * ctr.1, Z), c(foot.1, foot.0))
               } else {
                 ("cone-sph", w(W::Co(h), O, Z), w(W::Sp(l * h.sin()), Z * l, Z), c(l * h.cos().powi(2), l * h.sin() * h.cos())) } }
        10 => ("leg cyl-bend", w(W::Cy(r), Z * -2.0, Z), bend(ring(g, r), g.r(0.0, 6.28), r), c(0.0, r)),
        11 => { let a = ring(g, r); ("leg bend-bend", bend(a, 0.0, r), bend(ring(g, r), g.r(0.0, 6.28), r), c(0.0, r)) }
        12 => { let a = ring(g, r); let near = 1.0 + g.sign() * 10f64.powf(g.r(-9.0, -2.0)) ;
               ("leg near-equal bends", bend(a, 0.0, r), bend(a * near, 0.0, r), c(0.0, r)) }
        13 => ("leg ball-bend", w(W::Sp(r), O, Z), bend(ring(g, r), 0.3, r), c(0.0, r)),
        14 => { let h = g.r(-0.9, 0.9); ("joint ball-bend", w(W::Sp(r.hypot(h)), Z * h, Z), bend(ring(g, r), 0.3, r), c(0.0, r)) }
        15 => { let h = g.r(0.05, 1.2); ("joint taper", w(W::Co(h), Z * (-r / h.tan()), Z), bend(ring(g, r), 0.3, r), c(0.0, r)) }
        16 => { let s = if q > 1.3 * r * 0.5 && r > q * 1.1 { g.sign() } else { 1.0 };
               let a = r + s * q; if s > 0.0 || a > q * 1.05 {
               ("flare touch", bend(ring(g, r), 0.0, r), w(W::To(a, q), O, Z), c(0.0, r)) } else {
               ("flare touch", bend(ring(g, r), 0.0, r), w(W::To(r + q, q), O, Z), c(0.0, r)) } }
        17 => { let th: f64 = g.r(-1.2, 1.2); let (s2, c2) = th.sin_cos();
               ("flare cross", bend(ring(g, r), 0.0, r), w(W::To(r + q * c2, q), Z * (q * s2), Z), c(0.0, r)) }
        18 => { let h = g.r(0.1, 1.2); ("plane-cone", w(W::Pl, Z * 0.4, X), w(W::Co(h), O, v(h.tan(), 0.0, 1.0)), Print::L(O, Z)) }
        19 => { let h = g.r(0.1, 1.2); let s = g.sign(); ("cyl-cone", w(W::Cy(q), X * (s * q), Z), w(W::Co(h), O, v(h.tan(), 0.0, 1.0)), Print::L(O, Z)) }
        20 => { let h = g.r(0.1, 1.2); let j = g.r(0.1, 1.2); let s = g.sign(); let u = g.sign();
               ("cone-cone ruling", w(W::Co(h), O, v(h.tan(), 0.0, 1.0)), w(W::Co(j), Z * g.r(-2.0, 2.0), v(s * j.tan(), 0.0, 1.0) * u), Print::L(O, Z)) }
        21 => { let h = g.r(0.1, 1.2); let j = g.r(0.1, 1.2); let a = r / h.tan(); let b = r / j.tan();
               if g.u() < 0.5 { ("coax cones", w(W::Co(h), Z * -a, Z), w(W::Co(j), Z * b, Z * -1.0), c(0.0, r)) }
               else if (h - j).abs() > 0.02 { ("coax cones", w(W::Co(h), Z * -a, Z), w(W::Co(j), Z * -b, Z), c(0.0, r)) }
               else { ("coax cones", w(W::Co(h), Z * -a, Z), w(W::Co(h), Z * a, Z * -1.0), c(0.0, r)) } }
        22 => { // two cones about square axes that touch along two rulings
               let h = g.r(0.3, 1.2); let s = g.sign();
               let d = v(h.sin() * s, 0.0, h.cos());
               ("cones two rulings", w(W::Co(h), O, Z), w(W::Co(core::f64::consts::FRAC_PI_2 - h), O, X), Print::L(O, d)) }
        23 => { // a ring in a wedge touching both nappes
               let h = g.r(0.4, 1.2); let l = g.r(0.8, 3.0); let t = l * h.cos();
               let s = g.sign();
               if l > t * 1.05 { ("cone-torus both nappes", w(W::Co(h), O, Z), w(W::To(l, t), O, Z), c(s * l * h.sin() * h.cos(), l * h.sin().powi(2))) }
               else { ("coax cones", w(W::Co(0.7), Z * -1.0, Z), w(W::Co(0.7), Z, Z * -1.0), c(0.0, 0.7f64.tan())) } }
        24 => ("near-equal cyl int", w(W::Cy(r), O, Z), { let d = 10f64.powf(g.r(-8.0, -2.0)); w(W::Cy(r + d), X * -d, Z) }, Print::L(X * r, Z)),
        _ => { let a = 1.0 + r + q; let d = 10f64.powf(g.r(-8.0, -2.0));
               ("near-equal coax tori", w(W::To(a, r), O, Z), w(W::To(a - d, r + d), O, Z), c(0.0, a + r)) }
    }
}
/// Two profiles' crossings in the meridian half plane, or in a cross-section: where walls near
/// a tangent pose really cross, found by walking off the shared curve along wall `a`.
pub fn crossings(a: &Wall, b: &Wall, on: Print, span: f64) -> Vec<Print> {
    // Walk along a, square to the curve, from the curve's own point.
    let (p0, dir) = match on { Print::L(o, d) => (o, d.normalize()), Print::C(o, z, r) => { let (x, y) = UnitVec3::squared(z).orthonormal_basis(); (o + x.get() * r, y.get()) } };
    let mut out = Vec::new();
    for s in [1.0, -1.0] {
        let step = |p: V, h: f64| { let n = a.sd(p).1; let t = dir.cross(n).normalize(); let mut p = p + t * (s * h);
            for _ in 0..3 { let (d, n) = a.sd(p); p = p - n * d; } p };
        // geometric steps off the curve
        let mut h = span * 1e-7; let mut p = p0; let mut last = b.sd(p).0;
        { let (d, n) = a.sd(p); p = p - n * d; last = b.sd(p).0; }
        for _ in 0..400 {
            let q = step(p, h); let now = b.sd(q).0;
            if now * last < 0.0 {
                let (mut lo, mut hi) = (0.0, h);
                for _ in 0..60 { let m = 0.5 * (lo + hi); if b.sd(step(p, m)).0 * last > 0.0 { lo = m } else { hi = m } }
                let c = step(p, 0.5 * (lo + hi));
                out.push(match on { Print::L(_, d) => Print::L(c, d), Print::C(o, z, _) => { let u = z.normalize(); let h = (c - o).dot(u); let ctr = o + u * h; Print::C(ctr, z, (c - ctr).norm()) } });
                break;
            }
            last = now; p = q; h *= 1.07;
            if (p - p0).norm() > span { break; }
        }
    }
    out
}
pub struct Case { pub name: String, pub a: Wall, pub b: Wall, pub base: Print, pub spec: EdgeSpec, pub eps_in: f64, pub m: f64, pub how: usize, pub which: usize }
fn rot(p: V, axis: V, th: f64) -> V { let k = axis.normalize(); let (s, c) = th.sin_cos(); p * c + k.cross(p) * s + k * (k.dot(p) * (1.0 - c)) }
pub fn case(seed: u64, only: Option<usize>) -> Case {
    let eps = Tol::witness().eps();
    let mut g = Rng(seed.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 0x55);
    let k = only.unwrap_or(seed as usize % KINDS);
    let (name, a, mut b, base) = pose(k, &mut g);
    let m = if g.u() < 0.2 { 0.0 } else { g.sign() * 10f64.powf(g.r(-1.0, 5.0)) };
    let how = g.k(3);
    let d = m * eps;
    match how {
        0 => { let u = [X, Z, v(0.0, 1.0, 0.0), v(0.6, 0.48, 0.64)][g.k(4)]; b.o = b.o + u * d; }
        1 => { let u = v(g.r(-1.0, 1.0), g.r(-1.0, 1.0), 0.0); let n = b.z.cross(u + Z * 0.1); b.z = rot(b.z, n, d); }
        _ => { b.w = match b.w { W::Cy(r) => W::Cy(r + d), W::Co(h) => W::Co(h + d), W::Sp(r) => W::Sp(r + d), W::To(a, r) => if g.u() < 0.5 { W::To(a + d, r) } else { W::To(a, r + d) }, W::Pl => { b.o = b.o + b.z.normalize() * d; W::Pl } } }
    }
    // what is printed: the shared curve, a real crossing beside it, midway, or leaning
    let mut print = base; let mut which = g.k(5);
    if which == 1 || which == 2 {
        let cr = crossings(&a, &b, base, 0.3);
        if cr.is_empty() { which = 0 } else {
            let c = cr[g.k(cr.len())];
            print = if which == 1 { c } else { match (base, c) {
                (Print::L(o, d), Print::L(q, _)) => Print::L((o + q) * 0.5, d),
                (Print::C(o, z, r), Print::C(q, _, s)) => Print::C((o + q) * 0.5, z, 0.5 * (r + s)), _ => base } };
        }
    }
    let far = g.sign() * 10f64.powf(g.r(-1.0, 4.0)) * eps;
    if which == 3 { print = match print { Print::L(o, d) => Print::L(o + v(0.7, 0.7, 0.0) * far, d), Print::C(o, z, r) => Print::C(o + Z * far, z, r + far * 0.3) } }
    if which == 4 { print = match print { Print::L(o, d) => Print::L(o, d + v(0.3, 0.9, 0.0) * far), Print::C(o, z, r) => Print::C(o, z + v(0.5, 0.2, 0.0) * far, r) } }
    // a rigid placement of the whole
    let ax = v(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)); let th = g.r(0.0, 3.0); let t = v(g.r(-3.0, 3.0), g.r(-3.0, 3.0), g.r(-3.0, 3.0));
    let still = g.u() < 0.3;
    let mv = |p: V| if still { p } else { rot(p, ax, th) + t };
    let md = |p: V| if still { p } else { rot(p, ax, th) };
    let mw = |q: Wall| Wall { w: q.w, o: mv(q.o), z: md(q.z) };
    let base = match base { Print::L(o, d) => Print::L(mv(o), md(d)), Print::C(o, z, r) => Print::C(mv(o), md(z), r) };
    let (carrier, t0, t1) = match print {
        Print::L(o, d) => { let s = g.r(0.2, 1.0); let l = [1e-3, 0.3, 2.0][g.k(3)];
            (Curve3::Line(geom::Line { origin: pt(mv(o)), dir: UnitVec3::squared(md(d)) }), s, s + l) }
        Print::C(o, z, r) => { let s = g.r(-3.0, 3.0); let l = [1e-3, 0.5, 3.14, 6.28, core::f64::consts::TAU][g.k(5)];
            let z = md(z); let (x, _) = UnitVec3::squared(z).orthonormal_basis();
            (Curve3::circle(pt(mv(o)), z.normalize(), Size::fixture(r), x.get()), s, s + l) }
    };
    let eps_in = eps * [1.0, 1.0, 30.0, 1000.0, 1e5][g.k(5)];
    let spec = EdgeSpec { start: 1, end: 2, carrier, t0, t1, reversed: false, curve: None };
    Case { name: name.to_owned(), a: mw(a), b: mw(b), base, spec, eps_in, m, how, which }
}
/// What the walls do about a built curve: how far it stands off either, and the angle they meet at.
pub fn truth(a: &Wall, b: &Wall, c: &Curve3<f64>, t0: f64, t1: f64) -> (f64, f64, f64) {
    let (mut off, mut lo, mut hi) = (0.0f64, f64::INFINITY, 0.0f64);
    for i in 0..=24 {
        let p = c.eval(t0 + (t1 - t0) * i as f64 / 24.0) - Point3::origin();
        let ((da, na), (db, nb)) = (a.sd(p), b.sd(p));
        off = off.max(da.abs()).max(db.abs());
        let s = na.cross(nb).norm(); lo = lo.min(s); hi = hi.max(s);
    }
    (off, lo, hi)
}
pub fn ask(c: &Case, flip: bool) -> Result<(Description, Curve3<f64>), StepImportError> {
    let tol = Tol::witness();
    let eps_band = geom_core::Band::linear(tol).unwrap();
    let file = FileBand::new(c.eps_in, tol).unwrap();
    let (a, b) = (c.a.surface(), c.b.surface());
    let region = geom_brep::Reach::of_span(&c.spec.carrier, (c.spec.t0, c.spec.t1)).unwrap();
    let extent = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
    let mut unread = Unread::of(7, file);
    let walls = if flip { (&b, &a) } else { (&a, &b) };
    analytic_pair(&c.spec, walls, &region, extent, eps_band, &mut unread)
        .map_err(|e| unread.or(e))
        .map(|ch| (ch.description, ch.carrier.unwrap()))
}
pub fn say(d: &Description) -> &'static str { match d { Description::Intersection => "Intersection", Description::Tangent => "Tangent", Description::SharedRow => "SharedRow", _ => "Other" } }

#[test]
fn draw() {
    use std::io::Write;
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, n) = (get("PROBE_FROM", 0), get("PROBE_N", 2000));
    let only = std::env::var("PROBE_KIND").ok().and_then(|s| s.parse().ok());
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap());
    let next = std::sync::atomic::AtomicU64::new(from);
    let lines = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= from + n { break }
        let c = case(i, only);
        for flip in [false, true] {
            let t = std::time::Instant::now();
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ask(&c, flip)));
            let res = match got {
                Err(_) => "PANIC".to_owned(),
                Ok(Err(e)) => { let d = format!("{e:?}"); let kind: String = d.chars().take_while(|c| c.is_alphanumeric()).collect(); format!("ERR\t{kind}\t{}", e.render().replace(['\n', '\t'], " ")) }
                Ok(Ok((d, k))) => {
                    let (off, lo, hi) = truth(&c.a, &c.b, &k, c.spec.t0, c.spec.t1);
                    let (x, y) = (k.eval(c.spec.t0), k.eval(0.5 * (c.spec.t0 + c.spec.t1)));
                    let far = (0..=16).map(|i| { let t = c.spec.t0 + (c.spec.t1 - c.spec.t0) * i as f64 / 16.0; k.eval(t).distance(c.spec.carrier.eval(t)) }).fold(0.0, f64::max);
                    format!("OK\t{}\t{:?}\toff={off:.2e} sin={lo:.2e}..{hi:.2e} moved={far:.2e}\t{:.13} {:.13} {:.13} {:.13} {:.13} {:.13}", say(&d), k.kind(), x.x, x.y, x.z, y.x, y.y, y.z) }
            };
            lines.lock().unwrap().push((i, flip, format!("{i}\t{}\t{}\tm={:.3e} how={} print={} in={:.0e} len={:.3}\t{res}", flip as u8, c.name, c.m, c.how, c.which, c.eps_in, c.spec.t1 - c.spec.t0), t.elapsed().as_millis()));
        }
    }); });
    let mut l = lines.into_inner().unwrap(); l.sort_by_key(|x| (x.0, x.1));
    for (_, _, s, _) in &l { writeln!(out, "{s}").unwrap(); }
    let slow: u128 = l.iter().map(|x| x.3).max().unwrap_or(0); eprintln!("slowest {slow} ms");
}

/// A ring in a cone's wedge, touching neither nappe: `g1` (ε) off the nappe that the edge is on and
/// `g2` off the other, in a file `w` times less exact than the run. What is the edge told?
#[test]
fn other_nappe() {
    let eps = Tol::witness().eps();
    let (h, l) = (0.7f64, 1.5f64);
    let t = l * h.cos();
    for (g1, g2, wide) in [(0.0, 3.0, 1.0), (100.0, 3.0, 1000.0), (100.0, -3.0, 1000.0), (100.0, 0.0, 1000.0), (100.0, 100.0, 1000.0), (3.0, 0.0, 1.0), (3.0, 0.0, 1000.0), (40.0, 0.0, 1.0), (40.0, 3.0, 1.0)] {
        // gap to nappe ± = l cos h ∓ z sin h − t
        let dz = -(g1 - g2) * 0.5 * eps / h.sin(); let dt = -(g1 + g2) * 0.5 * eps;
        let a = Wall { w: W::Co(h), o: O, z: Z }; let b = Wall { w: W::To(l, t + dt), o: Z * dz, z: Z };
        let c = Curve3::circle(pt(Z * (l * h.sin() * h.cos())), Z, Size::fixture(l * h.sin().powi(2)), X);
        let spec = EdgeSpec { start: 1, end: 2, carrier: c, t0: 0.0, t1: 1.0, reversed: false, curve: None };
        let k = Case { name: String::new(), a, b, base: Print::L(O, Z), spec, eps_in: wide * eps, m: 0.0, how: 0, which: 0 };
        let got = match ask(&k, false) { Ok((d, c)) => format!("OK {} {:?}", say(&d), truth(&a, &b, &c, 0.0, 1.0)), Err(e) => format!("ERR {}", e.render().replace('\n', " ")) };
        println!("g1={g1} g2={g2} file={wide}: {got}");
    }
}
