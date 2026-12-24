//! Review probe: the certificate against the true surface in double-double.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom::surfaces::screw_fit::{certify_screw, fit_section, turn_spans, wall};
use geom::{Curve3, Frame, Screw, SweptByScrew};
use geom_core::{Point3, Size, Tol, UnitVec3, Vec3};

#[derive(Clone, Copy, Debug)]
struct D(f64, f64);
fn two(a: f64, b: f64) -> D { let s = a + b; let bb = s - a; D(s, (a - (s - bb)) + (b - bb)) }
fn norm(a: f64, b: f64) -> D { let s = a + b; D(s, b - (s - a)) }
fn d(a: f64) -> D { D(a, 0.0) }
impl std::ops::Add for D { type Output = D; fn add(self, o: D) -> D { let s = two(self.0, o.0); let t = two(self.1, o.1); let v = norm(s.0, s.1 + t.0); norm(v.0, v.1 + t.1) } }
impl std::ops::Neg for D { type Output = D; fn neg(self) -> D { D(-self.0, -self.1) } }
impl std::ops::Sub for D { type Output = D; fn sub(self, o: D) -> D { self + (-o) } }
impl std::ops::Mul for D { type Output = D; fn mul(self, o: D) -> D { let p = self.0 * o.0; let e = self.0.mul_add(o.0, -p); norm(p, e + (self.0 * o.1 + self.1 * o.0)) } }
impl std::ops::Div for D { type Output = D; fn div(self, o: D) -> D { let q = self.0 / o.0; let r = self - o * d(q); let q2 = r.0 / o.0; let r2 = r - o * d(q2); norm(q, q2) + d(r2.0 / o.0) } }
const PI2: D = D(6.283185307179586, 2.4492935982947064e-16);
fn sincos(x: D) -> (D, D) {
    let k = (x.0 / PI2.0).round();
    let r = x - PI2 * d(k);
    let r = r / d(64.0);
    let r2 = r * r;
    let (mut s, mut c) = (d(0.0), d(0.0));
    let mut t = d(1.0);
    for n in 0..14u32 { let sg = if n % 2 == 0 { t } else { -t }; c = c + sg; let ts = t * r / d((2 * n + 1) as f64); s = s + if n % 2 == 0 { ts } else { -ts }; t = t * r2 / d(((2 * n + 1) * (2 * n + 2)) as f64); }
    for _ in 0..6 { let s2 = d(2.0) * s * c; let c2 = c * c - s * s; s = s2; c = c2; }
    (s, c)
}
type V = [D; 3];
fn v(p: Vec3<f64>) -> V { [d(p.x), d(p.y), d(p.z)] }
fn dot(a: V, b: V) -> D { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn sc(a: V, k: D) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn sqrt(a: D) -> D { if a.0 <= 0.0 { return d(0.0); } let x = a.0.sqrt(); let r = a - d(x) * d(x); norm(x, r.0 / (2.0 * x)) }
fn unit(a: V) -> V { let n = sqrt(dot(a, a)); [a[0] / n, a[1] / n, a[2] / n] }
fn pv(p: Point3<f64>) -> V { [d(p.x), d(p.y), d(p.z)] }

/// The true surface: the frame's numbers made orthonormal, or as stored.
struct True { o: V, u: V, w: V, a: V, climb: D, rise: D }
impl True {
    fn of(s: &SweptByScrew<f64>, square: bool) -> True {
        let f = &s.screw.frame;
        let (mut a, mut u) = (v(f.axis()), v(f.u_ref()));
        if square { a = unit(a); u = unit(sub(u, sc(a, dot(a, u)))); }
        True { o: pv(f.origin()), u, w: cross(a, u), a, climb: d(s.screw.climb), rise: d(s.rise) }
    }
    fn at(&self, s: &SweptByScrew<f64>, t: D, h: D) -> V {
        let p = match &s.curve {
            Curve3::Line(l) => add(pv(l.origin), sc(v(l.dir.get()), t)),
            Curve3::Circle(c) => {
                use geom::Conic as _;
                let fr = c.frame();
                let (sn, cs) = sincos(t);
                let (cu, ca) = (v(fr.u_ref()), v(fr.axis()));
                add(pv(fr.origin()), sc(add(sc(cu, cs), sc(cross(ca, cu), sn)), d(c.radius())))
            }
            _ => unreachable!(),
        };
        let q = sub(p, self.o);
        let (x, y, z) = (dot(q, self.u), dot(q, self.w), dot(q, self.a));
        let (sn, cs) = sincos(PI2 * (h - z) / self.climb);
        add(self.o, add(add(sc(self.u, cs * x - sn * y), sc(self.w, sn * x + cs * y)), sc(self.a, h)))
    }
}
fn basis(k: &[f64], i: usize, t: D) -> [D; 6] {
    let mut n = [d(0.0); 6]; n[0] = d(1.0);
    let (mut l, mut r) = ([d(0.0); 6], [d(0.0); 6]);
    for j in 1..=5 { l[j] = t - d(k[i + 1 - j]); r[j] = d(k[i + j]) - t; let mut sv = d(0.0);
        for q in 0..j { let tm = n[q] / (r[q + 1] + l[j - q]); n[q] = sv + r[q + 1] * tm; sv = l[j - q] * tm; } n[j] = sv; }
    n
}
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn l(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() } }

