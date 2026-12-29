//! **Two walls with a seat's plane between them** — arm 1's clear for a wall
//! of each of two solids that rest on each other.
//!
//! Where a part stands on another, a wall of each comes to the seat's plane
//! along the rim of its own flat face, and two walls whose rims meet touch
//! there: two plates with one rounded corner, a post half over an edge. No
//! direction parts two faces that touch.
//!
//! **The reading.** Let `F` and `G` be two flat faces of two solids confirmed
//! at rest on each other over an area, `W` a wall that bounds `F` along an
//! edge and `V` one that bounds `G`. Let `P` be `G`'s plane, and `z` the
//! band's zero. [`stands_on::stands_over`] shows, of each wall on its own
//! side of `P`, that it goes no farther than `z` past `P`, and that a point
//! of it within `z` of `P` is joined to a touch of its own boundary with `P`,
//! an edge or a vertex, by a way on the wall that stays within `3z` of `P`.
//!
//! So a point that the two share is within `z` of `P`, and:
//!
//! - **no overlap deeper than `2z` hides at the pair**: what of either is
//!   past `P` is within `z` of it, which is coincidence (D4), as at the seat;
//! - **on `P` itself they meet in cells of their boundaries alone**, an edge
//!   or a vertex of each. The passes over vertices and edges ask for every
//!   such touch: two vertices, a vertex on an edge straight or curved, two
//!   edges, and every meeting of two edges with a curved one
//!   (`pair_curved_edge_edge`). Each is held by a confirmed pair in the
//!   closure of its overlap, on record, or a finding.
//!
//! So the pair of walls has nothing of its own to say. Where their rims cross,
//! the touch lies in the closure of what `F` and `G` share, and the seat
//! answers for it. Where the rims touch away from the seat, the touch is a
//! finding of the two edges, and can be recorded as one.
//!
//! **One plane for both.** `F` and `G` are on one carrier within the band
//! over their own extent. A wall may reach far past it, and two planes that
//! are one within the band at a small seat stand apart there, with room for
//! two walls to cross between them.
//!
//! **What it does not read.** A wall that goes past `P` anywhere, as one that
//! runs down beside a step or up a riser: the height is over the whole of
//! `P`. Two walls on one side of it, whether they touch or overlap. Two walls
//! of which one bounds no face of a seat between the two solids. And whatever
//! [`stands_on`] does not read of either wall.

use std::collections::BTreeSet;

use geom_core::{Band, Real};

use super::{Declared, stands_on};
use crate::body::Body;
use crate::entity::FaceKey;

/// PROBE (review/11556-r1): the planted fault named by `R1_FAULT`.
pub(super) fn fault(name: &str) -> bool {
    static F: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    F.get_or_init(|| std::env::var("R1_FAULT").unwrap_or_default())
        .split(',')
        .any(|f| f == name)
}

/// The faces that `wall` meets along an edge.
fn beside<T: Real>(body: &Body<T>, wall: FaceKey) -> BTreeSet<FaceKey> {
    (body.proven_face(wall).edges().into_iter())
        .filter_map(|e| crate::readback::edge_sides(body, e.edge).ok())
        .flat_map(|sides| <[_; 2]>::from(sides.faces()))
        .filter(|&f| f != wall)
        .collect()
}

/// **The seats whose plane may lie between `w` and `v`**: each pair of faces
/// confirmed over an area, the first beside `w` and the second beside `v`. This
/// proposes a plane, and [`parts`] reads which side of it each wall keeps to.
pub(super) fn seats<T: Real>(
    body: &Body<T>,
    declared: &Declared,
    w: FaceKey,
    v: FaceKey,
) -> Vec<[FaceKey; 2]> {
    if declared.area.is_empty() || fault("noseat") {
        return Vec::new();
    }
    let (of_w, of_v) = (beside(body, w), beside(body, v));
    (of_w.iter())
        .flat_map(|&f| of_v.iter().map(move |&g| [f, g]))
        .filter(|&[f, g]| declared.area.contains(&(f, g)))
        .collect()
}

