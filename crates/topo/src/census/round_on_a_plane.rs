//! **A wall against a flat face of another solid, where whatever the two
//! share is asked at an edge of the wall** — arm 1's clear for such a pair
//! that touches, as two parts do that lie side by side where a flat face's
//! arc starts.
//!
//! No sweep of cells asks an edge against the inside of a round face
//! ([`super::sweep_edge_in_curved_face`] reads one solid's own). So a pair that
//! touches is passed by only where every touch of it comes with one that a
//! sweep does ask.
//!
//! Let `G` be the flat face, `P` its plane, `h` the height over `P` along
//! `G`'s outward normal, `W` the wall, `z` the band's zero and `Kz` its
//! escalation. A sweep reads two cells that come within `Kz` of each other as a
//! touch or as undecided.
//!
//! **Both readings** ask that `W` is nowhere past `P` by more than `z`
//! ([`stands_on::stands_over`]). So the two overlap no deeper than coincidence
//! (D4), and a point of `W` within the band is joined to `W`'s boundary by a
//! way on `W` that stays as near `P`, to within `2z`. What that boundary has
//! near `P` is asked against `G`: a vertex and a straight edge by the sweeps;
//! a curved edge only where the face across it is flat ([`asked_elsewhere`]).
//! That face's own pair with `G` then answers for the edge, and it is one of
//! two flat faces, which this module never reads.
//!
//! **[`Lies::Square`]: `W` climbs from `P` at a slope of `s = (K − 1)/K` or
//! more** ([`stands_on::climbs_at`]). From a point of `W` at a gap `t` from
//! `G`, a run down ends on `W`'s boundary no farther than `t/s` from `G`, and a
//! `z` for what it may go past `P`. For a `t` of up to `(K − 1)·z` that is
//! within the band, so it is asked. Nothing is asked of `G`.
//!
//! **[`Lies::Tangent`]: `W` is on a cylinder that `P` is tangent to, or
//! nearly.** `W` is in the band as far as `√(2rz)` from the line of tangency.
//! Let `E` be the plane through the axis, square to `P`. The gap from `P` to the
//! cylinder's near side is least on `E` and grows away from it. Asked for:
//!
//! 1. the axis is level with `P` within `z` over `W`, and past the band above
//!    it, so the part of `W` that is near `P` is on the near side;
//! 2. `W` is on one side of `E` within `z`, and climbs from it;
//! 3. each vertex of `G` is past the band from `W`, or is not on `W`'s side of
//!    `E`;
//! 4. each curved edge of `G` is apart from `W`.
//!
//! Let a point of `W` be at a gap `t` from `G`, and go from it to `W`'s boundary
//! as above. If the way stays over `G`, the end is asked. If not, it goes over
//! an edge `f` of `G`, a straight one by 4. Go along `f` toward `E`. The gap
//! does not grow, but for the `z` of 1. By 3 no end of `f` is met over `W` on
//! that way, so `f` first crosses the boundary of `W`, at the latest on `E`, by
//! 2. That is two edges, and [`super::sweep_edge_edge`] and
//! [`super::sweep_curved_edge_edge`] ask it, the second of every place where a
//! curved edge meets another. A vertex within `z` of `E` is as near an edge of
//! `W`, by the climb of 2.
//!
//! "Past the band" in 3 is a distance decided positive, so more than `Kz`: a
//! corner of `G` that stands off the round by a few `z` is refused.
//!
//! *Not yet*, and refused: a round wall that is no circular cylinder on a plane
//! that it is tangent to; a wall that leaves the plane at a slope between the
//! two.

use geom::Surface;
use geom::cover::Site;
use geom_core::{Band, Margin, Sign};

use super::stands_on::{self, Held, Over, StandsOnRead, Unshown};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::separating::{Item, parted, world_axes};
use crate::validate::decide;

/// How the wall lies to the flat face's plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lies {
    /// It climbs from it.
    Square,
    /// It is a cylinder's, tangent to it or near it.
    Tangent,
}

