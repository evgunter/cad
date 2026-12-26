//! Following one solution along a straight move of the dimensions, or along a
//! misfit taken linearly to zero, with an interval proof of every piece.
//!
//! H(x, t) = F(x; p0 + t·(p1 − p0)) − (1 − t)·m. A piece is a time interval T and a
//! box Z round the line x(t) = xk + v·(t − tk). The Krawczyk test on
//! G(z, t) = H(x(t) + z, t), for all of T at once, proves that for each t in T the
//! moving box holds exactly one solution and that J is regular on it. The solution
//! at T's end is then enclosed tightly, and must lie in the next piece's box.
use crate::cons::*;
use crate::kraw::inverse;
use crate::num::*;
use crate::own::{extent, max_abs_diff};

pub struct Homotopy {
    pub cs: Vec<C>,
    vars: Vec<Vec<usize>>,
    pub p0: Vec<f64>,
    pub p1: Vec<f64>,
    /// the misfit at t = 0, row by row
    pub misfit: Vec<f64>,
}
/// One equation's nonzero partials, and its partial in t.
struct Row<S> {
    j: Vec<(usize, S)>,
    t: S,
}
impl Homotopy {
    pub fn edit(from: &[C], to: &[C]) -> Homotopy {
        Homotopy {
            vars: from.iter().map(|c| c.vars()).collect(),
            cs: from.to_vec(),
            p0: from.iter().map(|c| c.dim_value()).collect(),
            p1: to.iter().map(|c| c.dim_value()).collect(),
            misfit: vec![0.0; rows(from)],
        }
    }
    pub fn misfit(cs: &[C], x0: &[f64]) -> Homotopy {
        let mut h = Homotopy::edit(cs, cs);
        h.misfit = residual(cs, x0);
        h
    }
    /// The constraints with their dimensions at t.
    pub fn cs_at(&self, t: f64) -> Vec<C> {
        self.cs
            .iter()
            .enumerate()
            .map(|(i, c)| c.with_dim(self.dim(i, t)))
            .collect()
    }
    fn dim<S: Num>(&self, i: usize, t: S) -> S {
        if self.p0[i] == self.p1[i] {
            S::c(self.p0[i])
        } else {
            S::c(self.p0[i]) + t * (S::c(self.p1[i]) - S::c(self.p0[i]))
        }
    }
    fn at<S: Num>(&self, x: &[S], t: S) -> (Vec<S>, Vec<Row<S>>) {
        let (mut h, mut js) = (Vec::new(), Vec::new());
        for (i, c) in self.cs.iter().enumerate() {
            let vs = &self.vars[i];
            let get = |q: usize| {
                let mut g = [S::c(0.0); N];
                g[vs.iter().position(|&v| v == q).unwrap()] = S::c(1.0);
                Du { v: x[q], g }
            };
            let mut p = Du::c(0.0);
            p.v = self.dim(i, t);
            p.g[N - 1] = S::c(self.p1[i]) - S::c(self.p0[i]);
            let mut out = [Du::<S>::c(0.0); 2];
            c.eval(&get, p, &mut out);
            for o in &out[..c.dim()] {
                let m = S::c(self.misfit[h.len()]);
                h.push(o.v - (S::c(1.0) - t) * m);
                js.push(Row {
                    j: vs.iter().enumerate().map(|(k, &v)| (v, o.g[k])).collect(),
                    t: o.g[N - 1] + m,
                });
            }
        }
        (h, js)
    }
    fn dense(&self, rows: &[Row<f64>], n: usize) -> Vec<Vec<f64>> {
        rows.iter()
            .map(|r| {
                let mut d = vec![0.0; n];
                r.j.iter().for_each(|&(v, g)| d[v] = g);
                d
            })
            .collect()
    }
    fn newton(&self, x: &mut [f64], t: f64) -> Option<Vec<Vec<f64>>> {
        let n = x.len();
        let mut y = None;
        for _ in 0..4 {
            let (h, js) = self.at(x, t);
            let inv = inverse(self.dense(&js, n))?;
            let mut big = 0.0f64;
            for i in 0..n {
                let d: f64 = inv[i].iter().zip(&h).map(|(a, b)| a * b).sum();
                x[i] -= d;
                big = big.max(d.abs());
            }
            y = Some(inv);
            if !(big > 1e-13 * extent(x)) {
                break;
            }
        }
        y
    }
    /// The test on one piece. `z` holds the box's half-widths; returns K.
    fn test(&self, xk: &[f64], v: &[f64], y: &[Vec<f64>], tk: f64, h: f64, z: &[f64]) -> Vec<Iv> {
        let n = xk.len();
        let span = Iv::new(0.0, h);
        // H's value at T's middle, which the mean value form in t starts from
        let hm = 0.5 * h;
        let mid: Vec<Iv> = (0..n)
            .map(|i| Iv::c(xk[i]) + Iv::c(v[i]) * Iv::c(hm))
            .collect();
        let g0 = self.at(&mid, Iv::c(tk) + Iv::c(hm)).0;
        // Along the piece, points that move together keep their differences.
        let line: Vec<Along> = (0..n)
            .map(|i| Along {
                a: Iv::c(xk[i]),
                b: Iv::c(v[i]),
                h,
            })
            .collect();
        let tt = Along {
            a: Iv::c(tk),
            b: Iv::c(1.0),
            h,
        };
        let on_line = self.at(&line, tt).1;
        let bx: Vec<Along> = (0..n)
            .map(|i| Along {
                a: Iv::c(xk[i]) + Iv::new(-z[i], z[i]),
                ..line[i]
            })
            .collect();
        let jx = self.at(&bx, tt).1;
        let drift: Vec<Iv> = on_line
            .iter()
            .map(|r| {
                r.j.iter()
                    .fold(r.t, |s, &(c, g)| s + g * Num::c(v[c]))
                    .range()
            })
            .collect();
        let dt = span - Iv::c(hm);
        (0..n)
            .map(|i| {
                let mut e: Vec<Iv> = vec![Iv::c(0.0); n];
                e[i] = Iv::c(1.0);
                let (mut k, mut s) = (Iv::c(0.0), Iv::c(0.0));
                for (l, r) in jx.iter().enumerate() {
                    let w = y[i][l];
                    if w == 0.0 {
                        continue;
                    }
                    let w = Iv::c(w);
                    k = k - w * g0[l];
                    s = s - w * drift[l];
                    r.j.iter().for_each(|&(c, g)| e[c] = e[c] - w * g.range());
                }
                k = k + s * dt;
                for c in 0..n {
                    if e[c].lo != 0.0 || e[c].hi != 0.0 {
                        k = k + e[c] * Iv::new(-z[c], z[c]);
                    }
                }
                k
            })
            .collect()
    }
}

