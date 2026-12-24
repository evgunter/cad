//! Review probe: `circles_apart` against the distance itself.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use super::*;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Bounds, Interval};

pub(crate) struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn within(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    pub fn log(&mut self, a: f64, b: f64) -> f64 { self.within(a.ln(), b.ln()).exp() }
    pub fn sign(&mut self) -> f64 { if self.next() < 0.5 { -1.0 } else { 1.0 } }
    pub fn pick<X: Copy>(&mut self, xs: &[X]) -> X { xs[(self.next() * xs.len() as f64) as usize] }
    pub fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.within(-1.0, 1.0), self.within(-1.0, 1.0), self.within(-1.0, 1.0));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v / n; }
        }
    }
}

#[test]
fn review_the_bound_is_never_over_the_distance() {
    let t0 = std::time::Instant::now();
    let mut r = Rng(7);
    let (mut n, mut pos, mut worst, mut worst_i) = (0, 0, f64::MIN, f64::MIN);
    let mut over = [0usize; 6];
    let mut bad = Vec::new();
    while t0.elapsed().as_secs() < 25 {
        n += 1;
        let ra = r.log(2e-5, 100.0);
        let near = r.log(1e-12, 1.0) * ra;
        let rb = if r.next() < 0.7 { (ra + r.sign() * near).abs().max(2e-5) } else { r.log(2e-5, 100.0) };
        let axis = r.dir();
        let side = axis.cross(r.dir()).normalize();
        let turn = match (r.next() * 6.0) as u8 {
            0 => 0.0, 1 => r.log(1e-17, 1e-14), 2 => r.log(1e-14, 1.0),
            3 => FRAC_PI_2 + r.sign() * r.log(1e-17, 1e-2),
            4 => PI - r.log(1e-17, 1.0), _ => r.within(0.0, PI),
        };
        let bend = axis * turn.cos() + side * turn.sin();
        let unit = |v: Vec3<f64>, r: &mut Rng| v * (1.0 + r.within(-4.0, 4.0) * f64::EPSILON);
        let far = r.pick(&[0.0, 1.0, 1000.0]);
        let ca = Point3::origin() + r.dir() * far;
        let h = r.pick(&[0.0, 1.0]) * r.sign() * r.log(1e-12, 1.0) * ra;
        let off = r.pick(&[0.0, 1.0]) * r.log(1e-14, 1.0) * near;
        let aside = axis.cross(r.dir()).normalize();
        let cb = ca + axis * h + aside * off;
        let mk = |c: Point3<f64>, n: Vec3<f64>, rad: f64, r: &mut Rng| {
            let u = n.cross(r.dir()).normalize();
            geom::Circle::new(geom::Frame::new(c, unit(n, r), unit(u, r)), geom_core::Size::fixture(rad))
        };
        let (a, b) = (mk(ca, axis, ra, &mut r), mk(cb, bend, rb, &mut r));
        // The distance from a point of b to a, by a's stored frame.
        let bc = geom::Curve3::Circle(b);
        let to = |t: f64| {
            let w = bc.eval(t) - a.frame().origin();
            let nn = a.frame().axis().normalize();
            let h = w.dot(nn);
            (w.cross(nn).norm() - ra).hypot(h)
        };
        let k = 96;
        let (mut best, mut at) = (f64::MAX, 0.0);
        for i in 0..k { let t = TAU * i as f64 / k as f64; if to(t) < best { best = to(t); at = t; } }
        let (mut lo, mut hi) = (at - TAU / k as f64, at + TAU / k as f64);
        for _ in 0..60 { let (x, y) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0); if to(x) < to(y) { hi = y } else { lo = x } }
        best = best.min(to(0.5 * (lo + hi)));
        let ulp = f64::EPSILON * (ra.max(rb) + 2.0 * far + (cb - ca).norm());
        let said = circles_apart(&a, &b);
        if said > 0.0 { pos += 1; }
        let ex = (said - best) / ulp;
        if ex > worst { worst = ex; }
        if ex > 16.0 { bad.push((said, best, turn, h, off, ra, rb)); }
        let up = |c: &geom::Circle<f64>| match geom::Curve3::Circle(*c).fixture_at(geom_core::lift::Embed) { geom::Curve3::<Interval>::Circle(c) => c, _ => unreachable!() };
        let i = circles_apart(&up(&a), &up(&b));
        let lo = i.ends().map(|e| e.lo()).unwrap();
        worst_i = worst_i.max((lo - best) / ulp);
        for m in 2..6u8 {
            if as_mutant(m, || circles_apart(&a, &b)) > best + 16.0 * ulp { over[m as usize] += 1; }
        }
    }
    println!("{n} pairs, {pos} positive; worst excess {worst:.2} ulps f64, {worst_i:.2} Interval lo; mutants over {over:?}; bad {:?}", &bad[..bad.len().min(5)]);
    assert!(bad.is_empty());
}