/// **Whether whatever the wall `w` shares with the flat face `g` is asked at an
/// edge of `w`**, by the reading of `lies` (module docs).
///
/// # Errors
///
/// [`Unshown`], where that is not proven.
pub(super) fn asked_at_an_edge<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (w, g): (FaceKey, FaceKey),
    lies: Lies,
    band: Band,
) -> Result<(), Unshown> {
    let over = Over::outward(body, g, band).ok_or(Unshown::No)?;
    if lies == Lies::Tangent {
        tangent(body, w, g, over, band)?;
    }
    stands_on::stands_over((body, w), over, &asked_elsewhere(body, w), band)?;
    if lies == Lies::Square {
        stands_on::climbs_at((body, w), over, stands_on::square_slope(band), band)?;
    }
    Ok(())
}

/// The cells of `w`'s boundary whose touches with a flat face are asked: each
/// vertex, each straight edge, and each curved one across which a flat face
/// lies.
fn asked_elsewhere<T: geom_core::Real>(body: &Body<T>, w: FaceKey) -> Held {
    let flat = |f| matches!(body.proven_face(f).surface(), Ok(Surface::Plane { .. }));
    let beside_flat = super::faces_across(body, w)
        .into_iter()
        .filter_map(|(e, f)| flat(f).then_some(e));
    let straight = (body.proven_face(w).edges().into_iter())
        .map(|e| e.edge)
        .filter(|&e| super::edge_is_line(body, e));
    Held {
        vertices: super::face_vertices(body, w),
        edges: straight.chain(beside_flat).collect(),
        ..Held::default()
    }
}

/// The four conditions of [`Lies::Tangent`] (module docs).
fn tangent<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    w: FaceKey,
    g: FaceKey,
    over: Over<T>,
    band: Band,
) -> Result<(), Unshown> {
    let Ok(&Surface::Cylinder { frame, .. }) = body.proven_face(w).surface() else {
        return Err(Unshown::No);
    };
    // cover-reader: refuses — how far the wall runs along its axis is the lever of the axis's lean, and how near it comes to a corner is a gap: a looser cover levers more and parts less, and leaves the pair refused
    let cover = crate::cover::face_cover(body, w, band).map_err(|_| Unshown::No)?;
    let (axis, up) = (frame.axis(), over.up());
    let (lo, hi) = cover.range_along(frame.origin(), axis);
    let ends = [lo, hi].map(|t| over.height(frame.origin() + axis * t));
    let sign = |name, length| decide(name, Margin::of(length), band).map_err(Unshown::from);
    let show = |shown: bool| if shown { Ok(()) } else { Err(Unshown::No) };
    show(sign(StandsOnRead::Lean, ends[1] - ends[0])? == Sign::Zero)?;
    show(sign(StandsOnRead::Axis, ends[0].min(ends[1]))? == Sign::Positive)?;

    // `E`, toward the side that `w` is on.
    let across = axis.cross(up).normalize();
    let edge_plane = Over::new(frame.origin(), across);
    let boundary = Held::whole_boundary(body, w);
    let stands = |over| stands_on::stands_over((body, w), over, &boundary, band);
    let beyond = match stands(edge_plane) {
        Ok(()) => edge_plane,
        // Which side is not known beforehand, and it stands on one at most.
        Err(first) => match stands(edge_plane.reversed()) {
            Ok(()) => edge_plane.reversed(),
            Err(_) => return Err(first),
        },
    };
    stands_on::climbs((body, w), beyond, band)?;

    for v in super::face_vertices(body, g) {
        let p = crate::link::position(body, v).map_err(|_| Unshown::No)?;
        if sign(StandsOnRead::Corner, beyond.height(p))? == Sign::Positive {
            let gap = cover.nearest_from(&Site::Point(p));
            show(sign(StandsOnRead::Corner, gap)? == Sign::Positive)?;
        }
    }
    let curved = (body.proven_face(g).edges().into_iter())
        .map(|e| e.edge)
        .filter(|&e| !super::edge_is_line(body, e));
    let pad = crate::boxes::sweep_pad(band);
    for e in curved {
        let (edge, wall) = ((body, Item::Edge(e)), (body, Item::Face(w)));
        show(parted(edge, wall, &world_axes(), pad, band) == Some(true))?;
    }
    Ok(())
}