pub struct Walk {
    /// how far it got; 1 is the end
    pub t: f64,
    pub pieces: usize,
    pub tries: usize,
    pub x: Vec<f64>,
}
/// The shortest piece before it is called a wall.
pub const SHORTEST: f64 = 1e-12;
/// The most pieces before it gives up.
pub const MOST: usize = 5000;
pub fn follow(hm: &Homotopy, x0: &[f64]) -> Walk {
    let n = x0.len();
    let ext = extent(x0);
    let mut x = x0.to_vec();
    let (mut t, mut h, mut pieces, mut tries) = (0.0f64, 1.0f64, 0, 0);
    // The solution being followed is within `err` of x at t; at the start x0 is a
    // root to rounding, and the first piece's box takes in that much round it.
    let mut err = vec![1e-12 * ext; n];
    'pieces: while t < 1.0 {
        let stop = |x: Vec<f64>, pieces, tries| Walk {
            t,
            pieces,
            tries,
            x,
        };
        // x stays put (err is about it); the inverse and the tangent are taken there.
        let (_, js) = hm.at(&x, t);
        let Some(y) = inverse(hm.dense(&js, n)) else {
            return stop(x, pieces, tries);
        };
        let v: Vec<f64> = y
            .iter()
            .map(|r| -r.iter().zip(&js).map(|(a, q)| a * q.t).sum::<f64>())
            .collect();
        h = h.min(1.0 - t);
        loop {
            if h < SHORTEST.min(1.0 - t) || pieces >= MOST {
                return stop(x, pieces, tries);
            }
            // A piece never passes 1, and its end is one float for both pieces.
            let end = if h >= 1.0 - t { 1.0 } else { t + h };
            let hh = (end - t).next_up();
            tries += 1;
            let mut z: Vec<f64> = err.iter().map(|e| 2.0 * e + 1e-12 * ext).collect();
            let mut good = None;
            for round in 0..8 {
                let k = hm.test(&x, &v, &y, t, hh, &z);
                let inside = k.iter().zip(&z).all(|(k, z)| k.lo > -z && k.hi < *z);
                if inside && err.iter().zip(&z).all(|(e, z)| e < z) {
                    good = Some(k);
                    break;
                }
                // A box that still doubles after two rounds is not about to hold its image.
                let (big, was) = (k.iter().fold(0.0f64, |m, k| m.max(k.mag())), max_abs(&z));
                if !(big < ext) || (round > 1 && big > 2.0 * was) {
                    break;
                }
                for i in 0..n {
                    z[i] = (1.3 * k[i].mag() + 1e-12 * ext).max(2.0 * err[i]);
                }
            }
            if let Some(k) = good {
                // Enclose the solution at the end: a thin test about a refined point,
                // on a box that takes in all the piece allows there.
                let step: Vec<f64> = (0..n).map(|i| x[i] + v[i] * hh).collect();
                let mut next = step.clone();
                if let Some(y2) = hm.newton(&mut next, end) {
                    let zero = vec![0.0; n];
                    let mut z: Vec<f64> = (0..n)
                        .map(|i| (k[i].mag() + (next[i] - step[i]).abs()) * 1.0001 + 1e-13 * ext)
                        .collect();
                    let mut held = true;
                    for pass in 0..4 {
                        let k = hm.test(&next, &zero, &y2, end, 0.0, &z);
                        // Any solution in the box is in K, inside or not, so shrinking is sound.
                        if pass == 0 && k.iter().any(|k| !(k.mag() < ext)) {
                            held = false;
                            break;
                        }
                        (0..n).for_each(|i| z[i] = z[i].min(k[i].mag()).next_up());
                        if z.iter().all(|z| *z < 1e-11 * ext) {
                            break;
                        }
                    }
                    if held && z.iter().all(|z| *z < 1e-9 * ext) {
                        (x, err, t) = (next, z, end);
                        pieces += 1;
                        h *= 1.6;
                        continue 'pieces;
                    }
                }
            }
            h *= 0.5;
        }
    }
    Walk {
        t,
        pieces,
        tries,
        x,
    }
}