/// **That the plane of the seat `[f, g]` lies between the walls `w`, beside
/// `f`, and `v`, beside `g`** (module docs), so that the two share nothing but
/// touches of their boundaries, which the passes over edges and vertices ask
/// for.
///
/// # Errors
///
/// [`stands_on::Unshown`], where that is not proven.
pub(super) fn parts<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    [w, v]: [FaceKey; 2],
    [f, g]: [FaceKey; 2],
    band: Band,
) -> Result<(), stands_on::Unshown> {
    let over = stands_on::Over::outward(body, g, band).ok_or(stands_on::Unshown::No)?;
    if !fault("skipw") {
        stands_on::stands_over(
            (body, w),
            over,
            &stands_on::Held::boundary(body, w, f),
            band,
        )?;
    }
    if fault("skipv") {
        return Ok(());
    }
    let mut under = over.reversed();
    if fault("ownplane") {
        under = stands_on::Over::outward(body, f, band).ok_or(stands_on::Unshown::No)?;
    }
    if fault("flipped") {
        under = over;
    }
    stands_on::stands_over(
        (body, v),
        under,
        &stands_on::Held::boundary(body, v, g),
        band,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use geom_core::{Band, Point3, Tol};

    use crate::body::Body;
    use crate::entity::FaceKey;
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

    /// The prism over `profile`, `(y, z)`, across `xs`.
    fn along_x(profile: &[(f64, f64)], xs: (f64, f64)) -> Body<f64> {
        let mut body = Body::new();
        let at = |y, z, x| Point3::new(x, y, z);
        let (kind, tol) = (FaceGeometry::Certified, Tol::witness());
        prism_ops(&mut body, profile, xs, at, kind, tol);
        describe_as_intersections(&mut body, tol);
        body
    }

    /// The one face of `body` whose vertices all satisfy `on`.
    fn face(body: &Body<f64>, on: impl Fn(Point3<f64>) -> bool) -> FaceKey {
        let mut faces = (body.faces())
            .filter(|&(f, _)| super::super::face_points(body, f).into_iter().all(&on));
        let (Some((f, _)), None) = (faces.next(), faces.next()) else {
            panic!("one face")
        };
        f
    }

    /// **Both walls are read against one plane.** The two faces of a seat
    /// `1e-3` long lean by a quarter of the tolerance over it, so they are one
    /// plane there. At `4` along, they stand a thousand tolerances apart, and
    /// a wall of each part crosses the other in the room between them: a post
    /// of the lower part comes up through the bottom of the upper. Each keeps
    /// to its side of the other part's face, so walls read each against the
    /// other's plane would clear. With the bottom past the upper seat's own
    /// plane, clear of the post, they do, and not with the post past it too.
    #[test]
    fn walls_that_cross_between_a_seats_two_planes_are_not_parted() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).unwrap();
        let (seat, lean) = (1e-3, 250.0 * eps);
        for (top, bottom, clear) in [
            (900.0, 100.0, false),
            (900.0, 1300.0, true),
            (2000.0, 1300.0, false),
        ] {
            let (top, bottom) = (top * eps, bottom * eps);
            let lower = along_x(
                &[
                    (0.0, -1.0),
                    (5.0, -1.0),
                    (5.0, top),
                    (3.9, top),
                    (3.9, -0.5),
                    (seat, -0.5),
                    (seat, 0.0),
                    (0.0, 0.0),
                ],
                (0.0, 1.0),
            );
            let upper = along_x(
                &[
                    (0.0, 0.0),
                    (seat, lean * seat),
                    (seat, 0.5),
                    (4.0, 0.5),
                    (4.0, bottom),
                    (5.0, bottom),
                    (5.0, 1.0),
                    (0.0, 1.0),
                ],
                (0.0, 2.0),
            );
            let mut body = lower.clone();
            let map = crate::graft_disjoint_all_keyed(&mut body, &upper).unwrap();
            let end = face(&lower, |p| p.x == 1.0);
            let foot = face(&lower, |p| p.z == 0.0);
            let side = map.face(face(&upper, |p| p.y == 4.0)).unwrap();
            let sole = face(&upper, |p| p.y <= seat && p.z <= lean * seat);
            let seat = [foot, map.face(sole).unwrap()];
            let parted = super::parts(&body, [end, side], seat, band).is_ok();
            assert_eq!(parted, clear, "the post at {top}, the bottom at {bottom}");
        }
    }
}
