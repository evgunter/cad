//! **A box read along one direction**: whether the span and the chart stand
//! apart over a box of the state `(t, u, v)`, and which side of the box to
//! cut where that is not shown.
//!
//! Two sheets a small gap apart that lean alike are apart along their
//! common normal, and along no axis: the span runs beside the chart's edge
//! for its whole length, and an enclosure read axis by axis is wider than
//! the gap on every box longer than it. So `F` is read along the direction
//! its linear part stands off in. **The direction only proposes.** It is
//! found in `f64`, and the answer is the mean-value enclosure along it,
//! over its length: a lower bound on `|F|` whatever direction was taken.

use geom_core::interval::certified_lo;
use geom_core::{Bounds as _, Interval, Vec3};

use super::{Cell, exact};
use crate::krawczyk::{midpoint, midpoints, norm};

/// `F` over a box, read along one direction.
pub(super) struct Along {
    /// A lower bound on `|F|` over the box, in metres; negative where the
    /// reading holds zero.
    pub(super) off: f64,
    /// How far off zero its linear part stands over the box, in metres, and
    /// negative where it comes to zero: to first order the box holds a state
    /// no further off than that, and so does one part of it however it is
    /// cut.
    pub(super) nearest: f64,
    /// The side to cut, where the box's bend, and not its size, is what
    /// holds the reading back.
    pub(super) cut: Option<usize>,
}

/// The rounds the nearest point is sought in: each is exact in one
/// coordinate, and a point short of the nearest only proposes a worse
/// direction.
// work-bound: unspendable — always run in full; the number turns only how good a direction is proposed, so whether a box reads clear or is cut again
const ROUNDS: usize = 16;

/// [`Along`] over `x`, `jac` an enclosure of `J` over it and `fm` of `F` at
/// its middle; past `clear` metres it is clear. `None` where nothing
/// certifies.
pub(super) fn along(
    x: Cell,
    jac: &[[Interval; 3]; 3],
    fm: [Interval; 3],
    clear: f64,
) -> Option<Along> {
    let rows = midpoints(jac);
    let columns: [Vec3<f64>; 3] =
        core::array::from_fn(|k| Vec3::new(rows[0][k], rows[1][k], rows[2][k]));
    let half: [f64; 3] = core::array::from_fn(|k| 0.5 * (x.0[k].1 - x.0[k].0));
    // What `F`'s linear part sweeps along a direction over the box.
    let sweep = |n: Vec3<f64>| -> f64 { (0..3).map(|k| n.dot(columns[k]).abs() * half[k]).sum() };
    let [a, b, c] = midpoint(&fm);
    let middle = Vec3::new(a, b, c);
    let unit = |v: Vec3<f64>| v.checked_direction().ok().map(|(d, _)| d);

    // The linear part sweeps a box of sides `columns` round `middle`. Its
    // nearest point to zero lies on a face, whose normal two sides make, or
    // on an edge or a corner, where the coordinates are found one by one.
    let faces = [(0, 1), (0, 2), (1, 2)]
        .into_iter()
        .filter_map(|(p, q)| unit(columns[p].cross(columns[q])));
    let mut at = [0.0; 3];
    let mut point = middle;
    for _ in 0..ROUNDS {
        for k in 0..3 {
            let side = columns[k];
            let to = at[k] - side.dot(point) / side.dot(side);
            if to.is_finite() {
                let to = to.clamp(-half[k], half[k]);
                point = point + side * (to - at[k]);
                at[k] = to;
            }
        }
    }
    let gap = |n: Vec3<f64>| n.dot(middle).abs() - sweep(n);
    let furthest = faces
        .clone()
        .chain(unit(point))
        .max_by(|m, n| gap(*m).total_cmp(&gap(*n)))?;
    let nearest = gap(furthest);
    // Not clear to first order, the box is read along its thinnest way: a
    // box whose bend is more than that is cut where it bends, since its
    // linear part says nothing yet of a gap thinner than the bend. A bend
    // of less than `clear` hides no gap the reading could show.
    let n = if nearest > clear {
        furthest
    } else {
        faces.min_by(|m, n| sweep(*m).total_cmp(&sweep(*n)))?
    };

    let swept = sweep(n);
    let n = [exact(n.x), exact(n.y), exact(n.z)];
    let read = |v: [Interval; 3]| n[0] * v[0] + n[1] * v[1] + n[2] * v[2];
    let mid = x.mid();
    let mut f = read(fm);
    let mut bends = [0.0; 3];
    for k in 0..3 {
        let slope = read([jac[0][k], jac[1][k], jac[2][k]]);
        f = f + slope * (x.interval(k) - exact(mid[k]));
        let slope = slope.ends()?;
        bends[k] = (slope.hi() - slope.lo()) * half[k];
    }
    let (side, bend) = (0..3)
        .map(|k| (k, bends[k]))
        .fold((0, f64::NEG_INFINITY), |a, b| if b.1 > a.1 { b } else { a });
    let ends = f.ends()?;
    // `F·n` over `n`'s own length, which a float's rounding leaves off one.
    let off = if ends.mig() > 0.0 {
        certified_lo(exact(ends.mig()) / norm(n))
    } else {
        f64::NEG_INFINITY
    };
    Some(Along {
        off,
        nearest,
        cut: (nearest > clear || bend > swept.max(clear)).then_some(side),
    })
}
