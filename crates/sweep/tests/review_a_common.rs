//! Reviewer probe: C2 quintic Hermite splines over exact curves given by 2-jets.
#![allow(dead_code)]
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use std::sync::Arc;

/// Value, first and second derivative.
#[derive(Clone, Copy, Debug)]
pub struct J(pub f64, pub f64, pub f64);
impl J {
    pub fn c(x: f64) -> J {
        J(x, 0.0, 0.0)
    }
    pub fn var(s: f64) -> J {
        J(s, 1.0, 0.0)
    }
    pub fn add(self, o: J) -> J {
        J(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    pub fn mul(self, o: J) -> J {
        J(
            self.0 * o.0,
            self.1 * o.0 + self.0 * o.1,
            self.2 * o.0 + 2.0 * self.1 * o.1 + self.0 * o.2,
        )
    }
    pub fn k(self, k: f64) -> J {
        J(self.0 * k, self.1 * k, self.2 * k)
    }
    pub fn sin(self) -> J {
        let (s, c) = self.0.sin_cos();
        J(s, c * self.1, c * self.2 - s * self.1 * self.1)
    }
    pub fn cos(self) -> J {
        let (s, c) = self.0.sin_cos();
        J(c, -s * self.1, -s * self.2 - c * self.1 * self.1)
    }
}
pub type V3J = [J; 3];

/// C2 quintic: each knot three times inside, the controls by the blossom of the pieces.
pub fn spline(n: usize, f: &dyn Fn(f64) -> V3J) -> Curve3<f64> {
    let h = 1.0 / n as f64;
    let p = |j: &V3J| Vec3::new(j[0].0, j[1].0, j[2].0);
    let d = |j: &V3J| Vec3::new(j[0].1, j[1].1, j[2].1);
    let dd = |j: &V3J| Vec3::new(j[0].2, j[1].2, j[2].2);
    let ends: Vec<V3J> = (0..=n).map(|i| f(i as f64 * h)).collect();
    let bez: Vec<[Vec3<f64>; 6]> = (0..n)
        .map(|i| {
            let (a, b) = (&ends[i], &ends[i + 1]);
            let (a0, a1, a2) = (p(a), d(a) * h, dd(a) * (h * h));
            let (b0, b1, b2) = (p(b), d(b) * h, dd(b) * (h * h));
            [
                a0,
                a0 + a1 * 0.2,
                a0 + a1 * 0.4 + a2 * 0.05,
                b0 - b1 * 0.4 + b2 * 0.05,
                b0 - b1 * 0.2,
                b0,
            ]
        })
        .collect();
    let mut at: Vec<usize> = vec![0; 6];
    for i in 1..n {
        at.extend([i; 3]);
    }
    at.extend([n; 6]);
    let ctl = (0..at.len() - 6)
        .map(|i| {
            let w = &at[i + 1..i + 6];
            let seg = (w[2]).min(n - 1); // the middle knot: a piece beside it is in the control's reach
            let mut c = bez[seg];
            for r in 0..5 {
                let t = w[r] as f64 - seg as f64;
                for k in 0..5 - r {
                    c[k] = c[k] * (1.0 - t) + c[k + 1] * t;
                }
            }
            Point3::origin() + c[0]
        })
        .collect::<Vec<_>>();
    let knots = at.iter().map(|&i| i as f64 / n as f64).collect();
    let w = vec![1.0; ctl.len()];
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(knots, 5).unwrap(), ctl, w).unwrap(),
    ))
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    pub fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
}
