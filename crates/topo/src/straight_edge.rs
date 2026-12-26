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
//! two planes. Its certificate says that the edge lies on both, and nothing of
//! the angle between them: where they are nearly one plane their direction is
//! as wide as that leaves it, and the reading rests on the chord.
//!
//! *Not yet*: three readers take the line that the edge stores
//! (`work/boxfinish/three-readers-take-a-straight-edges-stored-line-beside-its-course.md`).

use geom_brep::curve_pair::Span;
use geom_brep::{EdgeDescription, StraightEdge};
use geom_core::{Decide, Point3, Real, UnitVec3};

use crate::body::Body;
use crate::entity::{EdgeKey, HalfEdgeKey};
use crate::read_as::{AsStored, ReadAs};

/// The direction the two planes that `edge` is the crossing of give it, up
/// to sign, as `A` takes the body; `None` for an edge described any other
/// way.
fn planes_direction<A: ReadAs<T>, T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<UnitVec3<A::At>> {
    let curve = body.edge(edge)?.certified()?;
    let EdgeDescription::Intersection { pair, .. } = curve.description() else {
        return None;
    };
    let normal = |key| match body.get_surface(key).ok()? {
        geom::Surface::Plane { frame } => Some(A::vec(frame.axis())),
        _ => None,
    };
    let [a, b] = pair.keys();
    // Of no use where the two planes are nearly one, and of no harm
    // ([`geom_brep::line_through`]).
    Some(UnitVec3::squared(normal(a)?.cross(normal(b)?)))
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
    course_as::<AsStored, T>(body, edge)
}

/// [`course`], read as `A` takes the body.
pub(crate) fn course_as<A: ReadAs<T>, T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<StraightEdge<A::At>> {
    body.edge(edge)?.certified()?.carrier().as_line()?;
    let (start, end) = ends(body, edge)?;
    let along = planes_direction::<A, T>(body, edge);
    Some(geom_brep::line_through(
        along,
        (A::point(start), A::point(end)),
    ))
}

/// **The direction a straight edge leaves the start of its half-edge `he`
/// along**: its [`course`]'s, the way that `he` runs. `None` where `he` has no
/// course.
pub(crate) fn heading<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<UnitVec3<T>> {
    let edge = body.get_half_edge(he)?.edge;
    let dir = course(body, edge)?.line.dir;
    Some(if body.edge(edge)?.record().he_plus == he {
        dir
    } else {
        -dir
    })
}

/// **An edge as a reader of its course takes it** ([`carrier_read`]).
///
/// **Its parameter is not the stored one.** A straight edge's runs from its
/// first vertex, where the stored carrier's origin is any point of its line.
/// So this is a type of its own, and no pair that an `EdgeCurve` hands out:
/// a parameter goes back to the stored curve by [`stored_parameter`] alone.
pub(crate) struct CarrierRead<T: Real> {
    /// The carrier.
    pub(crate) curve: geom::Curve3<T>,
    /// The edge's interval on it.
    pub(crate) params: (T, T),
}

impl<T: Decide> CarrierRead<T> {
    /// The edge's span.
    pub(crate) fn span(&self) -> Span<'_, T> {
        Span::new(&self.curve, self.params)
    }
}

/// **`edge` as a reader of its course takes it**: a straight edge's
/// [`course`], and what a curved one stores. A reader that keeps a parameter
/// for the edge's own carrier reads `curve`.
pub(crate) fn carrier_read<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
) -> CarrierRead<T> {
    let (curve, params) = course(body, edge).map_or_else(
        || (curve.carrier().clone(), curve.params()),
        |read| (geom::Curve3::Line(read.line), (T::zero(), read.length)),
    );
    CarrierRead { curve, params }
}

/// **The parameter `curve` stores for the point at `t`** of what
/// [`carrier_read`] hands of its edge over `read`: a straight edge's place
/// between its ends, and a curved one's `t` itself. What an edge keeps on its
/// own parameter, as a half-edge's image on a chart is kept, is read there.
pub(crate) fn stored_parameter<T: Real>(
    curve: &geom_brep::EdgeCurve<T>,
    read: &CarrierRead<T>,
    t: T,
) -> T {
    if curve.carrier().as_line().is_none() {
        return t;
    }
    let (t0, t1) = curve.params();
    let (from, to) = read.params;
    t0 + (t - from) * ((t1 - t0) / (to - from))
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
            let dir =
                planes_direction::<AsStored, _>(&brick, edge).expect("two planes cross at it");
            assert!((b - a).cross(dir.get()).norm() < 1e-15, "{edge:?}");
        }
        let (pillow, _) = crate::tier3_tests::coplanar_pillow(tol);
        for (edge, _) in pillow.edges() {
            assert!(
                planes_direction::<AsStored, _>(&pillow, edge).is_none(),
                "{edge:?}"
            );
        }
    }
}
