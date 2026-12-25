//! Review probe: `along_faces` against traced intersections of random
//! analytic pairs.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::sync::Arc;

use super::*;
use geom::{Curve3, Frame, NurbsCurve3, Radius, Surface};
use geom_brep::{implicit_gradient as grad, implicit_residual as res};
use geom_core::Tol;
use geom_core::spline::KnotVector;
type P = Point3<f64>;
type V = Vec3<f64>;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.u()).exp()
    }
    fn unit(&mut self) -> V {
        loop {
            let v = V::new(self.s(), self.s(), self.s());
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}

/// A surface through `q` with normal `n` (up to sign) there.
fn surface(r: &mut Rng, q: P, n: V, kind: usize, size: f64) -> Surface<f64> {
    let tol = Tol::witness();
    let t = {
        let w = r.unit();
        (w - n * w.dot(n)).normalize()
    };
    let b = n.cross(t);
    match kind {
        0 => Surface::Plane {
            frame: Frame::new(q, n, t),
        },
        1 => Surface::Cylinder {
            frame: Frame::new(q - n * size, t, n),
            radius: Radius::fixture(size, tol),
        },
        2 => Surface::Sphere {
            frame: Frame::new(q - n * size, t, n),
            radius: Radius::fixture(size, tol),
        },
        3 => {
            // half angle h: at q on ruling t', normal n.
            let h: f64 = 0.2 + 1.0 * r.u();
            // ruling direction t; axis in span(t,n): axis = t cos h - n sin h, so n·axis = -sin h.
            let axis = t * h.cos() - n * h.sin();
            let apex = q - t * (size / h.sin());
            Surface::Cone {
                frame: Frame::new(apex, axis, b),
                slope: geom::ConeSlope::fixture_half_angle(h),
            }
        }
        _ => {
            let (minor, major) = (size, size * (1.3 + 3.0 * r.u()));
            let phi = 6.283 * r.u();
            // outward normal at tube angle phi: rad cos + ax sin.
            let rad = n * phi.cos() - t * phi.sin();
            let ax = n * phi.sin() + t * phi.cos();
            let c = q - n * minor - rad * major;
            Surface::Torus {
                frame: Frame::new(c, ax, rad),
                ring: geom::RingTorus::fixture(major, minor, tol),
            }
        }
    }
}

fn newton(s: [&Surface<f64>; 2], mut x: P) -> P {
    for _ in 0..30 {
        let (g, h) = (grad(s[0], x), grad(s[1], x));
        let (a, b) = (res(s[0], x), res(s[1], x));
        let (gg, gh, hh) = (g.dot(g), g.dot(h), h.dot(h));
        let d = gg * hh - gh * gh;
        x = x - g * ((a * hh - b * gh) / d) - h * ((b * gg - a * gh) / d);
    }
    x
}
fn tangent(s: [&Surface<f64>; 2], x: P) -> V {
    grad(s[0], x)
        .normalize()
        .cross(grad(s[1], x).normalize())
        .normalize()
}

fn poly(points: Vec<P>) -> Curve3<f64> {
    let n = points.len();
    let mut k = vec![0.0];
    k.extend((0..n).map(|i| i as f64 / (n - 1) as f64));
    k.push(1.0);
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(k, 1).unwrap(), points, vec![1.0; n]).unwrap(),
    ))
}