/// Full Newton steps with no damping, on the target.
pub fn plain_newton(cs: &[C], x0: &[f64]) -> Option<(Vec<f64>, usize)> {
    let h = Homotopy::edit(cs, cs);
    let ext = extent(x0);
    let mut x = x0.to_vec();
    for i in 0..50 {
        let (r, js) = h.at(&x, 1.0);
        if max_abs(&r) <= 1e-11 * ext {
            return Some((x, i));
        }
        let y = inverse(h.dense(&js, x.len()))?;
        let old = x.clone();
        (0..x.len()).for_each(|i| x[i] -= y[i].iter().zip(&r).map(|(a, b)| a * b).sum::<f64>());
        if !(max_abs_diff(&x, &old) < 1e6 * ext) {
            return None;
        }
    }
    None
}
/// The sign of det J, and the last pivot over the first in a fully pivoted elimination.
pub fn det_sign(cs: &[C], x: &[f64]) -> (f64, f64) {
    let mut a = jacobian(cs, x).1;
    let n = a.len();
    let (mut s, mut first, mut last) = (1.0, 0.0, 0.0);
    for k in 0..n {
        let (mut p, mut q, mut b) = (k, k, 0.0);
        for i in k..n {
            for j in k..n {
                if a[i][j].abs() > b {
                    (p, q, b) = (i, j, a[i][j].abs());
                }
            }
        }
        if b == 0.0 {
            return (0.0, 0.0);
        }
        s *= if (p != k) ^ (q != k) { -1.0 } else { 1.0 };
        a.swap(k, p);
        a.iter_mut().for_each(|r| r.swap(k, q));
        s *= a[k][k].signum();
        if k == 0 {
            first = b;
        }
        last = b;
        for i in k + 1..n {
            let f = a[i][k] / a[k][k];
            for j in k..n {
                let v = a[k][j];
                a[i][j] -= f * v;
            }
        }
    }
    (s, last / first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::Rng;
    use crate::sketches::*;

    /// Every value and partial of every constraint at a point of the moving box lies
    /// in what `Along` says for the whole of it, and an Along is narrower than nothing.
    #[test]
    fn along_encloses() {
        let mut g = Rng(1);
        let mut wide = 0.0f64;
        for (k, d) in KINDS
            .iter()
            .map(|k| (k.0, k.1))
            .chain(HARD.map(|k| (k.0, k.1)))
        {
            let s = build(k, d);
            let ext = extent(&s.x);
            let hm = Homotopy::misfit(&s.cs, &crate::rough(&s.x, 0.05, 3));
            let v: Vec<f64> = s.x.iter().map(|_| ext * g.pm()).collect();
            let (h, z) = (0.01, 1e-3 * ext);
            let b: Vec<Along> = (0..v.len())
                .map(|i| Along {
                    a: Iv::new(s.x[i] - z, s.x[i] + z),
                    b: Iv::c(v[i]),
                    h,
                })
                .collect();
            let t = Along {
                a: Iv::c(0.3),
                b: Iv::c(1.0),
                h,
            };
            let (r, js) = hm.at(&b, t);
            for _ in 0..200 {
                let tau = 0.5 * h * (1.0 + g.pm());
                let x: Vec<f64> = (0..v.len())
                    .map(|i| s.x[i] + z * g.pm() + v[i] * tau)
                    .collect();
                let (p, q) = hm.at(&x, 0.3 + tau);
                let inside = |v: f64, e: Along| {
                    let e = e.range();
                    e.lo <= v && v <= e.hi
                };
                for i in 0..p.len() {
                    assert!(inside(p[i], r[i]), "{k} eq {i}: {} in {:?}", p[i], r[i]);
                    assert!(inside(q[i].t, js[i].t), "{k} eq {i} in t");
                    for (a, b) in q[i].j.iter().zip(&js[i].j) {
                        assert!(inside(a.1, b.1), "{k} eq {i}: {} in {:?}", a.1, b.1);
                        wide = wide.max(b.1.range().hi - b.1.range().lo);
                    }
                }
            }
        }
        assert!(wide.is_finite() && wide > 0.0);
    }
}
