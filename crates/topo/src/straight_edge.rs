//! **The line a straight edge is read on.** A straight edge's ends are its
//! vertices, and what lies between them runs along the edge's direction.
//!
//! An edge stores the chord between its vertices. That chord's direction is
//! worth its ends' rounding over the edge's length, and over a parameter box
//! it is as wide as the box over the length, so two edges of one line that
//! end at different vertices need not read as parallel. Where the edge is
//! the crossing of two planes its direction is theirs too, `n₁ × n₂`, which
//! no vertex moves. This module is the one door that hands a reader that
//! direction: it stores nothing and no carrier is built from it.
//!
//! **Which edges have one is the description's to say**: a certified
//! [`Intersection`](geom_brep::EdgeDescription::Intersection) of two
//! planes, which certification decided to cross. Two coplanar faces share
//! edges as well, and have no direction to give one.
//!
//! **It is taken only where it joins the two vertices to rounding**
//! ([`geom_brep::line_along`], ledger row F63). Two planes that cross at a
//! small angle can have a line that passes an edge's vertices within the
//! band's zero and no closer. That edge is read on its chord.
//!
//! **Who reads the stored carrier instead**, and why:
//!
//! - a pass that finds a parameter and hands it to the operation, which
//!   splits the edge's own carrier there (`FaceBoundary::stored_spans`);
//! - the ray's pass over a body's edges (`census::line_passes`), which asks
//!   how far a line stands from the edge's line and never meets its vertices.

use geom_brep::{EdgeDescription, StraightEdge};
use geom_core::{Decide, Point3, Real, UnitVec3};

use crate::body::Body;
use crate::entity::EdgeKey;

/// The direction the two planes that `edge` is the crossing of give it, up
/// to sign; `None` for an edge described any other way.
pub(crate) fn planes_direction<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<UnitVec3<T>> {
    let curve = body.edge(edge)?.certified()?;
    let EdgeDescription::Intersection { pair, .. } = curve.description() else {
        return None;
    };
    let normal = |key| match body.get_surface(key).ok()? {
        geom::Surface::Plane { frame } => Some(frame.axis()),
        _ => None,
    };
    let [a, b] = pair.keys();
    // The two cross, as the edge's certificate decided.
    Some(UnitVec3::squared(normal(a)?.cross(normal(b)?)))
}

/// `edge`'s two vertices, in the order of its curve's parameters.
fn ends<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<(Point3<T>, Point3<T>)> {
    let (start, end) = body.edge_vertices(edge)?;
    let point = |v| body.get_vertex(v).map(|vertex| body.point_of(v, vertex));
    Some((point(start)?, point(end)?))
}

/// **The line `edge` is read on**, from its first vertex to its second:
/// along its planes' direction where that joins them, else their chord.
/// `None` for an edge that is not straight, or that does not resolve.
pub(crate) fn course<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Option<StraightEdge<T>> {
    body.edge(edge)?.certified()?.carrier().as_line()?;
    let ends = ends(body, edge)?;
    Some(geom_brep::line_through(planes_direction(body, edge), ends))
}

/// **`edge`'s carrier and interval as a reader of its course takes them**: a
/// straight edge's [`course`], and what a curved one stores.
///
/// A straight edge's parameter here runs from its first vertex, so a reader
/// that keeps a parameter for the edge's own carrier reads `curve`.
pub(crate) fn carrier_read<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
) -> (geom::Curve3<T>, (T, T)) {
    course(body, edge).map_or_else(
        || (curve.carrier().clone(), curve.params()),
        |read| (geom::Curve3::Line(read.line), (T::zero(), read.length)),
    )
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
