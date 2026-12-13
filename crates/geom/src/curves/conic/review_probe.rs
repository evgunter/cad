//! Review 9150-r2 probes (not suite rows): every `ConicPoly` bound
//! against an exact dyadic oracle of the stored numbers, the scalar's own
//! sines and cosines taken as exact.
#![allow(clippy::all, clippy::pedantic, dead_code)]

use super::{ConicPoly, Position};
use crate::curves::conic::Held;
use geom_core::{Point3, Real, Vec3};
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

/// `m·2^e`, exact.
#[derive(Clone, Debug)]
pub struct D {
    m: BigInt,
    e: i64,
}

impl D {
    pub fn f(x: f64) -> D {
        if x == 0.0 {
            return D { m: BigInt::zero(), e: 0 };
        }
        let bits = x.to_bits();
        let sign = if bits >> 63 == 1 { -1 } else { 1 };
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = bits & ((1u64 << 52) - 1);
        let (mant, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1u64 << 52), exp - 1075)
        };
        D { m: BigInt::from(mant) * sign, e }
    }
    pub fn zero() -> D {
        D { m: BigInt::zero(), e: 0 }
    }
    pub fn add(&self, o: &D) -> D {
        if self.m.is_zero() {
            return o.clone();
        }
        if o.m.is_zero() {
            return self.clone();
        }
        let e = self.e.min(o.e);
        let a = &self.m << ((self.e - e) as usize);
        let b = &o.m << ((o.e - e) as usize);
        D { m: a + b, e }
    }
    pub fn neg(&self) -> D {
        D { m: -self.m.clone(), e: self.e }
    }
    pub fn sub(&self, o: &D) -> D {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &D) -> D {
        D { m: &self.m * &o.m, e: self.e + o.e }
    }
    pub fn sc(&self, k: f64) -> D {
        self.mul(&D::f(k))
    }
    pub fn to_f64(&self) -> f64 {
        if self.m.is_zero() {
            return 0.0;
        }
        let bits = self.m.bits() as i64;
        let shift = bits - 60;
        let (m, e) = if shift > 0 {
            (&self.m >> (shift as usize), self.e + shift)
        } else {
            (self.m.clone(), self.e)
        };
        m.to_f64().unwrap() * 2f64.powi(e as i32)
    }
    pub fn abs_f64(&self) -> f64 {
        self.to_f64().abs()
    }
    pub fn is_neg(&self) -> bool {
        self.m.is_negative()
    }
}

pub type J = [D; 5];

pub fn jconst(x: D) -> J {
    [x, D::zero(), D::zero(), D::zero(), D::zero()]
}
pub fn jadd(a: &J, b: &J) -> J {
    core::array::from_fn(|k| a[k].add(&b[k]))
}
pub fn jsub(a: &J, b: &J) -> J {
    core::array::from_fn(|k| a[k].sub(&b[k]))
}
pub fn jscale(a: &J, k: &D) -> J {
    core::array::from_fn(|i| a[i].mul(k))
}
pub fn jmul(a: &J, b: &J) -> J {
    let bin = [[1, 0, 0, 0, 0], [1, 1, 0, 0, 0], [1, 2, 1, 0, 0], [1, 3, 3, 1, 0], [1, 4, 6, 4, 1]];
    core::array::from_fn(|n| {
        (0..=n).fold(D::zero(), |acc, k| acc.add(&a[k].mul(&b[n - k]).sc(bin[n][k] as f64)))
    })
}

/// The exact jets of `κ`, `σ` at `θ`, the scalar's own sines taken as exact.
pub fn ks_jets(held: Held<f64>, theta: f64) -> (J, J) {
    let (s, c) = theta.sin_cos();
    let (k0, s0) = match held {
        Held::Centre => (D::f(c), D::f(s)),
        Held::Arc { phase: (c0, s0) } => {
            let (sh, _) = (theta * 0.5).sin_cos();
            let sh = D::f(sh);
            let k = sh.mul(&sh).sc(2.0).sub(&D::f(1.0).sub(&D::f(c0))).neg();
            (k, D::f(s).sub(&D::f(s0)))
        }
    };
    let (ds, dc) = (D::f(s), D::f(c));
    (
        [k0, ds.neg(), dc.neg(), ds.clone(), dc.clone()],
        [s0, dc.clone(), ds.neg(), dc.neg(), ds.clone()],
    )
}

