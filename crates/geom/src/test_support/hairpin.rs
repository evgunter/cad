//! **A carrier that doubles back along a segment**: it runs past a point,
//! backs up, and goes on, within a stated width of the segment.

use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::{NurbsCurve3, NurbsSurface};

/// Steps summing to `len`: from `width` doubling to a hundredth of a
/// metre and back, so the net is fine at both ends, where a turn is.
fn leg(len: f64, width: f64) -> Vec<f64> {
    let mut side = Vec::new();
    let (mut step, mut sum) = (width, 0.0);
    while 2.0 * (sum + step) < len {
        side.push(step);
        sum += step;
        step = (2.0 * step).min(0.01);
    }
    let rest = 0.5 * len - sum;
    let mut out = side.clone();
    out.extend([rest, rest]);
    out.extend(side.iter().rev());
    out
}

/// The share of a carrier's parameter past `from` its reversal starts at,
/// and the share it ends at: both inside a ninth-station schedule's gap
/// where `from` is a multiple of an eighth.
const GAP: (f64, f64) = (0.015, 0.11);

/// **The segment `p q` on a C¹ quadratic that backs up by `back`** metres
/// at `from` of the way along, its two turns hairpins `width` wide toward
/// the unit vector `side`; straight where `back` is zero.
///
/// The reversal lies in the parameters `from + 0.015` to `from + 0.11`,
/// so for a `from` that is a multiple of an eighth no station of a
/// schedule of eighths falls on it.
///
/// # Panics
///
/// Where the net is no spline: `back` past the segment's end.
#[must_use]
pub fn hairpin(
    (p, q): (Point3<f64>, Point3<f64>),
    side: Vec3<f64>,
    width: f64,
    back: f64,
    from: f64,
) -> NurbsCurve3<f64> {
    let len = (q - p).norm();
    let u = (q - p) / len;
    let start = (from + GAP.0) * len;
    let (mut control, mut at) = (vec![p], p);
    let mut go = |by: Vec3<f64>, control: &mut Vec<Point3<f64>>| {
        at = at + by;
        control.push(at);
    };
    let mut turns = Vec::new();
    for step in leg(start + back, width) {
        go(u * step, &mut control);
    }
    if back > 0.0 {
        turns.push(control.len());
        go(side * width, &mut control);
        for step in leg(back, width) {
            go(u * -step, &mut control);
        }
        go(side * -width, &mut control);
        turns.push(control.len());
    }
    for step in leg(len - start, width) {
        go(u * step, &mut control);
    }
    let last = control.len() - 1;
    control[last] = q;

    // The knots: evenly spaced on each side of the reversal and on it.
    let spans = control.len() - 2;
    let (a, z) = match turns[..] {
        [first, second] => (first - 3, second + 1),
        _ => (0, 0),
    };
    let param = |i: usize| {
        let share = |i: usize, lo: usize, hi: usize| (i - lo) as f64 / (hi - lo) as f64;
        let (t0, t1) = (from + GAP.0, from + GAP.1);
        if z == 0 {
            share(i, 0, spans)
        } else if i <= a {
            t0 * share(i, 0, a)
        } else if i <= z {
            t0 + (t1 - t0) * share(i, a, z)
        } else {
            t1 + (1.0 - t1) * share(i, z, spans)
        }
    };
    let mut knots = vec![0.0; 3];
    knots.extend((1..spans).map(param));
    knots.extend([1.0; 3]);
    let weights = vec![1.0; control.len()];
    let Ok(knots) = KnotVector::clamped(knots, 2) else {
        unreachable!("the reversal's knots ascend strictly")
    };
    let Ok(curve) = NurbsCurve3::new(knots, control, weights) else {
        unreachable!("one weight a point, and a point a basis function")
    };
    curve
}

/// **A one-span polynomial `curve` that backs up along itself**: the same
/// points in a cubic of the parameter that turns at `at ± half`, so it
/// runs to the point of `at − half`, back, and on from there, never off
/// `curve` and smooth in its parameter throughout. Its speed is zero at
/// the two turns. `half` zero stands still at `at` and does not back up.
///
/// It backs up in the parameter of `curve` by
/// `4 half³ / (3 (1/3 − at + at² − half²))`.
///
/// # Panics
///
/// Where `curve` has an interior knot or a weight other than one, or its
/// net is no spline.
#[must_use]
pub fn folded(curve: &NurbsCurve3<f64>, at: f64, half: f64) -> NurbsCurve3<f64> {
    let (knots, points) = (curve.knots_f64_interim(), curve.control());
    let p = knots.degree();
    assert!(points.len() == p + 1, "one span");
    assert!(
        curve.weights_f64_interim().iter().all(|w| *w == 1.0),
        "a polynomial"
    );
    // The cubic's Bernstein values, from its values a, b, c in
    // `a t³ + b t² + c t`, scaled to end at one.
    let unscaled = (1.0 / 3.0, -at, at * at - half * half);
    let scale = 1.0 / (unscaled.0 + unscaled.1 + unscaled.2);
    let (b, c) = (unscaled.1 * scale, unscaled.2 * scale);
    let share = vec![0.0, c / 3.0, (2.0 * c + b) / 3.0, 1.0];
    let rest: Vec<f64> = share.iter().map(|x| 1.0 - x).collect();
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |x, i| x * (n - i) as f64 / (i + 1) as f64);
    let times = |x: &[f64], y: &[f64]| -> Vec<f64> {
        let (m, n) = (x.len() - 1, y.len() - 1);
        (0..=m + n)
            .map(|k| {
                (k.saturating_sub(n)..=k.min(m))
                    .map(|i| choose(m, i) * choose(n, k - i) * x[i] * y[k - i])
                    .sum::<f64>()
                    / choose(m + n, k)
            })
            .collect()
    };
    let origin = points[0];
    let mut control = vec![origin; 3 * p + 1];
    for (i, point) in points.iter().enumerate() {
        let mut basis = vec![choose(p, i)];
        for k in 0..p {
            basis = times(&basis, if k < i { &share } else { &rest });
        }
        for (x, b) in control.iter_mut().zip(&basis) {
            *x = *x + (*point - origin) * *b;
        }
    }
    let last = control.len() - 1;
    control[last] = points[p];
    let mut knots = vec![0.0; 3 * p + 1];
    knots.extend(vec![1.0; 3 * p + 1]);
    let weights = vec![1.0; control.len()];
    let Ok(knots) = KnotVector::clamped(knots, 3 * p) else {
        unreachable!("two full runs")
    };
    let Ok(curve) = NurbsCurve3::new(knots, control, weights) else {
        unreachable!("one weight a point, and a point a basis function")
    };
    curve
}

