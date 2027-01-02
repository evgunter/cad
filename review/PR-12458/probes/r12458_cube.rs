//! Review draw: cylinder/cone pairs over random region balls; carried section
//! against a ruling-sampled oracle. args: kind first count scale shift graze
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
use std::f64::consts::TAU;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn v(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            if v.norm() < 1. && v.norm() > 0.1 { return v.normalize(); }
        }
    }
}
#[derive(Clone, Copy)]
enum Q { Cyl(Point3<f64>, Vec3<f64>, f64), Cone(Point3<f64>, Vec3<f64>, f64), Sph(Point3<f64>, f64) }
impl Q {
    fn surf(&self) -> Surface<f64> {
        match *self {
            Q::Cyl(o, d, r) => Surface::Cylinder { frame: geom::Frame::new(o, d, d.orthonormal_basis().0), radius: geom::Radius::fixture(r, Tol::witness()) },
            Q::Sph(o, r) => Surface::Sphere { frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()), radius: geom::Radius::fixture(r, Tol::witness()) },
            Q::Cone(o, d, a) => Surface::Cone(geom::Cone::at_apex(geom::Frame::new(o, d, d.orthonormal_basis().0), geom::ConeSlope::fixture_half_angle(a))),
        }
    }
    fn o(&self) -> Point3<f64> { match *self { Q::Cyl(o, ..) | Q::Cone(o, ..) | Q::Sph(o, _) => o } }
    fn ruling(&self, phi: f64) -> (Point3<f64>, Vec3<f64>) {
        match *self {
            Q::Sph(o, r) => (o + Vec3::new((phi * 7.).cos() * phi.cos(), (phi * 7.).cos() * phi.sin(), (phi * 7.).sin()) * r, Vec3::new(0., 0., 0.)),
            Q::Cyl(o, d, r) => { let (n, m) = d.orthonormal_basis(); (o + (n * phi.cos() + m * phi.sin()) * r, d) }
            Q::Cone(o, d, a) => { let (n, m) = d.orthonormal_basis(); (o, d * a.cos() + (n * phi.cos() + m * phi.sin()) * a.sin()) }
        }
    }
    fn roots(&self, b: Point3<f64>, v: Vec3<f64>) -> Vec<f64> {
        if v.norm() == 0. { return vec![]; }
        let (a2, a1, a0) = match *self {
            Q::Sph(o, r) => { let w = b - o; (v.dot(v), 2. * w.dot(v), w.dot(w) - r * r) }
            Q::Cyl(o, d, r) => { let (w, vv) = ((b - o).cross(d), v.cross(d)); (vv.dot(vv), 2. * w.dot(vv), w.dot(w) - r * r) }
            Q::Cone(o, d, a) => { let c2 = a.cos().powi(2); let w = b - o; let (dw, dv) = (d.dot(w), d.dot(v)); (dv * dv - c2, 2. * (dw * dv - c2 * w.dot(v)), dw * dw - c2 * w.dot(w)) }
        };
        let disc = a1 * a1 - 4. * a2 * a0;
        if disc < 0. { return vec![]; }
        let q = -0.5 * (a1 + a1.signum() * disc.sqrt());
        let mut out = vec![];
        if a2 != 0. { out.push(q / a2); }
        if q != 0. { out.push(a0 / q); }
        out
    }
}
fn short(s: String) -> String {
    let s: String = s.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect();
    let mut t = String::new();
    for c in s.chars() { if !(c == '#' && t.ends_with('#')) { t.push(c) } }
    t.replace("#.#", "#").replace("-#", "#").replace("e#", "").chars().take(170).collect()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize| a[i].parse::<f64>().unwrap();
    let (kind, first, count, scale, shift, graze) = (a[1].clone(), g(2) as u64, g(3) as u64, g(4), g(5), g(6));
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    std::panic::set_hook(Box::new(|_| {}));
    for id in first..first + count {
        let mut r = R(id.wrapping_mul(0x1234567) ^ 0xC0BE);
        let sh = r.v() * shift;
        let p = |x: Vec3<f64>| Point3::new(0., 0., 0.) + x * scale + sh;
        // the partner, and a cone with its apex on it
        let qb = if kind == "ks" { Q::Sph(p(r.v() * 0.5), r.r(0.3, 0.9) * scale) } else if kind == "kc" { Q::Cyl(p(r.v() * 0.5), r.v(), (if graze == 3. { r.r(0.12, 0.4) } else { r.r(0.2, 0.8) }) * scale) } else { Q::Cone(p(r.v() * r.u()), r.v(), r.r(0.2, 1.1)) };
        let (b0, v0) = qb.ruling(r.r(0., TAU));
        let along = r.r(0.2, 1.5) * scale;
        let mut apex = b0 + v0 * along;
        let n = geom_brep::implicit_gradient(&qb.surf(), apex).normalize();
        // mode: 0 random sphere by the apex, 1 a sphere that runs along an arc of it, 2 the apex off the partner
        let ev = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok()); let mut off = 0.;
        if graze == 2. { off = eps * 10f64.powf(r.r(-1.5, 5.)) * if r.u() < 0.5 { -1. } else { 1. }; if let Some(o) = ev("R_OFF") { off = o; } apex = apex + n * off; }
        let (kd, ka) = loop { let d = r.v(); let a = r.r(0.2, 1.1); // the partner's tangent plane cuts the cone
            if (d.dot(n)).abs() < a.sin() * 0.97 { break (d, a) } };
        let qa = Q::Cone(apex, kd, ka);
        let rad = r.r(0.3, 1.0) * scale;
        let depth = scale * 10f64.powf(r.r(-6.5, -1.)) * if r.u() < 0.35 { 1. } else { -1. }; let depth = ev("R_DEP").unwrap_or(depth);
        let way = if graze == 1. {
            // an arc's direction at the apex: in the plane, at ka to kd
            let e = (kd - n * kd.dot(n)).normalize(); let f = n.cross(e); let ct = ka.cos() / kd.dot(e);
            let st = (1. - ct * ct).max(0.).sqrt() * if r.u() < 0.5 { 1. } else { -1. };
            let t = e * ct + f * st; let u = r.v(); let u = (u - t * u.dot(t)).normalize();
            (u + t * (10f64.powf(r.r(-5., -0.5)) * if r.u() < 0.5 { 1. } else { -1. })).normalize()
        } else { r.v() };
        // mode 3: the apex barely inside, an arc of it curving out of the sphere there
        let (rad, depth, way) = if graze == 3. {
            let e = (kd - n * kd.dot(n)).normalize(); let f = n.cross(e); let ct = ka.cos() / kd.dot(e);
            let st = (1. - ct * ct).max(0.).sqrt() * if r.u() < 0.5 { 1. } else { -1. };
            let t = e * ct + f * st; let out = n * if kind == "kc" { 1. } else if r.u() < 0.5 { 1. } else { -1. };
            let u = (out + r.v() * 0.4); let u = (u - t * u.dot(t)).normalize();
            (r.r(0.7, 1.6) * scale, eps * 10f64.powf(r.r(1.05, 2.8)), (u + t * (10f64.powf(r.r(-5., -1.5)) * if r.u() < 0.5 { 1. } else { -1. })).normalize())
        } else { (rad, depth, way) };
        let c = apex + way * (rad - depth);
        let mut pts: Vec<Point3<f64>> = vec![];
        for (x, y) in [(&qa, &qb), (&qb, &qa)] {
            for k in 0..3000 { let (b, v) = x.ruling(TAU * k as f64 / 3000.);
                for t in y.roots(b, v) { let q = b + v * t; if (q - c).norm() < 20. * scale { pts.push(q) } } } }
        let ball = ExtentBall::fixture(c, rad);
        let inside: Vec<Point3<f64>> = pts.iter().copied().filter(|q| (*q - c).norm() < rad).collect();
        let mut line = format!("{id} d{depth:.0e} off{off:.1e}");
        for (x, y) in [(&qa, &qb), (&qb, &qa)] {
            let (sx, sy) = (x.surf(), y.surf());
            let t0 = std::time::Instant::now();
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                match geom_brep::pair_section(&sx, &sy, Some(ball), None::<geom_core::NoLane>, band) {
                    Err(e) => format!("read: {}", short(format!("{e:?}"))),
                    Ok(SectionRead::Built(s)) => match s.carry(Some(SsiLane::marched()), band) {
                        Err(e) => format!("CARRY: {}", short(format!("{e:?}"))),
                        Ok(cs) => {
                            let (mut lo, mut op, mut nd) = (0, 0, 0);
                            let mut poly: Vec<(Vec<Point3<f64>>, f64)> = vec![];
                            let mut bad = String::new();
                            for k in cs.components() {
                                if k.closed() { lo += 1 } else if format!("{:?}", k.shape).contains("nodes: NodeEnds { from: None, to: None }") || !format!("{:?}", k.shape).contains("Some") { op += 1 } else { nd += 1 }
                                let (a, b) = k.span();
                                let n = 1500;
                                let ps: Vec<_> = (0..=n).map(|i| k.carrier().eval(a + (b - a) * i as f64 / n as f64)).collect();
                                for q in &ps { for s in [&sx, &sy] { let d = geom_brep::implicit_residual(s, *q).abs(); if d > eps.max(1e-12 * shift.max(scale)) * 3. { bad = format!(" OFFLOCUS"); } }
                                    if (*q - c).norm() > rad + k.pad + 10. * eps { bad = format!(" OUTSIDE{:.0e}", (*q - c).norm() - rad); } }
                                if !k.closed() { for q in [ps[0], ps[n]] { let off = ((q - c).norm() - rad).abs().min((q - apex).norm()); if off > 4. * eps { bad = format!(" END_OFF{off:.0e}"); } }
                                    for w in ps.windows(3) { let (a, b) = (w[1] - w[0], w[2] - w[1]); if a.norm() > 1e-9 * scale && b.norm() > 1e-9 * scale && a.normalize().dot(b.normalize()) < 0.0 { bad = format!(" TURNS"); } } }
                                poly.push((ps, k.pad));
                            }
                            // every sample inside is beside some component
                            let mut worst = 0f64;
                            for q in inside.iter().step_by(1 + inside.len() / 800) {
                                let d = poly.iter().flat_map(|(ps, _)| ps.windows(2)).map(|w| { let e = w[1] - w[0]; let l = e.dot(e); let t = if l > 0. { ((*q - w[0]).dot(e) / l).clamp(0., 1.) } else { 0. }; (*q - (w[0] + e * t)).norm() }).fold(f64::INFINITY, f64::min);
                                // depth inside: a stub shorter than band may be lost
                                let depth = rad - (*q - c).norm();
                                if depth > 20. * eps { worst = worst.max(d) }
                            }
                            if worst > 1e-3 * scale { bad += &format!(" MISSED{worst:.0e}"); }
                            if std::env::var_os("R_PTS").is_some() { let c: Vec<usize> = cs.components().iter().map(|k| match k.carrier().curve() { geom::Curve3::Nurbs(n) => n.control().len(), _ => 0 }).collect(); let h: f64 = poly.iter().flat_map(|(p, _)| p.iter()).map(|p| p.x + 3. * p.y + 7. * p.z).sum(); bad += &format!(" pts{c:?} sum{h:?}"); }
                            format!("ok {lo}l {op}o {nd}n{bad}")
                        }
                    },
                    Ok(_) => "elsewhere".into(),
                }
            })).unwrap_or_else(|e| format!("PANIC {}", short(e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())));
            line += &format!(" | {out} @{}ms", t0.elapsed().as_millis());
        }
        println!("{line}");
    }
}
