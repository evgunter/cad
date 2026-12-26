//! What is left to solve once the equations that are linear in the unknowns are
//! eliminated: how many unknowns, and how large the largest coupled block.
use crate::cons::{C, C::*, P, jacobian, rows};
use crate::own::{Rng, extent};

/// An affine form: a coefficient for each variable, and the constant last.
type F = Vec<f64>;
const TINY: f64 = 1e-9;

pub struct Left {
    pub unknowns: usize,
    pub equations: usize,
    /// sizes of the strongly coupled blocks, largest first
    pub blocks: Vec<usize>,
    /// where nothing is left: how far the closed-form result is from the meant solution
    pub off: Option<f64>,
}
struct Elim<'a> {
    /// each variable as a form in the free ones
    x: Vec<F>,
    /// the meant solution, read only for which way a line of known direction points
    at: &'a [f64],
}
impl Elim<'_> {
    fn n(&self) -> usize {
        self.x.len()
    }
    fn comb(&self, t: &[(usize, f64)], k: f64) -> F {
        let mut f = vec![0.0; self.n() + 1];
        for &(v, c) in t {
            f.iter_mut().zip(&self.x[v]).for_each(|(a, b)| *a += c * b);
        }
        f[self.n()] += k;
        f
    }
    /// Solves form = 0 for one variable. False when the form has none left.
    fn put(&mut self, f: F) -> bool {
        let n = self.n();
        let p = (0..n)
            .max_by(|&a, &b| f[a].abs().total_cmp(&f[b].abs()).then(b.cmp(&a)))
            .unwrap();
        if f[p].abs() < TINY {
            return false;
        }
        for x in self.x.iter_mut() {
            let k = x[p] / f[p];
            if k != 0.0 {
                x.iter_mut().zip(&f).for_each(|(a, b)| *a -= k * b);
                x[p] = 0.0;
            }
        }
        true
    }
    /// The unit direction of a→b where it is already known, and the signed length as a form.
    fn line(&self, a: P, b: P) -> Option<(f64, f64, F)> {
        let n = self.n();
        let dx = self.comb(&[(b, 1.0), (a, -1.0)], 0.0);
        let dy = self.comb(&[(b + 1, 1.0), (a + 1, -1.0)], 0.0);
        // The two forms are proportional exactly when the direction is known.
        let k = (0..=n)
            .max_by(|&i, &j| dx[i].hypot(dy[i]).total_cmp(&dx[j].hypot(dy[j])))
            .unwrap();
        let l = dx[k].hypot(dy[k]);
        if l < TINY {
            return None;
        }
        let (mut c, mut s) = (dx[k] / l, dy[k] / l);
        if (0..=n).any(|i| (dx[i] * s - dy[i] * c).abs() > TINY) {
            return None;
        }
        if c * (self.at[b] - self.at[a]) + s * (self.at[b + 1] - self.at[a + 1]) < 0.0 {
            (c, s) = (-c, -s);
        }
        Some((
            c,
            s,
            dx.iter().zip(&dy).map(|(x, y)| c * x + s * y).collect(),
        ))
    }
    /// The equation as an affine form, where it now is one.
    fn linear(&self, c: &C, part: usize, native: bool) -> Option<F> {
        let n = self.n();
        let less = |mut f: F, v: f64| {
            f[n] -= v;
            f
        };
        let sub = |a: F, b: F| a.iter().zip(&b).map(|(a, b)| a - b).collect::<F>();
        match *c {
            Fix(a, v) => return Some(self.comb(&[(a, 1.0)], -v)),
            EqS(a, b) | Ver(a, b) => return Some(self.comb(&[(a, 1.0), (b, -1.0)], 0.0)),
            Hor(a, b) => return Some(self.comb(&[(a + 1, 1.0), (b + 1, -1.0)], 0.0)),
            HDist(a, b, v) => return Some(self.comb(&[(b, 1.0), (a, -1.0)], -v)),
            VDist(a, b, v) => return Some(self.comb(&[(b + 1, 1.0), (a + 1, -1.0)], -v)),
            _ if native => return None,
            _ => {}
        }
        // The cross product of a known direction with p→q
        let cross = |c: f64, s: f64, p: P, q: P| {
            self.comb(&[(q + 1, c), (p + 1, -c), (q, -s), (p, s)], 0.0)
        };
        let turned = |a: P, b: P, c: P, d: P, t: f64| {
            if let Some((co, si, _)) = self.line(a, b) {
                Some(cross(
                    co * t.cos() - si * t.sin(),
                    si * t.cos() + co * t.sin(),
                    c,
                    d,
                ))
            } else {
                let (co, si, _) = self.line(c, d)?;
                Some(cross(
                    co * t.cos() + si * t.sin(),
                    si * t.cos() - co * t.sin(),
                    a,
                    b,
                ))
            }
        };
        match *c {
            Dist(a, b, v) => Some(less(self.line(a, b)?.2, v)),
            Arc(c, s, e) => Some(sub(self.line(c, s)?.2, self.line(c, e)?.2)),
            ArcR(c, s, e, v) => Some(less(self.line(c, if part == 0 { s } else { e })?.2, v)),
            EqLen(a, b, c, d) => Some(sub(self.line(a, b)?.2, self.line(c, d)?.2)),
            Par(a, b, c, d) => turned(a, b, c, d, 0.0),
            Perp(a, b, c, d) => turned(a, b, c, d, std::f64::consts::FRAC_PI_2),
            Ang(a, b, c, d, t) => turned(a, b, c, d, t),
            PLD(q, a, b, v) => {
                let (c, s, _) = self.line(a, b)?;
                Some(less(cross(c, s, a, q), v))
            }
            TanL(a, b, q, r) => {
                let (c, s, _) = self.line(a, b)?;
                Some(sub(cross(c, s, a, q), self.comb(&[(r, 1.0)], 0.0)))
            }
            DistV(a, b, r) => Some(sub(self.line(a, b)?.2, self.comb(&[(r, 1.0)], 0.0))),
            _ => None,
        }
    }
}
/// `native`: only the equations linear as they are written. Otherwise also those that
/// become linear once a line's direction is known, taking its sense from the witness.
/// None: eliminate nothing.
pub fn left(cs: &[C], x: &[f64], native: Option<bool>) -> Left {
    let n = x.len();
    let mut e = Elim {
        x: (0..n)
            .map(|i| (0..=n).map(|j| (i == j) as u8 as f64).collect())
            .collect(),
        at: x,
    };
    let mut todo: Vec<(usize, usize)> = cs
        .iter()
        .enumerate()
        .flat_map(|(i, c)| (0..c.dim()).map(move |p| (i, p)))
        .collect();
    if let Some(native) = native {
        loop {
            let before = todo.len();
            todo.retain(|&(i, p)| match e.linear(&cs[i], p, native) {
                Some(f) => {
                    e.put(f);
                    false
                }
                None => true,
            });
            if todo.len() == before || native {
                break;
            }
        }
    }
    let free: Vec<usize> = (0..n)
        .filter(|&v| e.x[v][v] == 1.0 && (0..=n).all(|j| j == v || e.x[v][j] == 0.0))
        .collect();
    // The pattern of the remaining equations, from their partials at a random point.
    let mut g = Rng(5);
    let ext = extent(x);
    let mut z = x.to_vec();
    z.iter_mut().for_each(|v| *v += 0.03 * ext * g.pm());
    let y: Vec<f64> = (0..n)
        .map(|i| free.iter().map(|&f| e.x[i][f] * z[f]).sum::<f64>() + e.x[i][n])
        .collect();
    let j = jacobian(cs, &y).1;
    let first: Vec<usize> = cs
        .iter()
        .scan(0, |a, c| {
            let b = *a;
            *a += c.dim();
            Some(b)
        })
        .collect();
    assert_eq!(j.len(), rows(cs));
    let pat: Vec<Vec<usize>> = todo
        .iter()
        .map(|&(i, p)| {
            let r = &j[first[i] + p];
            (0..free.len())
                .filter(|&k| (0..n).map(|v| r[v] * e.x[v][free[k]]).sum::<f64>().abs() > 1e-7)
                .collect()
        })
        .collect();
    let off = free
        .is_empty()
        .then(|| (0..n).map(|i| (e.x[i][n] - x[i]).abs()).fold(0.0, f64::max));
    Left {
        off,
        unknowns: free.len(),
        equations: todo.len(),
        blocks: blocks(&pat, free.len()),
    }
}
/// Match equations to unknowns, then the strongly connected components.
fn blocks(pat: &[Vec<usize>], n: usize) -> Vec<usize> {
    fn aug(e: usize, pat: &[Vec<usize>], seen: &mut [bool], at: &mut [Option<usize>]) -> bool {
        for &v in &pat[e] {
            if !std::mem::replace(&mut seen[v], true)
                && (at[v].is_none() || aug(at[v].unwrap(), pat, seen, at))
            {
                at[v] = Some(e);
                return true;
            }
        }
        false
    }
    let mut at = vec![None; n];
    (0..pat.len()).for_each(|e| {
        aug(e, pat, &mut vec![false; n], &mut at);
    });
    // reach[v]: the unknowns that v's matched equation reads, closed transitively
    let mut reach: Vec<Vec<bool>> = (0..n)
        .map(|v| {
            let mut r = vec![false; n];
            r[v] = true;
            if let Some(e) = at[v] {
                pat[e].iter().for_each(|&w| r[w] = true);
            }
            r
        })
        .collect();
    for k in 0..n {
        for i in 0..n {
            if reach[i][k] {
                for j in 0..n {
                    let q = reach[k][j];
                    reach[i][j] |= q;
                }
            }
        }
    }
    let mut out: Vec<usize> = (0..n)
        .filter(|&i| (0..i).all(|j| !(reach[i][j] && reach[j][i])))
        .map(|i| (0..n).filter(|&j| reach[i][j] && reach[j][i]).count())
        .collect();
    out.sort_by(|a, b| b.cmp(a));
    out
}
