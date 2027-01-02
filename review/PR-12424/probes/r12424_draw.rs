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
enum Q { Cyl(Point3<f64>, Vec3<f64>, f64), Cone(Point3<f64>, Vec3<f64>, f64) }
impl Q {
    fn surf(&self) -> Surface<f64> {
        match *self {
            Q::Cyl(o, d, r) => Surface::Cylinder { frame: geom::Frame::new(o, d, d.orthonormal_basis().0), radius: geom::Radius::fixture(r, Tol::witness()) },
            Q::Cone(o, d, a) => Surface::Cone(geom::Cone::at_apex(geom::Frame::new(o, d, d.orthonormal_basis().0), geom::ConeSlope::fixture_half_angle(a))),
        }
    }
    fn o(&self) -> Point3<f64> { match *self { Q::Cyl(o, ..) | Q::Cone(o, ..) => o } }
    fn ruling(&self, phi: f64) -> (Point3<f64>, Vec3<f64>) {
        match *self {
            Q::Cyl(o, d, r) => { let (n, m) = d.orthonormal_basis(); (o + (n * phi.cos() + m * phi.sin()) * r, d) }
            Q::Cone(o, d, a) => { let (n, m) = d.orthonormal_basis(); (o, d * a.cos() + (n * phi.cos() + m * phi.sin()) * a.sin()) }
        }
    }
    fn roots(&self, b: Point3<f64>, v: Vec3<f64>) -> Vec<f64> {
        let (a2, a1, a0) = match *self {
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
        let mut r = R(id.wrapping_mul(0x1234567) ^ 0xABCDEF);
        let sh = r.v() * shift;
        let p = |x: Vec3<f64>| Point3::new(0., 0., 0.) + x * scale + sh;
        let mk = |r: &mut R, cone: bool| { let (v, d) = (r.v() * r.u(), r.v());
            if cone { Q::Cone(p(v * 1.5), d, r.r(0.15, 1.2)) } else { Q::Cyl(p(v * 0.5), d, r.r(0.15, 0.8) * scale) } };
        let (qa, qb) = match kind.as_str() { "cc" => (mk(&mut r, false), mk(&mut r, false)), "kc" => (mk(&mut r, true), mk(&mut r, false)), _ => (mk(&mut r, true), mk(&mut r, true)) };
        // the section, sampled on a's rulings and b's
        let mut pts: Vec<Point3<f64>> = vec![];
        for (x, y) in [(&qa, &qb), (&qb, &qa)] {
            for k in 0..3000 { let (b, v) = x.ruling(TAU * k as f64 / 3000.);
                for t in y.roots(b, v) { let q = b + v * t; if (q - p(Vec3::zero())).norm() < 20. * scale { pts.push(q) } } } }
        if pts.is_empty() { println!("{id} EMPTY"); continue; }
        // ball: about a point near the section; radius random, or beside an extremum of the distance
        let c = pts[(r.u() * pts.len() as f64) as usize] + r.v() * (r.u() * 0.8 * scale);
        let mut rad = r.r(0.15, 1.6) * scale;
        if graze > 0. {
            // a local extremum of the distance along the section on a's rulings
            let mut ds: Vec<f64> = vec![];
            for w in 0..2 { let mut prev: Vec<f64> = vec![]; let mut pp: Vec<f64> = vec![];
                let _ = w; for k in 0..6000 { let (b, v) = qa.ruling(TAU * k as f64 / 6000.); let now: Vec<f64> = qb.roots(b, v).iter().map(|t| (b + v * *t - c).norm()).collect();
                if now.len() == 2 && prev.len() == 2 && pp.len() == 2 { for j in 0..2 { if (prev[j] - pp[j]) * (now[j] - prev[j]) < 0. && (prev[j]-pp[j]).abs() < 0.02*scale { ds.push(prev[j]) } } }
                pp = prev; prev = now; } }
            ds.retain(|d| *d > 0.1 * scale && *d < 4. * scale);
            if ds.is_empty() { println!("{id} NOEXT"); continue; }
            let d = ds[(r.u() * ds.len() as f64) as usize];
            rad = d + (if r.u() < 0.5 { -1. } else { 1. }) * graze * scale * 10f64.powf(r.r(-2., 0.));
        }
        let ball = ExtentBall::fixture(c, rad);
        let inside: Vec<Point3<f64>> = pts.iter().copied().filter(|q| (*q - c).norm() < rad).collect();
        let mut line = format!("{id}");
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
                                if !k.closed() && nd == 0 { for q in [ps[0], ps[n]] { let off = ((q - c).norm() - rad).abs(); if off > 4. * eps { bad = format!(" END_OFF_SPHERE{off:.0e}"); } } }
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
