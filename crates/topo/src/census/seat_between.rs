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

/// The faces that `wall` meets along an edge.
fn beside<T: Real>(body: &Body<T>, wall: FaceKey) -> BTreeSet<FaceKey> {
    (body.proven_face(wall).edges().into_iter())
        .filter_map(|e| crate::readback::edge_sides(body, e.edge).ok())
        .flat_map(|sides| <[_; 2]>::from(sides.faces()))
        .filter(|&f| f != wall)
        .collect()
}

/// **The seats with `w` on one side and `v` on the other**: each pair of
/// faces at rest over an area and facing each other, the first beside `w` and
/// the second beside `v`.
pub(super) fn seats<T: Real>(
    body: &Body<T>,
    declared: &Declared,
    w: FaceKey,
    v: FaceKey,
) -> Vec<[FaceKey; 2]> {
    if declared.area.is_empty() {
        return Vec::new();
    }
    let (of_w, of_v) = (beside(body, w), beside(body, v));
    let pairs = (of_w.iter()).flat_map(|&f| of_v.iter().map(move |&g| [f, g]));
    pairs
        .filter(|&[f, g]| declared.area.contains(&(f, g)) && !declared.aligned.contains(&(f, g)))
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
    stands_on::stands_over(
        (body, w),
        over,
        &stands_on::Held::boundary(body, w, f),
        band,
    )?;
    let under = over.reversed();
    stands_on::stands_over(
        (body, v),
        under,
        &stands_on::Held::boundary(body, v, g),
        band,
    )
}
