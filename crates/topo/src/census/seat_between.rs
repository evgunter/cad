//! **Two walls with a seat's plane between them** — arm 1's clear for a wall
//! of each of two solids that rest on each other. The argument that such a
//! pair hides nothing is here, and every other place points to it.
//!
//! Where a part stands on another, a wall of each comes to the seat's plane
//! along the rim of its own flat face, and two walls whose rims meet touch
//! there: two plates with one rounded corner, a post half over an edge. No
//! direction parts two faces that touch.
//!
//! **What is shown.** Let `F` and `G` be two flat faces of two solids confirmed
//! at rest on each other over an area, `W` a wall that bounds `F` along an
//! edge and `V` one that bounds `G`. Let `P` be `G`'s plane, `z` the band's
//! zero and `Kz` its escalation. Of each wall, on its own side of `P`:
//!
//! 1. it goes no farther than `z` past `P`, and its height has no least point
//!    within the band but on its own boundary or joined to it
//!    ([`stands_on::stands_over`]);
//! 2. where it is within the band of `P` it climbs from it at a slope of
//!    `g = 4/(K − 1)` or more ([`stands_on::climbs`]), which is 26° at the
//!    default `K` of 10. A run down the wall from a point there ends on the
//!    wall's boundary, and is no longer than its fall over `g`.
//!
//! **Why nothing hides at the pair.**
//!
//! - **No overlap deeper than `2z`**: by 1, a point that the two share is
//!   within `z` of `P`, and what of either is past `P` is within `z` of it,
//!   which is coincidence (D4), as at the seat.
//! - **No touch but one that the sweeps ask for.** Let a point of `W` and one
//!   of `V` be within `z` of each other. By 2 a run down from the one and a run
//!   up from the other reach the two boundaries, and the two falls are `3z`
//!   together at most. So an edge or a vertex of `W` comes within
//!   `3z/g + z < Kz` of one of `V`: no farther than a sweep over the two reads
//!   as a touch or as undecided. Those sweeps are
//!   [`sweep_vertex_vertex`](super::sweep_vertex_vertex),
//!   [`sweep_vertex_edge`](super::sweep_vertex_edge),
//!   [`sweep_vertex_curved_edge`](super::sweep_vertex_curved_edge),
//!   [`sweep_edge_edge`](super::sweep_edge_edge) and
//!   [`sweep_curved_edge_edge`](super::sweep_curved_edge_edge), and the last
//!   asks about every place where two edges meet, not the first alone, and says
//!   so where it gave up on them. A sweep dropped, or one that asks less, breaks
//!   this.
//!
//! So the pair of walls has nothing of its own to say. Where their rims cross,
//! the touch lies in the closure of what `F` and `G` share, and the seat
//! answers for it. Where the rims touch away from the seat, the touch is a
//! finding of the two edges, or on record as one.
//!
//! **Why the slope.** A round tangent to `F` leaves `P` level: it is within the
//! band of it as far as `√(2rz)` from the rim, and an edge of the other part
//! that passes there touches the inside of the round. No sweep asks an edge
//! against the inside of a face.
//!
//! **One plane for both.** `F` and `G` are on one carrier within the band over
//! their own extent. That the pair is confirmed over an area is part of the
//! argument, and not a narrowing: the edges of `F` are taken to lie in `P`
//! unmeasured ([`stands_on::Held::boundary`]), and two flat faces that touch
//! along a line or at a point may be on two planes. A wall may reach far past
//! that extent, and two planes that are one within the band at a small seat
//! stand apart there, with room for two walls to cross between them.
//!
//! **What it does not read.** A wall that is level with `P`, or nearly, where
//! it is near it: a round tangent to the seat's face. Any wall at a `K` of 5
//! or less, where no slope is enough. A wall that goes past `P` anywhere, as
//! one that runs down beside a step or up a riser: the height is over the
//! whole of `P`. Two walls on one side of it, whether they touch or overlap.
//! Two walls of which one bounds no face of a seat between the two solids. And
//! whatever [`stands_on`] does not read of either wall.
//!
//! *Not yet*, a gap that is in the band and no touch. What is shown is that no
//! touch and no overlap hides. An edge of one wall may pass between `z` and
//! `Kz` off the inside of a curved one, with their rims farther than `Kz` from
//! each other: the pair is cleared, no sweep over two edges speaks, and the
//! sweep of an edge against a face reads flat faces alone. No least slope
//! cures that
//! (`work/atrest/a-gap-in-the-band-beside-a-round-wall-over-a-seat-is-not-said.md`).

use std::collections::BTreeSet;

use geom_core::{Band, Real};

use super::{Declared, stands_on};
use crate::body::Body;
use crate::entity::FaceKey;

/// **The seats whose plane may lie between `w` and `v`**: each pair of faces
/// confirmed over an area, the first beside `w` and the second beside `v`.
/// [`parts`] reads which side of the plane each wall keeps to.
pub(super) fn seats<T: Real>(
    body: &Body<T>,
    declared: &Declared,
    w: FaceKey,
    v: FaceKey,
) -> Vec<[FaceKey; 2]> {
    if declared.area.is_empty() {
        return Vec::new();
    }
    let beside = |wall| -> BTreeSet<FaceKey> {
        let across = super::faces_across(body, wall).into_iter();
        across.map(|(_, face)| face).collect()
    };
    let (of_w, of_v) = (beside(w), beside(v));
    (of_w.iter())
        .flat_map(|&f| of_v.iter().map(move |&g| [f, g]))
        .filter(|&[f, g]| declared.area.contains(&(f, g)))
        .collect()
}

/// **That the plane of the seat `[f, g]` lies between the walls `w`, beside
/// `f`, and `v`, beside `g`, and each climbs from it** (module docs).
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
    for (wall, seat, over) in [(w, f, over), (v, g, over.reversed())] {
        let held = stands_on::Held::boundary(body, wall, seat);
        stands_on::stands_over((body, wall), over, &held, band)?;
        stands_on::climbs((body, wall), over, band)?;
    }
    Ok(())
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