#[test]
fn crossing_pairs() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x9e37_79b9_u64);
    let mut r = Rng(seed);
    #[allow(unused_assignments)]
    let (mut read, mut unread, mut over, mut wrong_way, mut worst) = (0, 0, 0, 0, 0.0_f64);
    let mut within = 0;
    let mut bins = [[0usize; 2]; 8];
    for i in 0..(std::env::var("N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4000))
    {
        let far = if i % 3 == 0 { 400.0 } else { 0.3 };
        let q = P::new(r.s() * far, r.s() * far, r.s() * far);
        let n1 = r.unit();
        let theta = r.log(1e-7, 1.57);
        let t = {
            let w = r.unit();
            (w - n1 * w.dot(n1)).normalize()
        };
        let n2 = n1 * theta.cos() + t.cross(n1) * theta.sin();
        let (z1, z2) = (r.log(1e-3, 30.0), r.log(1e-3, 30.0));
        let (k1, k2) = ((r.u() * 5.0) as usize, (r.u() * 5.0) as usize);
        let s1 = surface(&mut r, q, n1, k1, z1);
        let m2 = if r.u() < 0.5 { n2 } else { -n2 };
        let s2 = surface(&mut r, q, m2, k2, z2);
        let s = [&s1, &s2];
        // trace the strand from q along t
        let min = if k1 == 0 && k2 == 0 { 1.0 } else { z1.min(z2) };
        let len = min * r.log(1e-3, 0.5);
        let m = 200;
        let h = len / m as f64;
        let (mut x, mut d) = (q, t);
        let mut pts = vec![q];
        let mut good = true;
        for _ in 0..m {
            let g = tangent(s, x);
            let g = if g.dot(d) < 0.0 { -g } else { g };
            let y = newton(s, x + g * h);
            if !((y - x).norm() < 1.5 * h
                && (y - x).norm() > 0.5 * h
                && res(s[0], y).abs() < 1e-3 * eps + 1e-13 * far
                && res(s[1], y).abs() < 1e-3 * eps + 1e-13 * far)
            {
                good = false;
                break;
            }
            d = g;
            x = y;
            pts.push(x);
        }
        if !good {
            continue;
        }
        // displace the vertex off both faces by up to eps each.
        let (a, b) = (r.s() * eps, r.s() * eps);
        let across = t.cross(n1);
        let p = q + n1 * a + across * ((b - a * theta.cos()) / theta.sin());
        if res(s[0], p).abs() > eps || res(s[1], p).abs() > eps {
            continue;
        }
        pts[0] = p;
        for p in &mut pts[1..] {
            *p = *p + r.unit() * (0.3 * eps);
        }
        let c = poly(pts);
        let lever = geom_core::test_support::fixture_lever(len);
        let bin = ((theta.log10() + 7.0) as usize).min(7);
        let Some(got) = along_faces(s, &c, p, (0.0, 1.0), (lever, band)) else {
            unread += 1;
            bins[bin][1] += 1;
            continue;
        };
        read += 1;
        bins[bin][0] += 1;
        let truth = {
            let f = newton(s, p);
            let g = tangent(s, f);
            if g.dot(t) < 0.0 { -g } else { g }
        };
        let off = (got.dir.get() - truth).norm();
        if off > 1.0 {
            wrong_way += 1;
            if wrong_way < 6 {
                println!("WRONG WAY θ {theta:e} kinds {k1}{k2} sizes {z1} {z2} len {len} {got:?}");
            }
            continue;
        }
        match got.error {
            Error::Across { turn, .. } => {
                let ratio = off / (turn + 1e-13 / theta * (1.0 + far));
                worst = worst.max(ratio);
                if ratio > 1.0 {
                    over += 1;
                    if over < 6 {
                        println!("OVER {ratio} off {off:e} θ {theta:e} kinds {k1}{k2} {z1} {z2}");
                    }
                }
            }
            Error::Within { area, length } => {
                within += 1;
                let e = area / len.powi(2) + length / len;
                if off > 3.0 * e + 1e-12 / theta {
                    println!(
                        "within: θ {theta:e} off {off:e} err@len {e:e} len {len:e} {k1}{k2} {z1:e} {z2:e}"
                    );
                }
            }
        }
    }
    println!(
        "eps {eps:e} read {read} unread {unread} over {over} wrong {wrong_way} worst {worst} within {within} bins {bins:?}"
    );
    panic!("report");
}

/// Two faces tangent at `q`, the vertex up to ε off both, the edge one of
/// the four arms, walked by the zero of the true gap.
#[test]
fn tangent_pairs() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x1234_5678_9abc_u64);
    let mut r = Rng(seed);
    let (mut read, mut unread, mut wrong, mut worst) = (0, 0, 0, 0.0_f64);
    let mut worst_at = String::new();
    for i in 0..(std::env::var("N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4000)
        / 4)
    {
        let far = if i % 3 == 0 { 100.0 } else { 0.3 };
        let q = P::new(r.s() * far, r.s() * far, r.s() * far);
        let n = r.unit();
        let (z1, z2) = (r.log(1e-2, 30.0), r.log(1e-2, 30.0));
        let (k1, k2) = ((r.u() * 5.0) as usize, (r.u() * 5.0) as usize);
        let s1 = surface(&mut r, q, n, k1, z1);
        let m2 = if r.u() < 0.7 { n } else { -n };
        let s2 = surface(&mut r, q, m2, k2, z2);
        let s = [&s1, &s2];
        // the gap as heights over the tangent plane
        let u = {
            let w = r.unit();
            (w - n * w.dot(n)).normalize()
        };
        let v = n.cross(u);
        let height = |s: &Surface<f64>, x: P| {
            let mut h = 0.0;
            for _ in 0..40 {
                let y = x + n * h;
                h -= res(s, y) / grad(s, y).dot(n);
            }
            h
        };
        let gap = |x: f64, y: f64| {
            let b = q + u * x + v * y;
            height(s[1], b) - height(s[0], b)
        };
        let min = z1.min(z2);
        // arms at a small radius
        let small = 1e-3 * min;
        let ring = |rho: f64, a: f64| gap(rho * a.cos(), rho * a.sin()) / (rho * rho);
        let mut arms = vec![];
        let m = 720;
        for j in 0..m {
            let (a, b) = (
                6.283185307179586 * j as f64 / m as f64,
                6.283185307179586 * (j + 1) as f64 / m as f64,
            );
            let (fa, fb) = (ring(small, a), ring(small, b));
            if fa * fb < 0.0 {
                let (mut lo, mut hi) = (a, b);
                for _ in 0..50 {
                    let c = 0.5 * (lo + hi);
                    if ring(small, c) * fa > 0.0 {
                        lo = c
                    } else {
                        hi = c
                    }
                }
                arms.push(lo);
            }
        }
        if arms.len() != 4 {
            continue;
        }
        let j = (r.u() * 4.0) as usize;
        let len = min * r.log(3e-2, 0.45);
        // walk the arm outward
        let steps = 100;
        let mut pts = vec![q];
        let mut ang = arms[j];
        let mut good = true;
        for k in 1..=steps {
            let rho = (len * k as f64 / steps as f64).max(1e-3 * min);
            let f = |a: f64| ring(rho, a);
            let w = 0.05;
            let (mut lo, mut hi) = (ang - w, ang + w);
            let (fl, fh) = (f(lo), f(hi));
            if !(fl * fh < 0.0) {
                good = false;
                break;
            }
            for _ in 0..50 {
                let c = 0.5 * (lo + hi);
                if f(c) * fl > 0.0 { lo = c } else { hi = c }
            }
            ang = lo;
            let (x, y) = (rho * ang.cos(), rho * ang.sin());
            let b = q + u * x + v * y;
            pts.push(b + n * height(s[0], b));
        }
        if !good {
            continue;
        }
        // true direction at the node: extrapolate the zero of the form
        let dir_at = |rho: f64| {
            let mut lo = arms[j] - 0.03;
            let mut hi = arms[j] + 0.03;
            let fl = ring(rho, lo);
            if fl * ring(rho, hi) > 0.0 {
                return f64::NAN;
            }
            for _ in 0..50 {
                let c = 0.5 * (lo + hi);
                if ring(rho, c) * fl > 0.0 {
                    lo = c
                } else {
                    hi = c
                }
            }
            lo
        };
        let a0 = 2.0 * dir_at(small) - dir_at(2.0 * small);
        let truth = u * a0.cos() + v * a0.sin();
        let p = q + n * (r.s() * 0.9 * eps);
        pts[0] = p;
        // an end slope a radian off, back within a few eps
        let side = n.cross(truth);
        let kink = p + (truth + side * (3.0 * r.s())) * (0.3 * eps);
        pts.insert(1, kink);
        let c = poly(pts);
        let lever = geom_core::test_support::fixture_lever(len);
        let Some(got) = along_faces(s, &c, p, (0.0, 1.0), (lever, band)) else {
            unread += 1;
            continue;
        };
        read += 1;
        let off = (got.dir.get() - truth).norm();
        if off > 0.02 {
            wrong += 1;
            if wrong < 8 {
                println!(
                    "WRONG ARM off {off} kinds {k1}{k2} {z1} {z2} len {len} arms {arms:?} j {j} {got:?}"
                );
            }
        } else if off > worst {
            worst = off;
            worst_at = format!("{k1}{k2} {z1:e} {z2:e}");
        }
    }
    println!(
        "eps {eps:e} tangent read {read} unread {unread} wrong {wrong} worst {worst:e} {worst_at}"
    );
    panic!("report");
}

/// A spline seam: both faces one surface.
#[test]
fn seam_of_one_surface() {
    let s = Surface::Cylinder {
        frame: Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        radius: Radius::fixture(1.0, Tol::witness()),
    };
    let a = P::new(1.0, 0.0, 0.0);
    let c = poly(vec![a, a + V::unit_z() * 0.5, a + V::unit_z()]);
    let lever = geom_core::test_support::fixture_lever(1.0);
    println!(
        "seam eps: {:?}",
        along_faces(
            [&s, &s],
            &c,
            a,
            (0.0, 1.0),
            (lever, Band::linear(Tol::witness()).unwrap())
        )
    );
    panic!("report");
}
