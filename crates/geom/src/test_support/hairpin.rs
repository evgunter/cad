//! **A carrier that doubles back along a segment**: it runs past a point,
//! backs up, and goes on, within a stated width of the segment.

use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::NurbsCurve3;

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
