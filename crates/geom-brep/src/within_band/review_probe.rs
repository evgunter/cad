//! Review probe: `edge_operand` over random near-carriers, dumped for a
//! high-precision judge of `distance_within`.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::disallowed_methods)]
use geom::{Curve3, Surface};
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use std::io::Write;
use std::ops::AddAssign;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
    fn k(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
}

fn arc_net(c: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>, a: f64, b: f64, th: f64, r: &mut R, m: f64) -> (Vec<Point3<f64>>, Vec<f64>) {
    // The exact rational quadratic of c + a cos u + b sin v over [0, th], shaken by m.
    let (cs, sn) = (th.cos(), th.sin());
    let w = (0.5 * th).cos();
    let t = (0.5 * th).tan();
    let q = [c + u * a, c + u * a + v * (b * t), c + u * (a * cs) + v * (b * sn)];
    (q.iter().map(|p| *p + r.dir() * m).collect(), vec![1.0, w, 1.0])
}

#[test]
fn dump() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let out = std::env::var("PROBE_OUT").unwrap();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let mut g = R(0x9E3779B97F4A7C15 ^ seed.wrapping_mul(0xD1342543DE82EF95));
    for _ in 0..10 { g.u(); }
    let ratio = { let b = Band::linear(Tol::witness()).unwrap(); b.escalate() / b.zero() };
    let mut within = std::collections::BTreeMap::<String, (u32, u32, f64)>::new();
    let mut tot = std::collections::BTreeMap::<String, f64>::new();
    let far = [0.0, 1.0, 100.0];
    let t_all = std::time::Instant::now();
    let mut slow: Vec<(f64, String)> = vec![];
    for _ in 0..n {
        if t_all.elapsed().as_secs() > 45 { break; }
        let s = g.lg(2e-5, std::env::var("PROBE_SMAX").map_or(100.0, |x| x.parse().unwrap()));
        let place = far[g.k(3)];
        let o = Point3::origin() + g.dir() * (place * g.u());
        let z = if g.k(4) == 0 { Vec3::unit_z() } else { g.dir() };
        let x0 = g.dir();
        let x = (x0 - z * x0.dot(z)).normalize();
        let floor = 4e-16 * (s + (o - Point3::origin()).norm());
        let close = if let Ok(x) = std::env::var("PROBE_CLOSE") { x.parse().unwrap() } else {
            let floor = if g.k(20) == 0 { floor } else { floor * 300.0 };
            g.lg(floor.min(5e-10), 1e-9)
        };
        // A few thin radii of a few bands.
        let thin = g.k(6) == 0;
        let m = close * [0.0, 0.5, 1.0, 1.05, 1.5, 3.0, 6.0, 9.0][g.k(8)] * g.r(0.7, 1.0);
        let frame = geom::Frame::new(o, z, x);
        let y = frame.axis().cross(frame.u_ref());
        let (az, ax) = (frame.axis(), frame.u_ref());
        let size = geom_core::Size::fixture;
        let tol = Tol::witness();
        let sk = if g.k(25) == 0 { 6 } else { g.k(6) };
        let r0 = if thin { close * g.r(2.0, 40.0) } else { s };
        let r0 = r0.max(1.2e-8);
        // the surface, a circle on it (centre, axis, seam, radius), and a line on it if any
        let phi = g.r(0.0, 6.28);
        let e = ax * phi.cos() + y * phi.sin();
        let et = az.cross(e);
        let (name, surf, data, circ, ruling, ell): (&str, Surface<f64>, Vec<f64>, Vec<(Point3<f64>, Vec3<f64>, Vec3<f64>, f64)>, Option<(Point3<f64>, Vec3<f64>)>, Option<(Point3<f64>, Vec3<f64>, Vec3<f64>, f64, f64)>) = match sk {
            0 => ("plane", Surface::Plane { frame }, vec![], vec![(o + e * s, az, e, s * g.r(0.1, 1.0))], Some((o + e * s, et)), Some((o + e * s, az, e, s, s * g.r(0.3, 1.0)))),
            1 => {
                let h = s * g.r(-2., 2.);
                let tilt = g.r(0.05, 1.2f64);
                let ea = (e * tilt.cos() + az * tilt.sin()).normalize();
                ("cylinder", Surface::Cylinder { frame, radius: geom::Radius::fixture(r0, tol) }, vec![r0], vec![(o + az * h, az, e, r0)], Some((o + e * r0, az)), Some((o + az * h, ea.cross(et), ea, r0 / tilt.cos(), r0)))
            }
            2 => {
                let al = g.r(0.05, 1.5f64);
                // near the apex now and then
                let h = if thin { close * g.lg(0.3, 300.0) } else { s } * if g.k(2) == 0 { 1.0 } else { -1.0 };
                let rad = h.abs() * al.tan();
                let gg = (e * al.sin() + az * al.cos()).normalize();
                // ellipse section: plane of tilt beta < pi/2 - al through the axis point h
                let beta = g.r(0.0, 0.9) * (core::f64::consts::FRAC_PI_2 - al);
                let (sb, cb) = beta.sin_cos();
                // in the meridian plane (e, z): points along d = (cb, sb) from (0,h): rho=|t cb| = (h + t sb) tan al (h>0)
                let k = al.tan();
                let t1 = h.abs() * k / (cb - sb * k);
                let t2 = -h.abs() * k / (cb + sb * k);
                let sg = h.signum();
                let d = e * cb + az * (sb * sg);
                let c = o + az * h + d * (0.5 * (t1 + t2));
                let a = 0.5 * (t1 - t2);
                let tc = 0.5 * (t1 + t2);
                let (rh, rr) = ((h.abs() + tc * sb) * k, tc * cb);
                let b = (rh * rh - rr * rr).max(0.0).sqrt();
                ("cone", Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(al) }, vec![al], vec![(o + az * h, az, e, rad)], Some((o + gg * (h * g.r(0.0, 1.0)), gg)), Some((c, d.cross(et), d, a, b)))
            }
            3 => {
                let n = g.dir();
                let h = r0 * g.r(-0.95, 0.95) * [0.0, 1.0][g.k(2)];
                let u = (e - n * e.dot(n)).normalize();
                ("sphere", Surface::Sphere { frame, radius: geom::Radius::fixture(r0, tol) }, vec![r0], vec![(o + n * h, n, u, (r0 * r0 - h * h).sqrt())], None, None)
            }
            _ => {
                let (big, sm, nm) = match sk {
                    4 | 5 => { let q = if g.k(3) == 0 { g.r(0.95, 0.9999) } else { g.lg(0.01, 0.95) };
                        let sm = (s * q).max(1.2e-8); let sm = if thin { r0.min(s * 0.9) } else { sm }; (s, sm, "torus") }
                    _ => { let b = s * g.r(0.02, 0.98); if g.k(2) == 0 { (b, s, "apple") } else { (-b, s, "lemon") } }
                };
                let surf = if nm == "torus" {
                    if big - sm < 2e-8 { continue; }
                    Surface::Torus { frame, ring: geom::RingTorus::fixture(big, sm, tol) }
                } else {
                    if s < 1e-4 { continue; }
                    Surface::Spindle { frame, sheet: geom::SpindleSheet::fixture(big, sm, tol) }
                };
                let ps = match nm {
                    "torus" => g.r(0.0, 6.28),
                    "apple" => { let q = (-big / sm).acos(); g.r(-q, q) }
                    _ => { let q = (-big / sm).acos(); g.r(-q, q) }
                };
                let mut c = vec![(o + az * (sm * ps.sin()), az, e, big + sm * ps.cos()), (o + e * big, et, e, sm)];
                if nm == "torus" {
                    let tl = (sm / big).asin();
                    let ty = az.cross(e);
                    c.push((o + ty * sm, e * -tl.sin() + az * tl.cos(), e * tl.cos() + az * tl.sin(), big));
                }
                (nm, surf, vec![big, sm], c, None, None)
            }
        };
        let which = g.k(5);
        let how = g.k(4);
        let (dc, dt, dr) = match how { 0 => (m, 0.0, 0.0), 1 => (0.0, m, 0.0), 2 => (0.0, 0.0, m), _ => (m / 3.0, m / 3.0, m / 3.0) };
        let sgn = if g.k(2) == 0 { 1.0 } else { -1.0 };
        let c = circ[g.k(circ.len())];
        let (cname, curve, cdata, span): (&str, Curve3<f64>, Vec<f64>, (f64, f64)) = if which == 0 && ruling.is_some() {
            let (p, d) = ruling.unwrap();
            let d = (d + g.dir() * (dt / s)).normalize();
            let p = p + g.dir() * dc;
            let len = s * g.lg(0.01, 2.0);
            let t0 = [0.0, -0.5 * len, s][g.k(3)];
            let ln = Curve3::line(p, geom_core::UnitVec3::chord(d).0);
            let Curve3::Line(l) = &ln else { panic!() };
            let dd = l.dir.get();
            ("line", ln.clone(), vec![p.x, p.y, p.z, dd.x, dd.y, dd.z], (t0, t0 + len))
        } else if which == 1 && ell.is_some() {
            let (p, n, u, a, b) = ell.unwrap();
            if !(a > 1e-7 && b > 1e-7) || a > 1e4 { continue; }
            let n = (n + g.dir() * (dt / a)).normalize();
            let p = p + g.dir() * dc;
            let (a, b) = (a + sgn * dr, b + sgn * dr);
            let Ok(el) = Curve3::ellipse(p, n, size(a), size(b), u) else { continue };
            let fr = el.frame().unwrap();
            let (oo, aa, uu) = (fr.origin(), fr.axis(), fr.u_ref());
            let t0 = g.r(-3.0, 3.0);
            let l = if g.k(2) == 0 { core::f64::consts::TAU } else { g.lg(0.05, 6.0) };
            ("ellipse", el, vec![oo.x, oo.y, oo.z, aa.x, aa.y, aa.z, uu.x, uu.y, uu.z, a, b], (t0, t0 + l))
        } else if which == 2 && c.3 > 1e-7 {
            let v = c.1.cross(c.2);
            let th = g.lg(0.01, 1.5);
            let (q, w) = arc_net(c.0, c.2, v, c.3, c.3, th, &mut g, m);
            let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let net = geom::NurbsCurve3::new(knots, q.clone(), w.clone()).unwrap();
            let mut d = vec![];
            for (p, w) in q.iter().zip(&w) { d.extend([p.x, p.y, p.z, *w]); }
            ("spline", Curve3::Nurbs(std::sync::Arc::new(net)), d, (0.0, 1.0))
        } else {
            let n = (c.1 + g.dir() * (dt / c.3.max(1e-12))).normalize();
            let p = c.0 + g.dir() * dc;
            let r = c.3 + sgn * dr;
            if !(r > 1e-10) { continue; }
            let ci = Curve3::circle(p, n, size(r), c.2);
            let fr = ci.frame().unwrap();
            let (oo, aa, uu) = (fr.origin(), fr.axis(), fr.u_ref());
            let t0 = g.r(-3.0, 3.0);
            let l = if g.k(2) == 0 { core::f64::consts::TAU } else { g.lg(0.05, 6.0) };
            ("circle", ci, vec![oo.x, oo.y, oo.z, aa.x, aa.y, aa.z, uu.x, uu.y, uu.z, r, r], (t0, t0 + l))
        };
        let Ok(band) = Band::new(close, close * ratio) else { continue };
        let ls: Surface<Interval> = geom_core::scalar_map::Reads::read_brackets(&surf);
        let lc: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&curve);
        let iv = |x: f64| Interval::from_bounds(x, x);
        let t = std::time::Instant::now();
        let got = super::edge_operand(&lc, (iv(span.0), iv(span.1)), &ls, band);
        let dt = t.elapsed().as_secs_f64();
        let e = within.entry(format!("{name}/{cname}")).or_default();
        e.0 += 1;
        e.2 = e.2.max(dt);
        tot.entry(format!("{name}/{cname}")).or_insert(0.0f64).add_assign(dt);
        slow.push((dt, format!("{name}/{cname} size {s:.2e} close {close:.2e} miss {m:.2e} span {:.3} place {place} within {}", span.1 - span.0, matches!(got, Ok(super::BandReading::Within { .. })))));
        if matches!(got, Ok(super::BandReading::Within { .. })) {
            e.1 += 1;
            let bound = super::distance_within(&ls, close).unwrap_or(f64::NAN);
            write!(f, "{name} {cname}").unwrap();
            let (so, sa) = (frame.origin(), frame.axis());
            for v in [so.x, so.y, so.z, sa.x, sa.y, sa.z].iter().chain(&data).chain(&[f64::MAX]).chain(&cdata).chain(&[f64::MAX, span.0, span.1, close, bound]) {
                write!(f, " {:016x}", v.to_bits()).unwrap();
            }
            writeln!(f).unwrap();
        }
    }
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for q in slow.iter().take(12) { println!("{:.3}s {}", q.0, q.1); }
    println!("median {:.6}s over 0.1s: {} of {}", slow[slow.len() / 2].0, slow.iter().filter(|q| q.0 > 0.1).count(), slow.len());
    for (k, v) in within { println!("{k:20} asked {:6} within {:6} slowest {:.4}s mean {:.5}s", v.0, v.1, v.2, tot[&k] / v.0 as f64); }
}
