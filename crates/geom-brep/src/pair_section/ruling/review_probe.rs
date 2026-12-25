//! Review probes on the closed form itself.
#![allow(clippy::all, clippy::pedantic)]
use geom_core::{Band, Point3, Vec3};
use super::{Cell, Form, RuledCone};
use crate::ExtentBall;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn pm(&mut self) -> f64 { if self.u() < 0.5 { 1.0 } else { -1.0 } }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}

/// (ruled, x, phi, partner radial miss closure data)
fn make(r: &mut R, al: f64, be: Option<f64>, w: f64, s: f64, gap: f64, small: f64) -> (RuledCone<f64>, Point3<f64>, f64) {
    let n = r.dir();
    let h = n.cross(r.dir()).normalize();
    let k = n.cross(h);
    let x = Point3::origin() + r.dir() * (s * r.r(0., 1.));
    let across = h * w.cos() + k * w.sin();
    let l1 = s * small * r.r(0.3, 2.0) * r.pm();
    let l2 = s * r.r(0.3, 2.0) * r.pm();
    let side = r.pm();
    let on = x + n * gap;
    let axis = (h * al.cos() - n * al.sin()).normalize();
    let apex = x - h * l1;
    let line = |o, d: Vec3<f64>| { let d = d.normalize(); let f = geom::Frame::new(o, d, d.orthonormal_basis().0); geom::Line { origin: o, dir: f.axis_unit() } };
    let partner = match be {
        None => { let rad = s * r.r(0.05, 1.0); let o = on - n * (side * rad); let d = across.normalize();
            Form::cylinder(line(o + d * d.dot(apex - o), d), rad) }
        Some(b) => Form::cone(line(on - across * l2, across * b.cos() - n * (side * b.sin())), b.cos()),
    };
    let e = n * al.cos() + h * al.sin();
    let (st, ct) = r.r(0.1, 6.0).sin_cos();
    let seam = e * ct + axis.cross(e) * st;
    let ruled = RuledCone { apex, axis, n: seam, m: axis.cross(seam), sc: al.sin_cos(), partner, lever: ExtentBall::fixture(x, 1.2 * s).lever_from(apex) };
    (ruled, x, (-st).atan2(ct))
}
fn misses(ruled: &RuledCone<f64>, q: Point3<f64>) -> (f64, f64) {
    let split = |w: Vec3<f64>, d: Vec3<f64>| { let u = w.dot(d); (u.abs(), (w - d * u).norm()) };
    let (u, o) = split(q - ruled.apex, ruled.axis);
    let own = o * ruled.sc.1 - u * ruled.sc.0;
    let (u, o) = split(q - ruled.partner.at, ruled.partner.d);
    (own, ruled.partner.cos.map_or_else(|| o - ruled.partner.radius.unwrap(), |c| o * c - u * (1. - c * c).sqrt()))
}
fn old_point(ruled: &RuledCone<f64>, phi: f64) -> Point3<f64> {
    let cell = Cell::at(phi);
    let v = ruled.dir(&cell).mid() - Point3::origin();
    let q = ruled.quadratic(&cell);
    let (p2, p1) = (0.5 * (q.p2.lo + q.p2.hi), 0.5 * (q.p1.lo + q.p1.hi));
    ruled.apex + v * (-p1 / (2.0 * p2))
}
fn q(v: &mut Vec<f64>, f: f64) -> f64 { v.sort_by(|a, b| a.total_cmp(b)); v[((v.len() - 1) as f64 * f) as usize] }

#[test]
fn r1_everywhere() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    for al in [0.02, 0.3, 0.785, 1.2, 1.5, 1.55] {
        for be in [None, Some(0.02), Some(0.785), Some(1.5)] {
            for s in [1e-3, 1.0, 1e3] {
                let (mut off, mut old, mut own, mut par, mut refused) = (vec![], vec![], vec![], vec![], 0);
                let mut r = R(77);
                for _ in 0..3000 {
                    let w = r.r(0.1, 3.0416) * r.pm();
                    let (ruled, x, phi) = make(&mut r, al, be, w, s, 0.0, 1.0);
                    match ruled.crossing(phi + r.r(-1e-3, 1e-3), band) {
                        Ok(c) => { off.push((c.point - x).norm() / s); let (a, b) = misses(&ruled, c.point); own.push(a.abs() / s); par.push(b.abs() / s); }
                        Err(_) => refused += 1,
                    }
                    old.push((old_point(&ruled, phi) - x).norm() / s);
                }
                println!("al={al} be={be:?} s={s:e}: refused {refused} new med {:.1e} max {:.1e} | old med {:.1e} max {:.1e} | own {:.1e} partner {:.1e}",
                    q(&mut off, 0.5), q(&mut off, 1.0), q(&mut old, 0.5), q(&mut old, 1.0), q(&mut own, 1.0), q(&mut par, 1.0));
            }
        }
    }
}

