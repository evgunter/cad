//! **The point of a set's convex hull nearest the origin**, at `f64`:
//! a direction a certificate then reads for itself (`topo`'s plane through
//! two wedges at a vertex), and [`hull_norm_inf`], the certified floor on
//! a hull's distance from the origin that a spline patch's norms are read
//! with.

use crate::interval::certification::Certification as _;
use crate::interval::{Interval, div_down, middle_of};
use crate::real::Bounds as _;

/// **The iterates of Wolfe's min-norm-point algorithm on `points`**
/// (P. Wolfe, "Finding the nearest point in a polytope", 1976): each
/// major iterate is the nearest point of the affine hull of a corral of
/// at most four of the points, and the last is the convex hull's point
/// nearest the origin, up to the arithmetic. Every step commutes with a
/// rotation of the points. Capped at 64 major iterates; empty for no
/// points.
///
/// At `f64`, so its callers take only a DIRECTION from it and certify
/// their own reading along that direction: an iterate that rounding
/// leaves short of the optimum costs tightness, never soundness.
#[must_use]
pub fn min_norm_point_iterates(points: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let dot = |p: &[f64; 3], q: &[f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let combine = |set: &[usize], w: &[f64]| -> [f64; 3] {
        core::array::from_fn(|i| set.iter().zip(w).map(|(&k, a)| a * points[k][i]).sum())
    };
    let scale = points.iter().map(|p| dot(p, p)).fold(0.0f64, f64::max);
    let Some(first) = (0..points.len())
        .min_by(|&a, &b| dot(&points[a], &points[a]).total_cmp(&dot(&points[b], &points[b])))
    else {
        return Vec::new();
    };
    let mut set = vec![first];
    let mut w = vec![1.0];
    let mut x = points[first];
    let mut out = vec![x];
    for _ in 0..64 {
        let Some(j) =
            (0..points.len()).min_by(|&a, &b| dot(&points[a], &x).total_cmp(&dot(&points[b], &x)))
        else {
            break;
        };
        // Optimal: no point lies further toward the origin than `x`.
        if dot(&x, &x) - dot(&points[j], &x) <= 1e-15 * scale || set.contains(&j) {
            break;
        }
        set.push(j);
        w.push(0.0);
        // Minor cycles: move toward the corral's affine minimizer,
        // dropping the points whose weight it drives to zero.
        for _ in 0..8 {
            let Some(lambda) = affine_minimizer(points, &set) else {
                break;
            };
            if lambda.iter().all(|&l| l > 0.0) {
                w = lambda;
                break;
            }
            let theta = w
                .iter()
                .zip(&lambda)
                .filter(|(_, l)| **l <= 0.0)
                .map(|(a, l)| a / (a - l))
                .fold(1.0f64, f64::min);
            for (a, l) in w.iter_mut().zip(&lambda) {
                *a = (1.0 - theta) * *a + theta * l;
            }
            let kept: Vec<(usize, f64)> = set
                .iter()
                .zip(&w)
                .filter(|(_, a)| **a > 1e-14)
                .map(|(&k, &a)| (k, a))
                .collect();
            let total: f64 = kept.iter().map(|(_, a)| a).sum();
            if kept.is_empty() || total.is_nan() || total <= 0.0 {
                return out;
            }
            set = kept.iter().map(|(k, _)| *k).collect();
            w = kept.iter().map(|(_, a)| a / total).collect();
        }
        let next = combine(&set, &w);
        if !next.iter().all(|v| v.is_finite()) || dot(&next, &next) >= dot(&x, &x) {
            break;
        }
        x = next;
        out.push(x);
    }
    out
}

/// The weights `λ` (summing to 1) of the point of `set`'s affine hull
/// nearest the origin, from the bordered Gram system; `None` when it is
/// singular (the corral is affinely dependent).
fn affine_minimizer(points: &[[f64; 3]], set: &[usize]) -> Option<Vec<f64>> {
    let n = set.len();
    let dot = |p: &[f64; 3], q: &[f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    // [G 1; 1ᵀ 0] [λ; μ] = [0; 1], solved by elimination with pivoting.
    let m = n + 1;
    let mut a = vec![vec![0.0f64; m + 1]; m];
    for (r, &i) in set.iter().enumerate() {
        for (c, &j) in set.iter().enumerate() {
            a[r][c] = dot(&points[i], &points[j]);
        }
        a[r][n] = 1.0;
        a[n][r] = 1.0;
    }
    a[n][m] = 1.0;
    let norm = a
        .iter()
        .flat_map(|r| r.iter())
        .fold(0.0f64, |s, v| s.max(v.abs()));
    for col in 0..m {
        let piv = (col..m).max_by(|&p, &q| a[p][col].abs().total_cmp(&a[q][col].abs()))?;
        if a[piv][col].abs().is_nan() || a[piv][col].abs() <= 1e-13 * norm {
            return None;
        }
        a.swap(col, piv);
        let pivot_row = a[col].clone();
        for (r, row) in a.iter_mut().enumerate() {
            if r != col {
                let f = row[col] / pivot_row[col];
                for (cell, p) in row.iter_mut().zip(&pivot_row).skip(col) {
                    *cell -= f * p;
                }
            }
        }
    }
    let lambda: Vec<f64> = (0..n).map(|r| a[r][m] / a[r][r]).collect();
    lambda.iter().all(|l| l.is_finite()).then_some(lambda)
}

/// The convex hull of `points`' point nearest the origin: the last of
/// [`min_norm_point_iterates`], `None` for no points.
#[must_use]
pub fn min_norm_point(points: &[[f64; 3]]) -> Option<[f64; 3]> {
    min_norm_point_iterates(points).last().copied()
}

/// The iterates of a Frank–Wolfe descent toward the convex hull of
/// `points`' point nearest the origin, from `start`, with exact line
/// search: each moves toward the point furthest along `−x`. Only a
/// DIRECTION is taken from these (as [`min_norm_point_iterates`]'s), so
/// the cap trades tightness for time, never soundness. Capped at 64 steps.
fn frank_wolfe_iterates(points: &[[f64; 3]], start: [f64; 3]) -> Vec<[f64; 3]> {
    let dot = |p: &[f64; 3], q: &[f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let mut x = start;
    let mut out = Vec::new();
    for _ in 0..64 {
        if !x.iter().all(|v| v.is_finite()) || dot(&x, &x) == 0.0 {
            break;
        }
        let Some(s) = points
            .iter()
            .min_by(|p, q| dot(p, &x).total_cmp(&dot(q, &x)))
        else {
            break;
        };
        let step: [f64; 3] = core::array::from_fn(|i| s[i] - x[i]);
        let len2 = dot(&step, &step);
        if len2.is_nan() || len2 <= 0.0 {
            break;
        }
        let gamma = (-dot(&x, &step) / len2).clamp(0.0, 1.0);
        if gamma.is_nan() || gamma <= 0.0 {
            break;
        }
        x = core::array::from_fn(|i| x[i] + gamma * step[i]);
        out.push(x);
    }
    out
}

/// **A certified lower bound on the distance from the origin to the convex
/// hull of `vectors`**, at every choice of a point of each enclosure: so on
/// the norm of any quantity that is a convex combination of them.
///
/// For any direction `n ≠ 0` it is at least `minₖ (vₖ·n)/‖n‖`, read here
/// over the enclosures with certified arithmetic. The direction is a CHOICE
/// (any finite one is sound), and the larger reading of two is kept. One is
/// the mean of the vectors' midpoints, which already reads at least the
/// ball `‖v̄‖ − maxₖ ‖vₖ − v̄‖` about it. The other is toward the hull's
/// point nearest the origin, along which the reading is the hull's distance
/// itself: of the iterates of [`min_norm_point_iterates`] on the midpoints,
/// the one with the greatest floor there, and of a Frank–Wolfe descent's
/// too where the last of Wolfe's is not the nearest point, as where
/// rounding leaves a near-flat corral's affine system singular. A normal
/// that turns through most of a half turn over a piece reads none along
/// its mean and its true least along the nearest point.
///
/// Every step commutes with a rotation, so the bound is a function of the
/// vectors and a rotation moves it only by rounding (DESIGN
/// `[tolerance.residuals]`). `0.0` where neither direction proves the hull
/// clear of the origin; `NaN` where there is no vector, or one, or a
/// product along a direction, does not certify.
#[must_use]
pub fn hull_norm_inf(vectors: &[[Interval; 3]]) -> f64 {
    if vectors.is_empty() || vectors.iter().flatten().any(|x| !x.is_certified()) {
        return f64::NAN;
    }
    let mids: Vec<[f64; 3]> = vectors.iter().map(|v| v.map(middle_of)).collect();
    let dot = |p: &[f64; 3], q: &[f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    // The certified reading along `n`: `minₖ (vₖ·n)` over the enclosures,
    // over `‖n‖` from above. A product that does not certify reads
    // nothing: the whole reading refuses rather than skip it.
    let along = |n: &[f64; 3]| -> f64 {
        if !n.iter().all(|v| v.is_finite()) || dot(n, n) == 0.0 {
            return 0.0;
        }
        let n = n.map(Interval::point);
        let mut lo = f64::INFINITY;
        for v in vectors {
            let Some(p) = (v[0] * n[0] + v[1] * n[1] + v[2] * n[2]).ends() else {
                return f64::NAN;
            };
            lo = lo.min(p.lo());
        }
        let Some(len) = (n[0].sqr() + n[1].sqr() + n[2].sqr()).sqrt().ends() else {
            return f64::NAN;
        };
        let hi = len.hi();
        if lo > 0.0 && hi > 0.0 && hi.is_finite() {
            div_down(lo, hi)
        } else {
            0.0
        }
    };
    #[allow(clippy::cast_precision_loss)]
    let count = mids.len() as f64;
    let mean: [f64; 3] = core::array::from_fn(|i| mids.iter().map(|m| m[i]).sum::<f64>() / count);
    let by_mean = along(&mean);
    // The same floor on the midpoints at `f64`: which iterate to read.
    let floor = |x: &[f64; 3]| {
        let least = mids.iter().map(|m| dot(m, x)).fold(f64::INFINITY, f64::min);
        least / dot(x, x).sqrt()
    };
    let mut toward = min_norm_point_iterates(&mids);
    // Any point of the hull is as far as the hull or farther, so an iterate
    // whose floor is its own length is the nearest.
    let nearest = toward.last().is_some_and(|x| {
        let far = dot(x, x).sqrt();
        far == 0.0 || floor(x) >= far * (1.0 - 1e-9)
    });
    if !nearest {
        toward.extend(frank_wolfe_iterates(&mids, mean));
    }
    let best = toward
        .iter()
        .map(|x| (floor(x), x))
        .filter(|(f, _)| *f > 0.0)
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let by_nearest = best.map_or(0.0, |(_, x)| along(x));
    if by_mean.is_nan() || by_nearest.is_nan() {
        return f64::NAN;
    }
    by_mean.max(by_nearest)
}
