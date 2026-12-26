//! The hand-written candidate: damped Gauss-Newton whose step is the
//! minimum-norm least-squares step at a numerically decided rank, and a
//! diagnosis read off the Jacobian's rank.
use crate::cons::*;

/// Column-pivoted Householder QR of an m×n matrix held by rows.
/// `a` becomes R (upper part) and `vs` the reflectors; `perm[k]` is the column at place k.
pub struct Qr {
    pub a: Vec<Vec<f64>>,
    vs: Vec<Vec<f64>>,
    pub perm: Vec<usize>,
    pub rank: usize,
}
pub fn qrcp(mut a: Vec<Vec<f64>>, n: usize, tol: f64) -> Qr {
    let m = a.len();
    let mut perm: Vec<usize> = (0..n).collect();
    let (mut vs, mut rank, mut first) = (Vec::new(), 0, 0.0);
    for k in 0..m.min(n) {
        let norm = |a: &Vec<Vec<f64>>, c: usize| (k..m).map(|i| a[i][c] * a[i][c]).sum::<f64>();
        let (mut best, mut bn) = (k, norm(&a, k));
        for c in k + 1..n {
            let s = norm(&a, c);
            if s > bn {
                (best, bn) = (c, s);
            }
        }
        let bn = bn.sqrt();
        if k == 0 {
            first = bn;
        }
        if !(bn > tol * first) {
            break;
        }
        rank += 1;
        for r in a.iter_mut() {
            r.swap(k, best);
        }
        perm.swap(k, best);
        let mut v: Vec<f64> = (k..m).map(|i| a[i][k]).collect();
        let alpha = if v[0] > 0.0 { -bn } else { bn };
        v[0] -= alpha;
        let vv: f64 = v.iter().map(|x| x * x).sum();
        for c in k..n {
            let s = 2.0 * (k..m).map(|i| v[i - k] * a[i][c]).sum::<f64>() / vv;
            for i in k..m {
                a[i][c] -= s * v[i - k];
            }
        }
        vs.push(v);
    }
    Qr { a, vs, perm, rank }
}
impl Qr {
    pub fn qt(&self, b: &[f64]) -> Vec<f64> {
        let mut b = b.to_vec();
        for (k, v) in self.vs.iter().enumerate() {
            let vv: f64 = v.iter().map(|x| x * x).sum();
            let s = 2.0 * v.iter().enumerate().map(|(i, x)| x * b[k + i]).sum::<f64>() / vv;
            for (i, x) in v.iter().enumerate() {
                b[k + i] -= s * x;
            }
        }
        b
    }
    /// Solves R11·y = b.
    fn back(&self, b: &[f64]) -> Vec<f64> {
        let r = self.rank;
        let mut y = vec![0.0; r];
        for i in (0..r).rev() {
            let s: f64 = (i + 1..r).map(|j| self.a[i][j] * y[j]).sum();
            y[i] = (b[i] - s) / self.a[i][i];
        }
        y
    }
    /// For each column outside the basis, its coordinates in the basis columns.
    pub fn dependents(&self) -> Vec<(usize, Vec<f64>)> {
        (self.rank..self.perm.len())
            .map(|j| {
                let col: Vec<f64> = (0..self.rank).map(|i| self.a[i][j]).collect();
                (self.perm[j], self.back(&col))
            })
            .collect()
    }
}
/// The minimum-norm least-squares solution of J·d = b.
pub fn min_norm(j: &[Vec<f64>], n: usize, b: &[f64], tol: f64) -> (Vec<f64>, usize) {
    let q = qrcp(j.to_vec(), n, tol);
    let r = q.rank;
    let y = q.back(&q.qt(b));
    let mut d = vec![0.0; n];
    for k in 0..r {
        d[q.perm[k]] = y[k];
    }
    if r < n {
        // Remove the null-space part: project d off the null basis (orthonormalised twice).
        let mut basis: Vec<Vec<f64>> = Vec::new();
        for (free, co) in q.dependents() {
            let mut v = vec![0.0; n];
            v[free] = 1.0;
            for k in 0..r {
                v[q.perm[k]] = -co[k];
            }
            for _ in 0..2 {
                for b in &basis {
                    let s: f64 = b.iter().zip(&v).map(|(a, b)| a * b).sum();
                    v.iter_mut().zip(b).for_each(|(v, b)| *v -= s * b);
                }
            }
            let l = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            v.iter_mut().for_each(|x| *x /= l);
            basis.push(v);
        }
        for b in &basis {
            let s: f64 = b.iter().zip(&d).map(|(a, b)| a * b).sum();
            d.iter_mut().zip(b).for_each(|(v, b)| *v -= s * b);
        }
    }
    (d, r)
}