/// How far the angle can be off before the pick is wrong / refuses, as a function of al, w; smallest margin.
#[test]
fn r2_pick() {
    for eps in [1e-6, 1e-9] {
        let band = Band::new(eps, eps * 10.0).unwrap();
        for al in [0.02, 0.785, 1.5] { for w in [1e-3, 1e-2, 0.1, 1.0] { for s in [1e-3, 1.0] {
            let mut r = R(5);
            let (ruled, x, phi) = make(&mut r, al, Some(0.5), w, s, 0.0, 1.0);
            let right = |d: f64| match ruled.crossing(phi + d, band) { Ok(c) => if (c.point - x).norm() < 1e-4 * s { 'y' } else { 'N' }, Err(_) => '-' };
            let line: String = [0.0, 1e-6, 1e-4, 1e-3, 1e-2, 0.1, 0.3, 1.0, 1.5, 2.0, 3.0].iter().flat_map(|&d| [right(d), right(-d), ' ']).collect();
            println!("eps={eps:e} al={al} w={w} s={s:e}: {line}");
        }}}
    }
}

#[test]
fn r7_loss() {
    let band = Band::new(1e-13, 1.1e-13).unwrap();
    for w in [1e-1, 1e-2, 1e-3, 1e-4] {
        let (mut new, mut old, mut ratio, mut surf) = (vec![], vec![], vec![], vec![]);
        let mut r = R(9);
        for _ in 0..4000 {
            let (al, be) = (r.r(0.1, 1.4), r.r(0.1, 1.4));
            let (ruled, x, phi) = make(&mut r, al, Some(be), w, 1.0, 0.0, 1.0);
            let Ok(c) = ruled.crossing(phi, band) else { continue };
            let (a, b) = ((c.point - x).norm(), (old_point(&ruled, phi) - x).norm());
            new.push(a * w * w); old.push(b * w * w); ratio.push(b / a.max(1e-300));
            let (p, q) = misses(&ruled, c.point); surf.push(p.abs().max(q.abs()));
        }
        println!("w={w:e} n={} new*w2 med {:.1e} p99 {:.1e} max {:.1e} | old*w2 med {:.1e} max {:.1e} | med ratio {:.1} | off surfaces max {:.1e}", new.len(), q(&mut new, 0.5), q(&mut new, 0.99), q(&mut new, 1.0), q(&mut old, 0.5), q(&mut old, 1.0), q(&mut ratio, 0.5), q(&mut surf, 1.0));
    }
}

#[test]
fn r5_gap() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    for be in [None, Some(0.02), Some(0.5), Some(1.5)] { for wmin in [0.9, 0.1, 0.02] {
        let (mut own, mut par, mut slide) = (vec![], vec![], vec![]);
        let mut r = R(3);
        for _ in 0..3000 {
            let al = r.r(0.02, 1.5);
            let w = r.r(wmin, 2.0 * wmin.min(0.7));
            let g = 9e-10 * r.pm(); let (ruled, x, phi) = make(&mut r, al, be, w, 1.0, g, 1.0);
            let Ok(c) = ruled.crossing(phi, band) else { continue };
            let (a, b) = misses(&ruled, c.point); own.push(a.abs()); par.push(b.abs() / 9e-10); slide.push((c.point - x).norm());
        }
        println!("be={be:?} w~{wmin}: n={} own max {:.1e} partner/gap med {:.4} max {:.4} slide med {:.1e} max {:.1e}", own.len(), q(&mut own, 1.0), q(&mut par, 0.5), q(&mut par, 1.0), q(&mut slide, 0.5), q(&mut slide, 1.0));
    }}
}

#[test]
fn r4_sphere() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut r = R(1);
    let (mut ruled, x, phi) = make(&mut r, 0.6, None, 1.0, 1.0, 0.0, 1.0);
    for d in [ruled.axis, Vec3::unit_z()] {
        ruled.partner = Form::sphere(x - Vec3::unit_x() * 0.3, d, 0.3);
        println!("sphere d={d:?}: {:?}", ruled.crossing(phi, band).map(|c| (c.point - x).norm()));
    }
}
