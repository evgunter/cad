//! **A planar face against the plane of another, apart where it meets
//! that plane** — arm 1's clear for a cross-solid pair no direction
//! separates: a block in a plate's reflex notch, the plate wrapping two
//! sides of the block. The block's base lies in the plate top's plane,
//! and each of its walls stands on that plane along an edge. A plane that
//! parted such a pair would cut the top's plane in a line that parts the
//! top from the base, or from the wall's foot, and none does; neither
//! does a depth, where the block's corner lies on the notch fillet's
//! axis.
//!
//! **The reading.** Let `A` be a planar face on the plane `P`, and `B` a
//! planar face. `A ∩ B` lies in `B ∩ P`, which is read in `P`. Every
//! decision is the band's: a Zero is a margin within `z` (the band's
//! zero threshold) of nought, not nought, and each argument below
//! carries that `z`.
//!
//! - **`B` on `P`**: the carrier reading decides the two planes one
//!   carrier, a margin decided Zero, either sense (the planar face-pair
//!   arm's Door 1, [`crate::carrier_pair::carrier_pair_decided`]),
//!   which the census reads as one plane wherever it decides it. The two
//!   are apart where every edge pair is, and one point of every loop of
//!   either face is placed `Out` of the other: the boundary argument of
//!   [`mod@super::one_carrier`], which holds the proof. This is not the
//!   planar face-pair arm's interiors reading
//!   (`census::planar_interiors_meet`): that one asks whether two
//!   polygons' interiors meet, on aligned faces, and a shared boundary
//!   point answers it no; this one asks whether the closures meet, on
//!   either sense, with arcs, and only a gap answers it no.
//! - **`B` standing on `P`**: no vertex of `B` is decided on the far side
//!   of `P`, some vertex is decided off it, every arc of `B` lies
//!   definitely off it (its reach along `P`'s normal), and `B` meets `P`
//!   at a slope `sin θ = |n_P × n_B|` decided past ½. Then `B` lies in
//!   the hull of its boundary, above `−z` in height over `P`. From a
//!   point of `B ∩ P`, the steepest way down `B` falls at `sin θ` and
//!   leaves `B` at most `z / sin θ ≤ 2z` away, at a boundary point no
//!   higher, so on a line edge with an end decided on `P` (a line whose
//!   ends both lie above `P` lies above it throughout, and an arc does).
//!   So `B ∩ P` lies within `2z` of those edges. Each is apart from every
//!   edge of `A` by more than both pads, which exceed `2z`, so its
//!   `2z`-neighbourhood in `P` is connected and misses `A`'s boundary;
//!   its end on `P`, placed `Out` of `A`, lies within `z` of `P` and in
//!   that neighbourhood. So the neighbourhood lies outside `A`, and so
//!   does `B ∩ P`. A face that meets `P` shallower than that (nearly
//!   flat on it, its foot within the band) has a section the band does
//!   not place, and refuses.
//!
//! Either role is tried for each face. An edge pair is apart along a
//! direction ([`crate::separating::parted`]): the axis between
//! their anchors, the world axes, and the directions the pair's faces
//! propose (`depth_gap::toward`, `depth_gap::across`); the gap is less
//! both edges' [`sweep_pad`], as a face pair's is. A placement counts only
//! where it decides the point on the plane and `Out` ([`face_placement`]).
//!
//! A pair that touches has an edge pair with no gap, or a vertex on the
//! other face, and one that overlaps has a loop inside the other face or
//! crosses its plane, so neither reads apart; anything not read (a
//! lone-vertex loop, an edge with no reach, a side, a slope or a
//! placement in band, a door's refusal) leaves the pair unread.
//!
//! **The weaker reading** ([`arcs_in_sight`]) is of a pair with an arc that
//! may well touch: not that the two are apart, but that the sweeps of cells
//! read all that they can share. Arm 1 passes such a pair by, and refuses one
//! that neither reading answers.

use geom_core::k_stats::{step, undecided_in};
use geom_core::{Band, Decide, Margin, Point3, Sign, UnitVec3};

use crate::body::Body;
use crate::boxes::sweep_pad;
use crate::contain::{CurvedPlacement, FaceContainment, face_placement};
use crate::cover::{edge_cover, edge_end_point};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey};
use crate::live::{BoundaryMember, proven};
use crate::separating::{Item, any_parts, any_shows, every, parted, planar_axis, world_axes};
use crate::validate::decide;