fn main() {
    let tol = Tol::witness();
    let n: u64 = std::env::args().nth(1).map_or(200, |x| x.parse().unwrap());
    let far: f64 = std::env::args().nth(2).map_or(0.1, |x| x.parse().unwrap());
    let mut rng = R(0x9E3779B97F4A7C15 ^ (n << 7));
    let (mut done, mut refused) = (0, std::collections::BTreeMap::<String, u32>::new());
    let (mut worst, mut worst_sq, mut over, mut over_sq) = (0.0f64, 0.0f64, 0, 0);
    let mut tight = f64::INFINITY; let mut pts = 0u64;
    for case in 0..n {
        let ax = Vec3::new(rng.r(-1., 1.), rng.r(-1., 1.), rng.r(-1., 1.));
        let ax = if case % 7 == 0 { Vec3::new(0., 0., 1.) } else { UnitVec3::squared(ax).get() };
        let other = Vec3::new(rng.r(-1., 1.), rng.r(-1., 1.), rng.r(-1., 1.));
        let u = UnitVec3::squared(other - ax * ax.dot(other)).get();
        let o = Point3::new(rng.r(-far, far), rng.r(-far, far), rng.r(-far, far));
        let frame = Frame::new(o, ax, u);
        let size = rng.l(1e-4, 0.05);
        let climb = rng.l(size * 0.02, size * 300.0) * if rng.u() < 0.5 { -1.0 } else { 1.0 };
        let turns = match case % 4 { 0 => rng.r(0.01, 0.9), 1 => 1.0, 2 => rng.r(1.0, 6.0), _ => 17.0 };
        let near = case % 5 == 0;
        let at = |r: &mut R| { let ph = r.r(0., 6.28); let rr = if near { r.l(1e-8, size) } else { r.r(0.2 * size, 2.0 * size) }; (rr * ph.cos(), rr * ph.sin(), r.r(-1.0, 1.0) * climb.abs().min(3.0 * size)) };
        let place = |p: (f64, f64, f64)| frame.at_local(p);
        let (curve, span) = if case % 3 != 0 {
            let (a, b) = (at(&mut rng), at(&mut rng));
            let (a, b) = (place(a), place(b));
            let dd = b - a;
            let l = dd.norm();
            if rng.u() < 0.5 { (Curve3::line(a, UnitVec3::squared(dd)), (0.0, l)) } else { (Curve3::line(a, UnitVec3::squared(dd)), (l, 0.0)) }
        } else {
            let c = place(at(&mut rng));
            let n = UnitVec3::squared(Vec3::new(rng.r(-1., 1.), rng.r(-1., 1.), rng.r(-1., 1.))).get();
            let q = Vec3::new(rng.r(-1., 1.), rng.r(-1., 1.), rng.r(-1., 1.));
            let q = UnitVec3::squared(q - n * n.dot(q)).get();
            let place = Frame::new(c, n, q);
            let a0 = rng.r(-3., 3.);
            (Curve3::circle(c, place.axis(), Size::new(rng.l(size * 0.01, size)).unwrap(), place.u_ref()), (a0, a0 + rng.r(0.05, 6.2) * if rng.u() < 0.5 { -1.0 } else { 1.0 }))
        };
        let s = SweptByScrew { screw: Screw { frame, climb }, curve, span, rise: climb.abs() * turns };
        let made = fit_section(&s, tol).and_then(|f| { let k = turn_spans(&s.screw, s.rise, f.reach(), tol)?; wall(&s, &f, k) });
        let spec = match made { Ok(x) => x, Err(e) => { *refused.entry(format!("fit {}", format!("{e:?}").split_whitespace().next().unwrap())).or_default() += 1; continue } };
        let cert = match certify_screw(&spec.description, &spec.fit, spec.window, tol) { Ok(c) => c, Err(e) => { *refused.entry(format!("cert {}", format!("{e:?}").split_whitespace().next().unwrap())).or_default() += 1; if refused.values().sum::<u32>() < 6 { println!("  refused {case}: {e:?} size {size:e} climb {climb:e} turns {turns}"); } continue } };
        done += 1;
        let (ku, kv): (Vec<f64>, Vec<f64>) = (spec.fit.knot_values_u().values().to_vec(), spec.fit.knot_values_v().values().to_vec());
        let (nu, nv) = spec.fit.control_counts();
        let (t0, t1) = (True::of(&s, false), True::of(&s, true));
        let end = d(*kv.last().unwrap());
        let (mut m, mut msq) = (0.0f64, 0.0f64);
        for _ in 0..1500 {
            let i = 5 + (rng.u() * (nu - 5) as f64) as usize; let j = 5 + (rng.u() * (nv - 5) as f64) as usize;
            let pick = |r: &mut R, a: f64, b: f64| { let f = [0.0, 0.5, 1.0, r.u(), r.u()][(r.u() * 5.0) as usize]; a + (b - a) * f };
            let (uu, vv) = (pick(&mut rng, ku[i], ku[i + 1]), pick(&mut rng, kv[j], kv[j + 1]));
            let (bu, bv) = (basis(&ku, i, d(uu)), basis(&kv, j, d(vv)));
            let mut p = [d(0.0); 3];
            for a in 0..6 { let mut q = [d(0.0); 3]; for b in 0..6 { q = add(q, sc(pv(spec.fit.control()[(i - 5 + a) * nv + j - 5 + b]), bv[b])); } p = add(p, sc(q, bu[a])); }
            let t = d(s.span.0) + (d(s.span.1) - d(s.span.0)) * d(uu);
            for (tr, m) in [(&t0, &mut m), (&t1, &mut msq)] { let g = sub(p, tr.at(&s, t, tr.rise * d(vv) / end)); *m = m.max(sqrt(dot(g, g)).0); }
            pts += 1;
        }
        if m > cert.hull_sup { over += 1; println!("OVER as stored: case {case} {m:e} > {cert:?} size {size:e} climb {climb:e}"); }
        if msq > cert.hull_sup { over_sq += 1; if over_sq < 5 { println!("OVER squared frame: case {case} {msq:e} > {cert:?} size {size:e}"); } }
        worst = worst.max(m / cert.hull_sup); worst_sq = worst_sq.max(msq / cert.hull_sup); tight = tight.min(m / cert.hull_sup);
    }
    println!("eps {:e}: {done} certified, {pts} points, refused {refused:?}; worst ratio {worst:.4} (squared frame {worst_sq:.4}), least {tight:.4}; over {over} / {over_sq}", tol.eps());
}
