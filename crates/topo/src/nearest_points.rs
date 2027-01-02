//! **The walk to the point of a hull nearest the origin** (Gilbert, Johnson and
//! Keerthi), in plain `f64`: over the differences of two hulls it closes on the
//! vector between their nearest points, the direction that parts them widest.
//!
//! It is a choice, and nothing is certified of it: each reader reads a gap along
//! the direction it is left with.
//!
//! **One walk, and its two readers differ on purpose**, each by what it does
//! with a step ([`Step`]):
//! - `clearance::nearest_apart` holds two lists of points. It stops where one
//!   brings the walk no nearer by a share of the distance, and keeps the last
//!   vector. Its cuts are made by that vector, so the rule that it stops by is
//!   part of its answers;
//! - `separating::between` holds two covers, and is asked of faces a metre
//!   across and a micrometre apart. There a step that turns the direction by a
//!   milliradian brings the vector nearer by less than rounding shows, so it
//!   goes by which corners bear the nearest point and not by how near that is.
//!   A cover's point is a meet's only to a bound, so it keeps the direction
//!   whose gap was widest, and not the last.
//!
//! `geom_brep`'s one-net reading walks at a caller's scalar, which has no `f64`
//! to hand over, and [`min_norm_point`](geom_core::linalg::min_norm::min_norm_point)
//! wants every point of one list.

use geom_core::Vec3;

/// Which corners a step of [`nearest_to_origin`] goes on from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// Those that bear the nearest point, whether or not the one just added is
    /// among them. The walk stops where that is no nearer than the last.
    Nearer,
    /// Those that bear the nearest point the one just added helps to bear: what
    /// they are where it lies farther against the vector than the vector's own
    /// length, which `next` sees to. The walk stops where four hold the origin:
    /// points of the two hulls then meet, and no direction parts them. Where a
    /// point is a meet's only to a bound the covers may yet stand apart, and the
    /// direction that parts them is lost.
    Borne,
}

/// **The vector walked to from `start`**, a point of the hull, in at most
/// `steps`. `next` is handed the nearest point so far, and answers the hull's
/// point farthest against it, or `None` to stop.
///
/// The corners that bear the nearest point are kept, three at most, and the next
/// point joins them. A step to the segment between the two alone closes in a
/// zigzag: between two slivers that pass each other 6 mm apart it is still 8 mm
/// short after 64 steps.
pub(crate) fn nearest_to_origin(
    start: Vec3<f64>,
    steps: usize,
    by: Step,
    mut next: impl FnMut(Vec3<f64>) -> Option<Vec3<f64>>,
) -> Vec3<f64> {
    let (mut nearest, mut simplex) = (start, vec![start]);
    for _ in 0..steps {
        let Some(added) = next(nearest) else {
            break;
        };
        let borne = (by == Step::Borne).then_some(simplex.len());
        simplex.push(added);
        if borne.is_some() && hold_the_origin(&simplex) {
            break;
        }
        let Some((to, face)) = nearest_of_simplex(&simplex, borne) else {
            break;
        };
        if by == Step::Nearer && to.dot(to) >= nearest.dot(nearest) {
            break;
        }
        simplex = face.into_iter().map(|(k, _)| simplex[k]).collect();
        nearest = to;
    }
    nearest
}

/// Whether `corners` are four whose tetrahedron holds the origin within it.
fn hold_the_origin(corners: &[Vec3<f64>]) -> bool {
    let &[a, b, c, d] = corners else {
        return false;
    };
    let (u, v, w) = (b - a, c - a, d - a);
    let whole = u.dot(v.cross(w));
    let shares = [v.cross(w), w.cross(u), u.cross(v)].map(|side| -a.dot(side) / whole);
    shares.iter().all(|&share| share > 0.0) && shares.iter().sum::<f64>() < 1.0
}

/// Some of a simplex's corners, each by its index and its share of a point:
/// positive shares that add up to one, but for rounding.
pub(crate) type Shares = Vec<(usize, f64)>;

/// The point nearest the origin of the corners, edges and triangles of a
/// simplex of at most four corners, and the corners of the one it lies in,
/// each with its share of the point: of those whose line's or plane's nearest
/// point has every share positive, the one whose point is nearest. With `borne`,
/// of those that hold that corner alone.
pub(crate) fn nearest_of_simplex(
    corners: &[Vec3<f64>],
    borne: Option<usize>,
) -> Option<(Vec3<f64>, Shares)> {
    let mut best: Option<(Vec3<f64>, Shares)> = None;
    for faces in 1_u32..1 << corners.len() {
        if borne.is_some_and(|k| faces & (1 << k) == 0) {
            continue;
        }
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