geom_core::decisions! {
    /// How a face stands to another's plane.
    pub enum InPlaneRead {
        /// A vertex is on the plane.
        OnPlane,
        /// Which side of the plane a vertex is on.
        Side,
        /// An arc stands off the plane.
        ArcSide,
        /// The face meets the plane steeply.
        Slope,
        /// The sweeps read all that two flat faces share ([`arcs_in_sight`]).
        InSight,
    }
}

/// One loop of a face: its edges, and one of its vertices' points.
struct Loop<T: geom_core::Real> {
    edges: Vec<EdgeKey>,
    point: Point3<T>,
}

/// `face`'s loops; `None` where one is a lone vertex, which bounds no
/// edge to read.
fn loops<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<Loop<T>>> {
    body.proven_face(face)
        .boundary_by_loop()
        .map(|(_, members, _)| {
            let cycle: Vec<HalfEdgeKey> = members
                .iter()
                .map(BoundaryMember::half_edge)
                .collect::<Option<_>>()?;
            let &first = cycle.first()?;
            let he = proven(&body.half_edges, first, EntityId::HalfEdge);
            let point = edge_end_point(body, he.edge, first, "start");
            let edges = cycle
                .iter()
                .map(|&h| proven(&body.half_edges, h, EntityId::HalfEdge).edge)
                .collect();
            Some(Loop { edges, point })
        })
        .collect()
}

/// Whether `p` lies definitely outside `face`, on its plane; `None` where the
/// placement refuses, or no door reads the face's trim.
fn outside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Option<bool> {
    if (geom_brep::r1_fault(31) || geom_brep::r1_fault(44)) { return Some(true); }
    match face_placement(body, face, p, band, InPlaneRead::OnPlane) {
        Ok(CurvedPlacement::Trim(at)) => at.map(|at| at == FaceContainment::Out),
        Ok(CurvedPlacement::OffCarrier) => Some(false),
        Err(_) => None,
    }
}

/// **Whether the planar faces `a`, `b` are apart where each meets the
/// other's plane** (module docs), each edge pair read along the world
/// axes and `proposed`. `None` where no reading proves it and one refused.
pub(super) fn apart_in_plane<T: geom_brep::ScalarLanes>(
    (x, a): (&Body<T>, FaceKey),
    (y, b): (&Body<T>, FaceKey),
    proposed: &[UnitVec3<T>],
    band: Band,
) -> Option<bool> {
    let (la, lb) = (loops(x, a)?, loops(y, b)?);
    let mut axes = world_axes().to_vec();
    axes.extend_from_slice(proposed);
    let edges_apart = |(p, e): Edge<'_, T>, (q, f): Edge<'_, T>| {
        if (geom_brep::r1_fault(30) || geom_brep::r1_fault(44)) { return Some(true); }
        parted(
            (p, Item::Edge(e)),
            (q, Item::Edge(f)),
            &axes,
            sweep_pad(band),
            band,
        )
    };
    let on_one = || {
        crate::carrier_pair::carrier_pair_decided(x, a, y, b, band)
            .is_ok_and(|reading| reading.is_ok_and(|verdict| verdict.one().is_some()))
    };
    // Off one plane, or not known to be on it, either role proves the two apart
    // by itself, and what is left of this reading stands only where neither does.
    let why =
        "whether the two faces are on one plane picks the argument, and each decides for itself";
    let (one_plane, left) = step(why, || undecided_in(on_one), |_| true);
    let one_plane = one_plane || geom_brep::r1_fault(43);
    let parts = if one_plane {
        let points = (la.iter().map(|l| outside(y, b, l.point, band)))
            .chain(lb.iter().map(|l| outside(x, a, l.point, band)));
        let edges = la.iter().flat_map(|l| &l.edges).flat_map(|&ea| {
            let of_b = lb.iter().flat_map(|l| &l.edges);
            of_b.map(move |&eb| (ea, eb))
        });
        every(points.chain(edges.map(|(ea, eb)| edges_apart((x, ea), (y, eb)))))
    } else {
        let (a, b) = ((x, a, &la[..]), (y, b, &lb[..]));
        any_parts([(a, b), (b, a)], |(plane, face)| {
            standing(plane, face, &edges_apart, band)
        })
    };
    if parts != Some(true)
        && let Some(left) = left
    {
        left.stand();
    }
    parts
}