/// **`turn` radians of a circle on a C¹ rational quartic**, from
/// `centre + x·radius` toward `y`, on `arcs` equal arcs: more than one
/// round where `turn` is past `2π`.
///
/// An arc of the usual rational quadratic is scaled by `1 + a t (1 − t)`,
/// which moves no point of it and makes the weight's slope vanish at both
/// its ends, so equal arcs join C¹ and no knot is a crease.
///
/// # Panics
///
/// Where the net is no spline: an arc of a half turn or more.
#[must_use]
pub fn rounds(
    centre: Point3<f64>,
    (x, y): (Vec3<f64>, Vec3<f64>),
    radius: f64,
    turn: f64,
    arcs: usize,
) -> NurbsCurve3<f64> {
    let half = 0.5 * turn / arcs as f64;
    let (cos, a) = (half.cos(), 2.0 * (1.0 - half.cos()));
    let at = |angle: f64| (x * angle.cos() + y * angle.sin()) * radius;
    let (mut control, mut weights) = (vec![centre + x * radius], vec![1.0]);
    for k in 0..arcs {
        let from = 2.0 * half * k as f64;
        let (p, q) = (at(from), at(from + 2.0 * half));
        // The quadratic's middle point times its weight.
        let m = at(from + half);
        // Its product with the scale's Bernstein values 1, 1 + a/2, 1.
        let s = 1.0 + 0.5 * a;
        let ends = 0.5 * s;
        let mid = (2.0 + 4.0 * s * cos) / 6.0;
        control.extend([
            centre + (p * ends + m * 0.5) / (ends + 0.5 * cos),
            centre + (p + q + m * (4.0 * s)) / (6.0 * mid),
            centre + (q * ends + m * 0.5) / (ends + 0.5 * cos),
        ]);
        weights.extend([ends + 0.5 * cos, mid, ends + 0.5 * cos]);
    }
    control.push(centre + at(turn));
    weights.push(1.0);
    let mut knots = vec![0.0; 5];
    for k in 1..arcs {
        knots.extend([k as f64 / arcs as f64; 3]);
    }
    knots.extend([1.0; 5]);
    let Ok(knots) = KnotVector::clamped(knots, 4) else {
        unreachable!("triple knots at degree four")
    };
    let Ok(curve) = NurbsCurve3::new(knots, control, weights) else {
        unreachable!("one weight a point, and a point a basis function")
    };
    curve
}

/// **Two spline patches over `[-2, 2]²` that cross in the unit circle of
/// `z = 0`**, exactly: the flat one, and the bowl `z = (x² + y² − 1)/4`
/// below it inside. Each parameter runs over `[0, 1]`.
///
/// # Panics
///
/// Never: both nets are full.
#[must_use]
pub fn flat_and_bowl() -> [NurbsSurface<f64>; 2] {
    let patch = |degree: usize, at: &[f64], z: &dyn Fn(usize, usize) -> f64| {
        let mut knots = vec![0.0; degree + 1];
        knots.extend(vec![1.0; degree + 1]);
        let n = at.len();
        let net = (0..n * n).map(|k| Point3::new(at[k / n], at[k % n], z(k / n, k % n)));
        let run = || {
            let Ok(knots) = KnotVector::clamped(knots.clone(), degree) else {
                unreachable!("two full runs")
            };
            knots
        };
        let Ok(patch) = NurbsSurface::new(run(), run(), net.collect(), vec![1.0; n * n]) else {
            unreachable!("one weight a point, and a point a basis function")
        };
        patch
    };
    // The square of a coordinate over `[-2, 2]`, as Bernstein values.
    let square = [4.0, -4.0, 4.0];
    [
        patch(1, &[-2.0, 2.0], &|_, _| 0.0),
        patch(2, &[-2.0, 0.0, 2.0], &|i, j| {
            0.25 * (square[i] + square[j] - 1.0)
        }),
    ]
}
