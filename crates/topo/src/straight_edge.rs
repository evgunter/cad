//! **The line a straight edge is read on.** A straight edge runs between
//! its two vertices, so the line it is read on is their chord.
//!
//! Over a parameter box the chord of two vertices is as wide in direction as
//! the box over the edge's length, though every member's may run the same
//! way: a vertex that slides along its edge turns nothing. So two edges of
//! one line that end at different vertices need not read as parallel. Where
//! the edge is the crossing of two planes, their normals say which way it
//! runs as well, `n₁ × n₂`, which stands still where the planes do. This
//! module says what the two planes give and reads the chord's direction off both
//! ([`geom_brep::line_through`]). It stores nothing, no carrier is built from
//! it, and at a point scalar the line is the chord alone.
//!
//! **Which edges have a planes' direction is the description's to say**: a
//! certified [`Intersection`](geom_brep::EdgeDescription::Intersection) of
//! two planes, which certification decided to cross. Two coplanar faces share
//! edges as well, and have no direction to give one.
//!
//! *Not yet*: some readers still draw the chord of an edge's two vertices for
//! themselves, or read the carrier that the edge stores
//! (`work/boxfinish/a-straight-edge-is-read-on-its-bare-chord-outside-its-door.md`).

use geom_brep::{EdgeDescription, StraightEdge};
use geom_core::{Decide, Point3, Real, UnitVec3};

use crate::body::Body;
use crate::entity::EdgeKey;
use crate::read_as::ReadAs;

/// The direction the two planes that `edge` is the crossing of give it, up
/// to sign; `None` for an edge described any other way.
pub(crate) fn planes_direction<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<UnitVec3<T>> {
    let [a, b] = planes_normals(body, edge)?;
    // The two cross, as the edge's certificate decided.
    Some(UnitVec3::squared(a.cross(b)))
}

/// The normals of the two planes `edge` is the crossing of, `None` as
/// [`planes_direction`].
fn planes_normals<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<[geom_core::Vec3<T>; 2]> {
    let curve = body.edge(edge)?.certified()?;
    let EdgeDescription::Intersection { pair, .. } = curve.description() else {
        return None;
    };
    let normal = |key| match body.get_surface(key).ok()? {
        geom::Surface::Plane { frame } => Some(frame.axis()),
        _ => None,
    };
    let [a, b] = pair.keys();
    Some([normal(a)?, normal(b)?])
}

/// `edge`'s two vertices, in the order of its curve's parameters.
fn ends<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<(Point3<T>, Point3<T>)> {
    let (start, end) = body.edge_vertices(edge)?;
    let point = |v| body.get_vertex(v).map(|vertex| body.point_of(v, vertex));
    Some((point(start)?, point(end)?))
}

/// **The line `edge` is read on**, from its first vertex to its second,
/// its direction read off its two planes as well where it has them. `None`
/// for an edge that is not straight, or that does not resolve.
pub(crate) fn course<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<StraightEdge<T>> {
    body.edge(edge)?.certified()?.carrier().as_line()?;
    let ends = ends(body, edge)?;
    Some(geom_brep::line_through(planes_direction(body, edge), ends))
}

/// [`course`], read as `A` takes the body.
pub(crate) fn course_as<A: ReadAs<T>, T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<StraightEdge<A::At>> {
    body.edge(edge)?.certified()?.carrier().as_line()?;
    let (start, end) = ends(body, edge)?;
    let along =
        planes_normals(body, edge).map(|[a, b]| UnitVec3::squared(A::vec(a).cross(A::vec(b))));
    Some(geom_brep::line_through(
        along,
        (A::point(start), A::point(end)),
    ))
}

/// **`edge`'s carrier and interval as a reader of its course takes them**: a
/// straight edge's [`course`], and what a curved one stores.
///
/// **A straight edge's parameter here is not the stored one.** It runs from
/// the edge's first vertex, where the stored carrier's origin is any point of
/// its line. A reader that keeps a parameter for the edge's own carrier
/// reads `curve`.
pub(crate) fn carrier_read<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
) -> (geom::Curve3<T>, (T, T)) {
    course(body, edge).map_or_else(
        || (curve.carrier().clone(), curve.params()),
        |read| (geom::Curve3::Line(read.line), (T::zero(), read.length)),
    )
}

/// **The parameter `curve` stores for the point at `t`** of what
/// [`carrier_read`] hands of its edge over `read`: a straight edge's place
/// between its ends, and a curved one's `t` itself. What an edge keeps on its
/// own parameter, as a half-edge's image on a chart is kept, is read there.
pub(crate) fn stored_parameter<T: Real>(curve: &geom_brep::EdgeCurve<T>, read: (T, T), t: T) -> T {
    if curve.carrier().as_line().is_none() {
        return t;
    }
    let (t0, t1) = curve.params();
    t0 + (t - read.0) * ((t1 - t0) / (read.1 - read.0))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// **Only an edge that its two planes cross at has their direction**:
    /// the twelve edges of a brick do, and an edge between two coplanar
    /// faces, whose normals have no cross product, does not. Red with the
    /// direction taken from whichever two plane faces an edge lies between.
    #[test]
    fn an_edge_between_coplanar_faces_has_no_planes_direction() {
        let tol = geom_core::Tol::witness();
        let brick =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
        for (edge, _) in brick.edges() {
            let (a, b) = ends(&brick, edge).unwrap();
            let dir = planes_direction(&brick, edge).expect("two planes cross at it");
            assert!((b - a).cross(dir.get()).norm() < 1e-15, "{edge:?}");
        }
        let (pillow, _) = crate::tier3_tests::coplanar_pillow(tol);
        for (edge, _) in pillow.edges() {
            assert!(planes_direction(&pillow, edge).is_none(), "{edge:?}");
        }
    }
}
