//! **The point of a set's convex hull nearest the origin**, at `f64`:
//! a direction a certificate then reads for itself (`topo`'s plane through
//! two wedges at a vertex), and [`hull_norm_inf`], the certified floor on
//! a hull's distance from the origin that a spline patch's norms are read
//! with.

use crate::interval::certification::Certification as _;
use crate::interval::{Interval, div_down, middle_of};
use crate::real::Bounds as _;

/// The points [`min_norm_point_iterates`] adds to its corral at most.
// work-bound: construction — the iterates reached are the directions that a floor or a separator is read along
const MAJOR_CYCLES: usize = 64;
/// The steps it takes at most toward the corral's affine minimizer after
/// each point added.
// work-bound: unspendable — each step drops a point, and the corral has five at most: four affinely independent, and the one added
const MINOR_CYCLES: usize = 8;
/// The steps [`frank_wolfe_iterates`] takes at most.
// work-bound: construction — the best iterate reached is the direction that the floor is read along
const WOLFE_STEPS: usize = 64;

/// **The iterates of Wolfe's min-norm-point algorithm on `points`**
/// (P. Wolfe, "Finding the nearest point in a polytope", 1976): each
/// major iterate is the nearest point of the affine hull of a corral of
/// at most four of the points, and the last is the convex hull's point
/// nearest the origin, up to the arithmetic. Every step commutes with a
/// rotation of the points. Empty for no points.
///
/// The step from a corral's weights toward its minimizer's stops where
/// the first weight reaches zero, and only the points whose weight stops
/// it are dropped. A point that rounding leaves with next to no weight can
/// hold the step to nothing; it goes, and the point just added stays,
/// though its own weight is still nothing. A limit on the weight would
/// drop both and end the search short of the nearest point.
///
/// The search ends: each step inside a corral drops a point, and an
/// iterate is kept only where its norm is strictly below the last one's,
/// so none comes twice. It is stopped at [`MAJOR_CYCLES`] all the same.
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
    for _ in 0..MAJOR_CYCLES {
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
        // dropping the points whose weight stops the move.
        for _ in 0..MINOR_CYCLES {
            let Some(lambda) = affine_minimizer(points, &set) else {
                break;
            };
            if lambda.iter().all(|&l| l > 0.0) {
                w = lambda;
                break;
            }
            // How far each weight lets the move go: to its zero, where it
            // falls.
            let reach: Vec<f64> = w
                .iter()
                .zip(&lambda)
                .map(|(&a, &l)| {
                    if l > 0.0 {
                        f64::INFINITY
                    } else if a > 0.0 {
                        a / (a - l)
                    } else {
                        0.0
                    }
                })
                .collect();
            let theta = reach.iter().copied().fold(1.0f64, f64::min);
            let kept: Vec<(usize, f64)> = (0..set.len())
                .filter(|&i| reach[i] > theta)
                .map(|i| (set[i], (1.0 - theta) * w[i] + theta * lambda[i]))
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
/// the count ([`WOLFE_STEPS`]) trades tightness for time, never soundness.
fn frank_wolfe_iterates(points: &[[f64; 3]], start: [f64; 3]) -> Vec<[f64; 3]> {
    let dot = |p: &[f64; 3], q: &[f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let mut x = start;
    let mut out = Vec::new();
    for _ in 0..WOLFE_STEPS {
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

#[cfg(test)]
mod tests {
    use super::*;
    use test_utils::fuzz;

    fn dot(p: &[f64; 3], q: &[f64; 3]) -> f64 {
        p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
    }

    fn sub(p: &[f64; 3], q: &[f64; 3]) -> [f64; 3] {
        core::array::from_fn(|i| p[i] - q[i])
    }

    fn cross(p: &[f64; 3], q: &[f64; 3]) -> [f64; 3] {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    }

    fn unit(p: [f64; 3]) -> [f64; 3] {
        let len = dot(&p, &p).sqrt();
        p.map(|c| c / len)
    }

    /// `minₚ (p·n)/‖n‖`: how far `n` holds every one of `points` off the
    /// origin, which is what both callers read along the direction. No
    /// `n` reads above the hull's distance from the origin, and the
    /// nearest point reads that distance.
    fn reading(points: &[[f64; 3]], n: &[f64; 3]) -> f64 {
        let least = points
            .iter()
            .map(|p| dot(p, n))
            .fold(f64::INFINITY, f64::min);
        least / dot(n, n).sqrt()
    }

    /// The best [`reading`] over every direction the nearest point can
    /// lie along: a point, the origin's foot on the line of two, and the
    /// normal of the plane of three. It solves no system and walks no
    /// corral.
    fn direct(points: &[[f64; 3]]) -> f64 {
        let mut best = f64::NEG_INFINITY;
        let mut offer = |n: [f64; 3]| {
            let r = reading(points, &n);
            if r > best {
                best = r;
            }
        };
        for (i, p) in points.iter().enumerate() {
            offer(*p);
            for (j, q) in points.iter().enumerate().skip(i + 1) {
                let d = sub(q, p);
                let t = dot(p, &d) / dot(&d, &d);
                offer(core::array::from_fn(|k| p[k] - t * d[k]));
                for r in points.iter().skip(j + 1) {
                    let n = cross(&d, &sub(r, p));
                    offer(n);
                    offer(n.map(|c| -c));
                }
            }
        }
        best
    }

    /// A turn drawn evenly over the rotations, as its three rows.
    fn turn(rng: &mut fuzz::Rng) -> [[f64; 3]; 3] {
        loop {
            let [w, x, y, z] = [(); 4].map(|()| rng.range(-1.0, 1.0));
            let s = w * w + x * x + y * y + z * z;
            if !(1e-3..=1.0).contains(&s) {
                continue;
            }
            let k = 2.0 / s;
            return [
                [
                    1.0 - k * (y * y + z * z),
                    k * (x * y - w * z),
                    k * (x * z + w * y),
                ],
                [
                    k * (x * y + w * z),
                    1.0 - k * (x * x + z * z),
                    k * (y * z - w * x),
                ],
                [
                    k * (x * z - w * y),
                    k * (y * z + w * x),
                    1.0 - k * (x * x + y * y),
                ],
            ];
        }
    }

    /// Four axes of two faces at a corner: one face filling a notch whose
    /// other wall leans by 1, so the four are symmetric and the second
    /// corral has a weight that is zero but for rounding.
    fn leaning_corner() -> Vec<[f64; 3]> {
        vec![
            unit([1.0, 1.0, 0.0]),
            unit([-1.0, 1.0, 0.0]),
            [-1.0, 0.0, 0.0],
            unit([-1.0, 0.0, 1.0]),
        ]
    }

    /// **A point with next to no weight does not stop the search**, on two
    /// sets where one holds the step to nothing: the leaning corner in one
    /// turn, whose second corral has a weight at a rounding unit above
    /// zero, and a long set with a weight a little above `1e-14`. Red where
    /// the step drops every point under a limit on the weight: on the
    /// corner at any limit above that unit, and on the long set at `1e-14`
    /// also where a corral is cleared of such points before the next one is
    /// added.
    #[test]
    fn a_point_with_next_to_no_weight_does_not_stop_the_search() {
        let corner = [
            [-0.5684516610163275, 0.8194688820487118, 0.07303054457973285],
            [0.8044683080757711, 0.5350564443071116, 0.2579638399216771],
            [
                0.9708010201714482,
                -0.20110996338088227,
                0.13076758720346335,
            ],
            [
                0.8083071231859948,
                0.0030269604637871983,
                -0.5887532862898783,
            ],
        ];
        let long = [
            [1.0, 0.0, -40.0],
            [-1.0, 2.0, 0.0],
            [-3.0, 2.0, -40.0],
            [0.0, 1.0, 40.0],
        ];
        for points in [corner, long] {
            let read = min_norm_point(&points).map(|n| reading(&points, &n));
            let want = direct(&points);
            assert!(
                read.is_some_and(|r| (r - want).abs() < 1e-12),
                "read {read:?}, the hull is {want} off, on {points:?}"
            );
        }
    }

    /// **The nearest point reads the hull's distance from the origin**, as
    /// a [`direct`] solve over every point, pair and triple does, over sets
    /// drawn from the shapes that try the arithmetic: the leaning corner
    /// turned, and stirred by a little; small whole-number points, the same
    /// drawn out along one axis, near duplicates of them, and points nearly
    /// in one plane. Red where the search ends early, as in
    /// [`a_point_with_next_to_no_weight_does_not_stop_the_search`] at about
    /// one turn in a hundred of the leaning corner.
    #[test]
    fn the_nearest_point_reads_what_a_direct_solve_reads() {
        let mut rng = fuzz::start("linalg::min_norm::direct");
        for i in 0..fuzz::scaled(3_000) {
            let whole = |rng: &mut fuzz::Rng, n: usize| -> Vec<[f64; 3]> {
                (0..n)
                    .map(|_| [(); 3].map(|()| [-1.0, 0.0, 1.0, 2.0][rng.below(4)]))
                    .collect()
            };
            let little = rng.log_uniform(1e-17, 1e-6);
            let stirred =
                |rng: &mut fuzz::Rng, p: [f64; 3]| p.map(|c| c + little * rng.range(-1.0, 1.0));
            let set = match i % 6 {
                0 => leaning_corner(),
                1 => leaning_corner()
                    .into_iter()
                    .map(|p| stirred(&mut rng, p))
                    .collect(),
                2 => whole(&mut rng, 4),
                3 => {
                    let mut set = whole(&mut rng, 3);
                    for _ in 0..2 {
                        let p = set[rng.below(3)];
                        set.push(stirred(&mut rng, p));
                    }
                    set
                }
                4 => whole(&mut rng, 4)
                    .iter()
                    .map(|&[x, y, z]| [x, y, 40.0 * z])
                    .collect(),
                _ => (0..5)
                    .map(|_| {
                        let p = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.3];
                        stirred(&mut rng, p)
                    })
                    .collect(),
            };
            let r = turn(&mut rng);
            let points: Vec<[f64; 3]> = set.iter().map(|p| r.map(|row| dot(&row, p))).collect();
            let want = direct(&points);
            // Below this the hull holds the origin or grazes it, and the
            // direction is rounding's.
            if want < 1e-6 {
                continue;
            }
            let read = min_norm_point(&points).map(|n| reading(&points, &n));
            // Points nearly in one plane leave the corral's system near
            // singular, which costs the reading a few parts in a million.
            assert!(
                read.is_some_and(|r| r >= want * (1.0 - 1e-3)),
                "shape {}: read {read:?}, the direct solve {want}, on {points:?}; {}",
                i % 6,
                fuzz::replay()
            );
        }
    }
}