/// The stated point's jets, coordinate by coordinate.
pub fn point_jets(p: &Position<f64>, theta: f64) -> [J; 3] {
    let (kj, sj) = ks_jets(p.held, theta);
    let (a, b) = p.semi;
    let s = [p.at.x, p.at.y, p.at.z];
    let u = [p.u.x, p.u.y, p.u.z];
    let v = [p.v.x, p.v.y, p.v.z];
    core::array::from_fn(|i| {
        let ua = D::f(a).mul(&D::f(u[i]));
        let vb = D::f(b).mul(&D::f(v[i]));
        jadd(&jadd(&jconst(D::f(s[i])), &jscale(&kj, &ua)), &jscale(&sj, &vb))
    })
}

pub fn dot3(x: &[J; 3], y: &[J; 3]) -> J {
    jadd(&jadd(&jmul(&x[0], &y[0]), &jmul(&x[1], &y[1])), &jmul(&x[2], &y[2]))
}

pub fn exact_sq(p: &Position<f64>, o: Point3<f64>, wall: Option<Vec3<f64>>, theta: f64) -> J {
    let pj = point_jets(p, theta);
    let oo = [o.x, o.y, o.z];
    let x: [J; 3] = core::array::from_fn(|i| jsub(&pj[i], &jconst(D::f(oo[i]))));
    let x = match wall {
        None => x,
        Some(w) => {
            let wj: [J; 3] = [jconst(D::f(w.x)), jconst(D::f(w.y)), jconst(D::f(w.z))];
            let along = dot3(&wj, &x);
            core::array::from_fn(|i| jsub(&x[i], &jmul(&wj[i], &along)))
        }
    };
    dot3(&x, &x)
}

pub fn exact_height(p: &Position<f64>, o: Point3<f64>, n: Vec3<f64>, theta: f64) -> J {
    let pj = point_jets(p, theta);
    let oo = [o.x, o.y, o.z];
    let nn = [n.x, n.y, n.z];
    let x: [J; 3] = core::array::from_fn(|i| jsub(&pj[i], &jconst(D::f(oo[i]))));
    let nj: [J; 3] = core::array::from_fn(|i| jconst(D::f(nn[i])));
    dot3(&x, &nj)
}

/// The polynomial's exact value for its coefficients' VALUES at θ (the
/// scalar's sines exact): to separate coefficient bounds from evaluation.
pub fn exact_of_values(f: &ConicPoly<f64>, theta: f64) -> J {
    let (kj, sj) = ks_jets(f.held, theta);
    let mut out = jconst(D::zero());
    let one = jconst(D::f(1.0));
    let d = usize::from(f.degree);
    for i in 0..=d {
        for j in 0..=d - i {
            let mut m = one.clone();
            for _ in 0..i {
                m = jmul(&m, &kj);
            }
            for _ in 0..j {
                m = jmul(&m, &sj);
            }
            out = jadd(&out, &jscale(&m, &D::f(f.c[i][j].value)));
        }
    }
    out
}

pub fn held(f: &ConicPoly<f64>) -> Held<f64> {
    f.held
}
pub fn coeff(f: &ConicPoly<f64>, i: usize, j: usize) -> geom_core::Rounded<f64> {
    f.c[i][j]
}
pub fn pos_parts(p: &Position<f64>) -> (Point3<f64>, Vec3<f64>, Vec3<f64>, Vec3<f64>, (f64, f64), Held<f64>) {
    (p.at, p.u, p.v, p.axis, p.semi, p.held)
}

#[cfg(test)]
#[path = "review_probe_rows.rs"]
mod rows;
