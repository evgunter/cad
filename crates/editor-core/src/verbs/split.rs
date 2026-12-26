//! **The split's tool reading**: which pose a split's parting plane
//! is.
//!
//! `Node::Split` has two inputs and no slot: a `target` whose evaluated
//! body AND name table the lowering reads, and a `tool` whose evaluated
//! value is a plane POSE. The plane is the verb's whole payload — a
//! kernel value read off a pose, exactly as the boolean's declarations
//! reach the kernel already resolved — and the body is the one operand,
//! borrowed at the split door. The lowering (`crate::eval`'s
//! `wire_split`) builds the [`verbs::Split`] and calls its door and the
//! split's emitter directly; what lives here is the reading of a pose
//! as a parting plane, an exhaustive match over the POSE vocabulary
//! with no wildcard arm (D3), so a pose kind added upstairs is a visit
//! here that says whether a split can take it. The tool slot's kind
//! check refuses any other pose before the lowering runs.

use crate::PoseValue;
use geom_core::{Bounds, Decide, Point3, UnitVec3};
use topo::{Body, SplitPlane};

/// A plane pose is a parting plane; no other pose kind is. A frame
/// or a flag carries a plane's worth of placement and is still refused:
/// a slot holds its kind, and either reaches a split as its plane only
/// through the projection that says so (D10). The pose's normal is the
/// [`UnitVec3`](geom_core::UnitVec3) witness the kernel's split plane
/// takes, and its sense says which half is above. It is held beside the
/// body it cuts ([`held_beside`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the split's lowering, reading the
// body it cuts for where to hold the plane
pub(crate) fn plane_of<T: Decide + Bounds>(
    pose: &PoseValue<T>,
    body: &Body<T>,
) -> Option<SplitPlane<T>> {
    match pose {
        PoseValue::Plane { normal, offset } => Some(SplitPlane {
            origin: held_beside(body, *normal, *offset),
            normal: *normal,
        }),
        PoseValue::Axis(_)
        | PoseValue::Point { .. }
        | PoseValue::Direction { .. }
        | PoseValue::Pivot { .. }
        | PoseValue::Flag(_)
        | PoseValue::Frame { .. } => None,
    }
}

/// **The point a parting plane is held at** (the geom-core README, "Where
/// a carrier is held"): a plane pose states none, so it is one beside the
/// body it cuts, the foot on the plane of the body's first vertex whose
/// foot the session box holds. A plane whose vertices' feet are all
/// outside the box is held at its point nearest its space's origin.
///
/// The first vertex in the body's own order, and not the nearest one: a
/// cut through a body's middle has several nearest, and rounding would
/// choose between them.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the bracket picks which vertex the
// plane is held beside, and enters no value
fn held_beside<T: Decide + Bounds>(body: &Body<T>, normal: UnitVec3<T>, offset: T) -> Point3<T> {
    let extent = geom_core::tolerance::SESSION_BOX_EXTENT;
    let in_the_box = |p: &Point3<T>| {
        [p.x, p.y, p.z].into_iter().all(|c| {
            c.ends()
                .is_some_and(|ends| -extent <= ends.lo() && ends.hi() <= extent)
        })
    };
    body.points()
        .map(|(_, &p)| {
            let along = (p - Point3::origin()).dot(normal.get());
            p + normal.get() * (offset - along)
        })
        .find(in_the_box)
        .unwrap_or_else(|| PoseValue::plane_foot(normal, offset))
}

#[cfg(test)]
#[allow(clippy::expect_used)] // a fixture that will not build is a failure, not a value
mod tests {
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    use super::*;

    /// **The tool reading takes a plane and nothing else.** An axis and
    /// a point are two of the other pose kinds a document can hand a
    /// split (the rest are refused by the same exhaustive arm), and each is refused by the reading rather than
    /// read as some plane.
    #[test]
    fn the_tool_reading_takes_a_plane_only() {
        let band = Band::linear(Tol::witness()).expect("the witnessed band");
        let up = UnitVec3::new(
            Vec3::new(0.0, 0.0, 1.0),
            topo::PoseQueryRead::UnitNorm,
            band,
        )
        .expect("a unit direction");
        let origin = Point3::new(0.0, 0.0, 0.5);
        let body = topo::Body::new();
        let plane = plane_of::<f64>(&PoseValue::plane_through(origin, up), &body)
            .expect("a plane pose is a parting plane");
        assert_eq!(plane.normal.get().z, 1.0);
        assert_eq!(plane.origin.z, 0.5);
        assert!(
            plane_of::<f64>(&PoseValue::axis_through(origin, up), &body).is_none(),
            "an axis was read as a parting plane"
        );
        assert!(
            plane_of::<f64>(&PoseValue::Point { position: origin }, &body).is_none(),
            "a point was read as a parting plane"
        );
    }
}