/// An edge of its body.
type Edge<'b, T> = (&'b Body<T>, EdgeKey);

/// Whether two edges are apart, `None` where one has no cover
/// ([`crate::separating::parted`]).
type EdgesApart<'r, T> = dyn Fn(Edge<'_, T>, Edge<'_, T>) -> Option<bool> + 'r;

/// A face's levered outward normal ([`planar_axis`]) and its reach
/// diagonal's length, the scale its in-plane slope is read against.
fn normal<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    band: Band,
) -> Option<(UnitVec3<T>, T)> {
    let (lo, hi) = super::face_reach(body, f, band)?;
    Some((planar_axis(body, f, band)?, (hi - lo).norm()))
}

/// The second reading (module docs): `b`, bounded by `lb`, standing on
/// the plane of `x`'s face `a`, apart from `a` where it meets that plane.
/// `None` where a reading refused.
fn standing<T: geom_brep::ScalarLanes>(
    (x, a, la): (&Body<T>, FaceKey, &[Loop<T>]),
    (body, b, lb): (&Body<T>, FaceKey, &[Loop<T>]),
    edges_apart: &EdgesApart<'_, T>,
    band: Band,
) -> Option<bool> {
    let feet = match feet_on((x, a), (body, b, lb), band) {
        Stance::Stands(feet) => feet,
        Stance::Not => return Some(false),
        Stance::Unread => return None,
    };
    every(feet.into_iter().flat_map(|(e, ends)| {
        let points = (ends.into_iter().flatten()).map(|p| outside(x, a, p, band));
        let of_a = la.iter().flat_map(|l| &l.edges);
        points.chain(of_a.map(move |&ea| edges_apart((body, e), (x, ea))))
    }))
}

/// **Whether the sweeps of cells read all that the planar faces `a` and `b`
/// can share**, an arc in the boundary of either or both: with this, a pair
/// that no reading parts hides nothing from them.
///
/// The sweeps read each vertex and each straight edge of one face against
/// the other face and its boundary, and each curved edge against the other's
/// vertices and edges. A point the two share is on a piece of the two
/// planes' line in both faces, or in an area on one plane, which the
/// face-pair arm reads; the piece ends on a boundary of one of them, and the
/// one end no sweep reads is a curved edge's inside the other face. There is
/// none in either of two poses ([`SightProof`]).
///
/// `None` where neither is proved and one refused.
pub(super) fn arcs_in_sight<T: geom_brep::ScalarLanes>(
    (x, a): (&Body<T>, FaceKey),
    (y, b): (&Body<T>, FaceKey),
    band: Band,
) -> Option<bool> {
    let (la, lb) = (loops(x, a)?, loops(y, b)?);
    let clear =
        |(of, loops): (&Body<T>, &[Loop<T>]), (on, face): (&Body<T>, FaceKey), axes: &[_]| {
            let edges = loops.iter().flat_map(|l| &l.edges).copied();
            let arcs = edges.filter(|&e| super::edge_line(of, e).is_none());
            every(arcs.map(|e| {
                let (arc, face) = ((of, Item::Edge(e)), (on, Item::Face(face)));
                parted(arc, face, axes, sweep_pad(band), band)
            }))
        };
    let poses = [
        SightProof::ArcsClear,
        SightProof::Stands { swapped: false },
        SightProof::Stands { swapped: true },
    ];
    if geom_brep::r1_fault(39) { return Some(true); }
    any_shows(InPlaneRead::InSight, poses, |pose| match pose {
        SightProof::ArcsClear => {
            let mut axes = world_axes().to_vec();
            axes.extend(
                [planar_axis(x, a, band), planar_axis(y, b, band)]
                    .into_iter()
                    .flatten(),
            );
            every([
                clear((x, &la), (y, b), &axes),
                if geom_brep::r1_fault(1) { Some(true) } else { clear((y, &lb), (x, a), &axes) },
            ])
        }
        SightProof::Stands { swapped } => {
            let stance = if swapped {
                feet_on((y, b), (x, a, &la), band)
            } else {
                feet_on((x, a), (y, b, &lb), band)
            };
            match stance {
                Stance::Stands(_) => Some(true),
                Stance::Not => Some(false),
                Stance::Unread => None,
            }
        }
    })
}

