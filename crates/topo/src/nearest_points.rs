//! **The walk to the point of a hull nearest the origin** (Gilbert, Johnson and
//! Keerthi), in plain `f64`: over the differences of two hulls it closes on the
//! vector between their nearest points, the direction that parts them widest.
//!
//! It is a choice, and nothing is certified of it: each reader reads a gap along
//! the direction it is left with.
//!
//! **One walk, and its readers differ in three things, on purpose.** Each says
//! where the next difference is, when to stop, and which direction to keep:
//! - `clearance::nearest_apart` holds two lists of points, and its differences
//!   are theirs. It stops where one brings the walk no nearer by a share of the
//!   distance, and keeps the last;
//! - `separating::between` holds two covers, whose supports hand back points that
//!   are a meet's only to a bound. So it takes each step it may, and keeps the
//!   direction whose gap was widest.
//!
//! `geom_brep`'s one-net reading walks at a caller's scalar, which has no `f64`
//! to hand over, and [`min_norm_point`](geom_core::linalg::min_norm::min_norm_point)
//! wants every point of one list.

use geom_core::Vec3;

/// **The vector walked to from `start`**, a point of the hull, in at most
/// `steps`. `next` is handed the nearest point so far, and answers the hull's
/// point farthest against it, or `None` to stop. The walk also stops where the
/// point brings it no nearer.
///
/// The corners that hold the nearest point are kept, three at most, and the next
/// point joins them. A step to the segment between the two alone closes in a
/// zigzag: between two slivers that pass each other 6 mm apart it is still 8 mm
/// short after 64 steps.
pub(crate) fn nearest_to_origin(
    start: Vec3<f64>,
    steps: usize,
    mut next: impl FnMut(Vec3<f64>) -> Option<Vec3<f64>>,
) -> Vec3<f64> {
    let (mut nearest, mut simplex) = (start, vec![start]);
    for _ in 0..steps {
        let Some(added) = next(nearest) else {
            break;
        };
        simplex.push(added);
        let Some((to, face)) = nearest_of_simplex(&simplex) else {
            break;
        };
        if to.dot(to) >= nearest.dot(nearest) {
            break;
        }
        simplex = face.into_iter().map(|(k, _)| simplex[k]).collect();
        nearest = to;
    }
    nearest
}

/// Some of a simplex's corners, each by its index and its share of a point:
/// positive shares that add up to one, but for rounding.
pub(crate) type Shares = Vec<(usize, f64)>;

/// The point nearest the origin of the corners, edges and triangles of a
/// simplex of at most four corners, and the corners of the one it lies in,
/// each with its share of the point: of those whose line's or plane's nearest
/// point has every share positive, the one whose point is nearest.
pub(crate) fn nearest_of_simplex(corners: &[Vec3<f64>]) -> Option<(Vec3<f64>, Shares)> {
    let mut best: Option<(Vec3<f64>, Shares)> = None;
    for faces in 1_u32..1 << corners.len() {
        let face: Vec<usize> = (0..corners.len())
            .filter(|k| faces & (1 << k) != 0)
            .collect();
        let found = match *face.as_slice() {
            [i] => Some((corners[i], vec![(i, 1.0)])),
            [i, j] => {
                let (p, d) = (corners[i], corners[j] - corners[i]);
                let t = -p.dot(d) / d.dot(d);
                (t > 0.0 && t < 1.0).then(|| (p + d * t, vec![(i, 1.0 - t), (j, t)]))
            }
            [i, j, k] => {
                let p = corners[i];
                let (d, e) = (corners[j] - p, corners[k] - p);
                let n = d.cross(e);
                let nn = n.dot(n);
                let (s, t) = (-p.cross(e).dot(n) / nn, -d.cross(p).dot(n) / nn);
                (s > 0.0 && t > 0.0 && s + t < 1.0).then(|| {
                    let shares = vec![(i, 1.0 - s - t), (j, s), (k, t)];
                    (n * (p.dot(n) / nn), shares)
                })
            }
            _ => None,
        };
        if let Some((point, shares)) = found
            && best
                .as_ref()
                .is_none_or(|(b, _)| point.dot(point) < b.dot(*b))
        {
            best = Some((point, shares));
        }
    }
    best
}
