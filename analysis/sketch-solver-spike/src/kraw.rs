//! The Krawczyk test on a square system: K(X) = x − Y·f(x) + (I − Y·J(X))·(X − x),
//! with Y the floating-point inverse of the midpoint Jacobian. K(X) ⊂ int X proves
//! that the box holds exactly one zero and that J is regular on it.
use crate::cons::*;
use crate::num::*;
use crate::own::qrcp;

/// What must be added to the constraints to make a square system: rows left out, variables held.
#[derive(Clone, Default, Debug)]
pub struct Frame {
    pub rows: Vec<usize>,
    pub cols: Vec<usize>,
    pub left_out: Vec<usize>,
    pub held: Vec<usize>,
}
/// Chooses a regular square part by pivoted QR of J and of its transpose.
pub fn frame(cs: &[C], x: &[f64]) -> Frame {
    let (r, j) = jacobian(cs, x);
    let n = x.len();
    let q = qrcp(j.clone(), n, 1e-8);
    let (mut cols, mut held) = (q.perm[..q.rank].to_vec(), q.perm[q.rank..].to_vec());
    let jt: Vec<Vec<f64>> = cols
        .iter()
        .map(|&c| j.iter().map(|r| r[c]).collect())
        .collect();
    let qt = qrcp(jt, r.len(), 1e-8);
    let (mut rows, mut left_out) = (qt.perm[..qt.rank].to_vec(), qt.perm[qt.rank..].to_vec());
    for v in [&mut cols, &mut held, &mut rows, &mut left_out] {
        v.sort();
    }
    Frame {
        rows,
        cols,
        left_out,
        held,
    }
}
pub fn inverse(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut b: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect())
        .collect();
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        a.swap(k, p);
        b.swap(k, p);
        let d = a[k][k];
        if !(d.abs() > 0.0) {
            return None;
        }
        for c in 0..n {
            a[k][c] /= d;
            b[k][c] /= d;
        }
        for i in 0..n {
            let f = a[i][k];
            if i != k && f != 0.0 {
                for c in 0..n {
                    let (ak, bk) = (a[k][c], b[k][c]);
                    a[i][c] -= f * ak;
                    b[i][c] -= f * bk;
                }
            }
        }
    }
    Some(b)
}
/// The test at the box x ± rad (a held variable's radius is 0). Returns the
/// box K(X) when it is inside, over the frame's columns.
pub fn krawczyk(cs: &[C], x: &[f64], rad: &[f64], f: &Frame) -> Option<Vec<Iv>> {
    let k = image(cs, x, rad, f)?;
    k.iter()
        .zip(&f.cols)
        .all(|(k, &c)| k.lo > x[c] - rad[c] && k.hi < x[c] + rad[c])
        .then_some(k)
}
/// K(X) itself, inside the box or not.
fn image(cs: &[C], x: &[f64], rad: &[f64], f: &Frame) -> Option<Vec<Iv>> {
    let n = f.cols.len();
    if f.rows.len() != n {
        return None;
    }
    let jm = jacobian(cs, x).1;
    let y = inverse(
        f.rows
            .iter()
            .map(|&r| f.cols.iter().map(|&c| jm[r][c]).collect())
            .collect(),
    )?;
    let point: Vec<Iv> = x.iter().map(|&v| Iv::c(v)).collect();
    let bx: Vec<Iv> = (0..x.len())
        .map(|i| {
            if f.cols.contains(&i) {
                Iv::new((x[i] - rad[i]).next_down(), (x[i] + rad[i]).next_up())
            } else {
                point[i]
            }
        })
        .collect();
    let fx = residual(cs, &point);
    let jx = jacobian(cs, &bx).1;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let col = f.cols[i];
        let mut k = point[col];
        for (l, &r) in f.rows.iter().enumerate() {
            k = k - Iv::c(y[i][l]) * fx[r];
        }
        for (m, &c) in f.cols.iter().enumerate() {
            let mut e = Iv::c((i == m) as u8 as f64);
            for (l, &r) in f.rows.iter().enumerate() {
                if jx[r][c].lo != 0.0 || jx[r][c].hi != 0.0 {
                    e = e - Iv::c(y[i][l]) * jx[r][c];
                }
            }
            k = k + e * (bx[c] - point[c]);
        }
        out.push(k);
    }
    Some(out)
}
/// The smallest and largest cube half-width, of twelve a decade, at which it succeeds.
pub fn range(cs: &[C], x: &[f64], f: &Frame, ext: f64) -> Option<(f64, f64)> {
    let mut ok = None;
    let mut rad = ext * 1e-16;
    while rad < ext {
        if krawczyk(cs, x, &vec![rad; x.len()], f).is_some() {
            ok = Some((ok.map_or(rad, |o: (f64, f64)| o.0), rad));
        }
        rad *= 10f64.powf(1.0 / if x.len() > 50 { 4.0 } else { 12.0 });
    }
    ok
}

/// Looks for one box centred on the candidate `x` that also holds the point `w`: starts
/// from the offsets, and grows each coordinate to take in K where K sticks out.
pub fn one_box(cs: &[C], x: &[f64], w: &[f64], ext: f64) -> bool {
    let n = x.len();
    let sq = Frame {
        rows: (0..n).collect(),
        cols: (0..n).collect(),
        ..Default::default()
    };
    let far: Vec<f64> = x
        .iter()
        .zip(w)
        .map(|(a, b)| 1.01 * (a - b).abs() + 1e-9 * ext)
        .collect();
    let mut z = far.clone();
    for _ in 0..12 {
        let Some(k) = image(cs, x, &z, &sq) else {
            return false;
        };
        let mag: Vec<f64> = k
            .iter()
            .zip(x)
            .map(|(k, x)| (k.hi - x).max(x - k.lo))
            .collect();
        if mag.iter().zip(&z).all(|(m, z)| m < z) {
            return true;
        }
        if mag.iter().any(|m| !(*m < ext)) {
            return false;
        }
        (0..n).for_each(|i| z[i] = far[i].max(1.2 * mag[i]));
    }
    false
}