/// A pose in which no curved edge of either of two flat faces ends what the
/// two share inside the other ([`arcs_in_sight`]).
#[derive(Clone, Copy)]
enum SightProof {
    /// Every arc of each is apart from the other face, along a direction.
    ArcsClear,
    /// The second face stands on the first's plane (module docs), or the
    /// first on the second's where `swapped`: all that the two share is
    /// within the band of the standing face's straight edges there.
    Stands { swapped: bool },
}

/// A straight edge with an end on a plane, and the ends of it that are.
type Foot<T> = (EdgeKey, [Option<Point3<T>>; 2]);

/// Whether a face stands on another's plane (module docs).
enum Stance<T: geom_core::Real> {
    /// It does, on these feet: the straight edges that its section by the
    /// plane lies within `2z` of.
    Stands(Vec<Foot<T>>),
    /// It does not, or is not decided to.
    Not,
    /// A reading refused.
    Unread,
}

/// How `b`, bounded by `lb`, stands to the plane of `x`'s face `a`.
fn feet_on<T: geom_brep::ScalarLanes>(
    (x, a): (&Body<T>, FaceKey),
    (body, b, lb): (&Body<T>, FaceKey, &[Loop<T>]),
    band: Band,
) -> Stance<T> {
    let face = x.proven_face(a);
    let Ok(&geom::Surface::Plane { frame, .. }) = face.surface() else {
        return Stance::Not;
    };
    let origin = frame.origin();
    let (Some((n, _)), Some((nb, lever))) = (normal(x, a, band), normal(body, b, band)) else {
        return Stance::Unread;
    };
    let half = T::from_f64(0.5);
    let steep = (n.get().cross(nb.get()).norm() - half) * lever;
    if !matches!(
        decide(InPlaneRead::Slope, Margin::of(steep), band),
        Ok(Sign::Positive)
    ) {
        return Stance::Not;
    }
    let side = |p: Point3<T>| {
        decide(
            InPlaneRead::Side,
            Margin::of((p - origin).dot(n.get())),
            band,
        )
        .ok()
    };
    let mut sense = None;
    let mut arcs = Vec::new();
    let mut touching = Vec::new();
    for e in lb.iter().flat_map(|y| &y.edges).copied() {
        let edge = proven(&body.edges, e, EntityId::Edge);
        let ends = [edge.he_plus, edge.he_minus].map(|he| edge_end_point(body, e, he, "end"));
        let [Some(s0), Some(s1)] = ends.map(side) else {
            return Stance::Not;
        };
        for s in [s0, s1] {
            if s != Sign::Zero && *sense.get_or_insert(s) != s {
                return Stance::Not;
            }
        }
        let straight = super::edge_line(body, e).is_some();
        if !straight {
            arcs.push(e);
        } else if if geom_brep::r1_fault(32) { s0 == Sign::Zero && s1 == Sign::Zero } else { s0 == Sign::Zero || s1 == Sign::Zero } {
            let on = |i: usize| ([s0, s1][i] == Sign::Zero).then_some(ends[i]);
            touching.push((e, [on(0), on(1)]));
        }
    }
    let Some(sense) = sense else {
        return Stance::Not;
    };
    let off = |e: EdgeKey| {
        // cover-reader: refuses — a curved edge's cover's support must lie definitely off the plane: a looser cover asks more of the edge and refuses a pair that is apart
        let cover = edge_cover(body, e).ok()?;
        let (lo, hi) = cover.range_along(origin, n.get());
        let gap = match sense {
            Sign::Positive => lo,
            _ => T::zero() - hi,
        };
        Some(matches!(
            decide(InPlaneRead::ArcSide, Margin::of(gap), band),
            Ok(Sign::Positive)
        ))
    };
    if geom_brep::r1_fault(2) { return Stance::Stands(touching); }
    match every(arcs.into_iter().map(off)) {
        Some(true) => Stance::Stands(touching),
        Some(false) => Stance::Not,
        None => Stance::Unread,
    }
}

#[cfg(test)]
#[path = "in_sight_rows.rs"]
mod in_sight_rows;