/// Where a residual, relative to the extent, is rounding and no longer worth a step.
const FLOOR: f64 = 1e-16;
#[derive(Clone, Copy)]
pub struct Opts {
    /// stop at this residual; 0 polishes to the floor
    pub stop: f64,
    pub rank_tol: f64,
    /// largest step in any coordinate, as a fraction of the sketch's extent; infinite for none
    pub cap: f64,
    pub max: usize,
}
impl Default for Opts {
    fn default() -> Self {
        Opts {
            stop: 0.0,
            rank_tol: 1e-8,
            cap: 0.25,
            max: 100,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Solved,
    Stationary,
    MaxIter,
}
pub struct Out {
    pub x: Vec<f64>,
    pub res: f64,
    pub iters: usize,
    /// iterations at which the residual first was within 1e-9
    pub at9: Option<usize>,
    pub status: Status,
}
pub fn extent(x: &[f64]) -> f64 {
    let (lo, hi) = x
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| {
            (l.min(v), h.max(v))
        });
    hi - lo
}
pub fn solve(cs: &[C], x0: &[f64], o: Opts) -> Out {
    let n = x0.len();
    let ext = extent(x0);
    let mut x = x0.to_vec();
    let sq = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let (mut r, mut j) = jacobian(cs, &x);
    let mut at9 = None;
    let mut iters = 0;
    let mut status = Status::MaxIter;
    while iters < o.max {
        let m = max_abs(&r);
        if m <= 1e-9 && at9.is_none() {
            at9 = Some(iters);
        }
        if m <= o.stop.max(FLOOR * ext) {
            status = Status::Solved;
            break;
        }
        let b: Vec<f64> = r.iter().map(|v| -v).collect();
        let (mut d, _) = min_norm(&j, n, &b, o.rank_tol);
        let big = max_abs(&d);
        if big > o.cap * ext {
            d.iter_mut().for_each(|v| *v *= o.cap * ext / big);
        }
        let (r2, mut t, mut moved) = (sq(&r), 1.0, false);
        for _ in 0..30 {
            let y: Vec<f64> = x.iter().zip(&d).map(|(a, b)| a + t * b).collect();
            if sq(&residual(cs, &y)) < r2 * (1.0 - 1e-4 * t) {
                x = y;
                moved = true;
                break;
            }
            if big <= 1e-13 * ext {
                break;
            }
            t *= 0.5;
        }
        if !moved {
            status = Status::Stationary;
            break;
        }
        (r, j) = jacobian(cs, &x);
        iters += 1;
    }
    let res = max_abs(&r);
    if res <= 1e-9 {
        status = Status::Solved;
        at9 = at9.or(Some(iters));
    }
    Out {
        x,
        res,
        iters,
        at9,
        status,
    }
}

pub struct Diag {
    pub rows: usize,
    pub rank: usize,
    /// rank at a perturbed point: what the equations have in general
    pub generic: usize,
    /// the largest matching of equations to variables, from the graph alone
    pub matching: usize,
    /// variables that can still move
    pub free: Vec<usize>,
    /// each dependent equation's constraint, the constraints it depends on, and
    /// how far their linear combination misses (0 when consistent)
    pub dependent: Vec<(usize, Vec<usize>, f64)>,
}
pub fn diagnose(cs: &[C], x: &[f64]) -> Diag {
    let n = x.len();
    let owner: Vec<usize> = cs
        .iter()
        .enumerate()
        .flat_map(|(i, c)| vec![i; c.dim()])
        .collect();
    let (r, j) = jacobian(cs, x);
    let q = qrcp(j.clone(), n, 1e-8);
    let mut free: Vec<usize> = Vec::new();
    for (f, co) in q.dependents() {
        free.push(f);
        free.extend(
            co.iter()
                .enumerate()
                .filter(|(_, c)| c.abs() > 1e-6)
                .map(|(k, _)| q.perm[k]),
        );
    }
    free.sort();
    free.dedup();
    let jt: Vec<Vec<f64>> = (0..n).map(|c| j.iter().map(|r| r[c]).collect()).collect();
    let qt = qrcp(jt, r.len(), 1e-8);
    let dependent = qt
        .dependents()
        .iter()
        .map(|(row, co)| {
            let miss = r[*row]
                - co.iter()
                    .enumerate()
                    .map(|(k, c)| c * r[qt.perm[k]])
                    .sum::<f64>();
            let mut with: Vec<usize> = co
                .iter()
                .enumerate()
                .filter(|(_, c)| c.abs() > 1e-6)
                .map(|(k, _)| owner[qt.perm[k]])
                .collect();
            with.sort();
            with.dedup();
            (owner[*row], with, miss)
        })
        .collect();
    let mut g = Rng(7);
    let ext = extent(x);
    let generic = (0..3)
        .map(|_| {
            let y: Vec<f64> = x.iter().map(|v| v + 0.1 * ext * g.pm()).collect();
            qrcp(jacobian(cs, &y).1, n, 1e-8).rank
        })
        .max()
        .unwrap();
    let vars: Vec<Vec<usize>> = cs.iter().flat_map(|c| vec![c.vars(); c.dim()]).collect();
    fn aug(e: usize, vars: &[Vec<usize>], seen: &mut [bool], at: &mut [Option<usize>]) -> bool {
        for &v in &vars[e] {
            if !seen[v] {
                seen[v] = true;
                if at[v].is_none() || aug(at[v].unwrap(), vars, seen, at) {
                    at[v] = Some(e);
                    return true;
                }
            }
        }
        false
    }
    let mut at = vec![None; n];
    let matching = (0..vars.len())
        .filter(|&e| aug(e, &vars, &mut vec![false; n], &mut at))
        .count();
    Diag {
        rows: r.len(),
        rank: q.rank,
        generic,
        matching,
        free,
        dependent,
    }
}

/// splitmix64, so that every draw here is a named fixture.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    /// uniform in [-1, 1)
    pub fn pm(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, (self.next() % (i as u64 + 1)) as usize);
        }
    }
}
pub fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
    max_abs(&a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>())
}
