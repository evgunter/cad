//! **A pinch's cones fuse on a side whose section pairs their germs.**
//!
//! The reduction reads each ON vertex alone ([`super::insert`]), so each
//! section corner it closes pairs two germs of one vertex. A pinch is
//! several vertices on one point key, one per cone (`zip`'s module
//! docs), and the plane can pass between the cones: a side's material
//! then joins them there, and each of the section's corners at the point
//! runs from a germ of one cone to a germ of another. Closed per cone,
//! each copy's corner is the complement of its own cone's gap and holds
//! the other's sides, a crossed corner (tier 3, check 9).
//!
//! On each side, after the join and before the side's merges and joins,
//! every section face that passes a point at corners of two vertices is
//! read through check 9's own reading
//! ([`crate::validate::point_corners`], the wedge about
//! [`crate::validate::corner_normal`]), over all of its loops there.
//! Where corner `i` holds another
//! side of the face at the point, and the wedge from `i`'s leaving side
//! round to the arriving side of corner `j`, at another vertex, holds
//! none, the two vertices fuse by a zero-length joint across the face
//! from `i` to `j` ([`crate::fuse::fuse`]). The joint swaps the two
//! corners' arriving sides, so `i` then runs to `j`'s and `j` to `i`'s.
//! Each fusion
//! leaves one vertex fewer at the point, so the reading ends.
//!
//! **What the joint does to the face is which of the gaps between the
//! cones it joins**, since each corner goes round one gap and the joint
//! makes the two one:
//!
//! - *One loop goes round both.* The joint divides the face, and the face
//!   it makes is a section face of the side, with the holes of the divided
//!   face that lie in it. Of the outline, the two pieces are two outlines.
//!   Of a hole's rim, they are the hole and the island in it, and the face
//!   made is the island ([`Joint::dividing_off_the_island`]).
//! - *Two loops do*: a hole touches its outline at the point, or another
//!   hole. The joint makes them one loop, which passes the point twice, and
//!   the face is one still.
//!
//! A corner fused this way is the one corner its leaving side has in
//! the section (the wedge to the next arriving side round the point,
//! holding nothing), so the corners a point ends with, and the vertices
//! they gather, do not depend on the order the fusions run in. Which of
//! two fused keys survives does: the one standing for the smaller
//! operand vertex (`SplitNaming::vertex_copies`' root). Nothing reads that key alone: each fusion is a row of
//! [`SplitNaming::vertex_fusions`], and the split's lineage reads a
//! dead vertex as the vertex that survives it, so a record or a name
//! citing either cone lands on the one vertex.

use std::collections::BTreeMap;

use geom_core::{Band, Decide, Tol};

use super::SplitError;
use super::finish::{FinishDesync, SplitFinishError, SplitNaming};
use crate::PlaneSide;
use crate::body::Body;
use crate::chord_join::ChordJoiner;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
use crate::fuse::{Joint, fuse};
use crate::geometry::PointKey;
use crate::live::{FaceView, proven};
use crate::unresolved::Unresolved;
use crate::validate::{
    CornerSide, PointCorner, WedgeNames, WedgeSide, corner_normal, point_corners, wedge_holds_named,
};

/// The split's cone-corner names ([`wedge_holds_named`]).
const CONE_CORNER: WedgeNames<crate::rows::SplitRuleRead> = crate::rows::CONE_CORNER;

/// A fusion read: the leaving half-edges of two corners, at two
/// vertices of one point, of `face`.
struct Fusion {
    face: FaceKey,
    from: HalfEdgeKey,
    to: HalfEdgeKey,
}

/// Fuses `side`'s cones whose section corners cross (module docs).
///
/// # Errors
///
/// - [`SplitFinishError::ConeCornerEscalated`] where a reading the
///   fusion needed lands in the band;
/// - [`SplitFinishError::ConeCornerUnread`] where a corner at a point of
///   two vertices has a side with no departure read, or the face no
///   normal there;
/// - [`SplitFinishError::UnplacedHole`] where the loop that the fusion
///   divides is a hole's rim, and which of its two pieces is the island
///   does not read;
/// - [`SplitError::Join`] where a hole's place in the two pieces is not read;
/// - [`SplitFinishError::LineageRow`] or
///   [`SplitFinishError::Euler`] where the fusion refuses;
/// - [`SplitFinishError::Desync`] where a key the reading just walked no
///   longer resolves, or a lineage list refuses a row.
pub(super) fn fuse_section_cones<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    side: PlaneSide,
    naming: &mut SplitNaming,
    tol: Tol,
) -> Result<(), SplitError> {
    let band = Band::linear(tol).map_err(SplitFinishError::Band)?;
    while let Some(Fusion { face, from, to }) = next_fusion(body, side, naming, band)? {
        let start = |he| body.get_half_edge(he).map(|h| h.start);
        let (a, b) = (
            start(from).ok_or(desync(Unresolved::Record(EntityId::HalfEdge(from))))?,
            start(to).ok_or(desync(Unresolved::Record(EntityId::HalfEdge(to))))?,
        );
        let keep = if naming.vertex_copies.root(a) <= naming.vertex_copies.root(b) {
            a
        } else {
            b
        };
        let (joint, parted) = joint_across(body, face, [from, to], a, band)?;
        let fused = fuse(body, joint, keep, desync, tol)?;
        let fusion = fused.homing(|made| {
            naming.sections.push((made, side));
            naming
                .face_fragments
                .push((made, face))
                .map_err(SplitFinishError::LineageRow)?;
            ChordJoiner::home_whole(body, (face, parted), made, band, tol)?;
            Ok::<_, SplitError>(())
        })?;
        naming
            .vertex_fusions
            .push(fusion)
            .map_err(SplitFinishError::LineageRow)?;
    }
    Ok(())
}

/// The joint across `face` between its corners at `ends`, the first at
/// `vertex`, and the loop of the first, which a joint across one loop
/// parts: a hole's rim into the hole, which keeps the loop, and the island.
fn joint_across<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    ends: [HalfEdgeKey; 2],
    vertex: VertexKey,
    band: Band,
) -> Result<(Joint, LoopKey), SplitFinishError> {
    let lost = || desync(Unresolved::Record(EntityId::Face(face)));
    let joint = Joint::between(body, ends[0], ends[1]).ok_or_else(lost)?;
    let parted = body.get_half_edge(ends[0]).ok_or_else(lost)?.parent_loop;
    if body.get_face(face).ok_or_else(lost)?.outer == parted {
        return Ok((joint, parted));
    }
    let normal = normal_at(body, face, vertex, band)?;
    let joint = joint
        .dividing_off_the_island(body, normal, band)
        .map_err(desync)?
        .ok_or(SplitFinishError::UnplacedHole(super::UnplacedHole {
            hole: face,
            beside: None,
        }))?;
    Ok((joint, parted))
}

/// The normal that the wedges of `face` at `vertex` are read about.
fn normal_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    vertex: VertexKey,
    band: Band,
) -> Result<geom_core::Vec3<T>, SplitFinishError> {
    corner_normal(body, face, vertex, band)
        .map_err(|source| SplitFinishError::ConeCornerEscalated { vertex, source })?
        .ok_or(SplitFinishError::ConeCornerUnread { vertex })
}

/// The finish's refusal for a key that does not resolve.
fn desync(unresolved: Unresolved) -> SplitFinishError {
    SplitFinishError::Desync(FinishDesync::Unresolved(unresolved))
}

/// The first fusion `side`'s section faces call for, in section order,
/// then in the order of the points.
fn next_fusion<T: Decide>(
    body: &Body<T>,
    side: PlaneSide,
    naming: &SplitNaming,
    band: Band,
) -> Result<Option<Fusion>, SplitFinishError> {
    for &(face, s) in &naming.sections {
        if s != side {
            continue;
        }
        let Some(f) = body.face(face) else {
            continue;
        };
        for corners in pinches(body, f)? {
            // question-mark: which — next_fusion names which section fuses.
            if let Some((i, j)) = fusion_at(body, face, &corners, band)? {
                return Ok(Some(Fusion {
                    face,
                    from: corners[i].1[0].0,
                    to: corners[j].1[0].0,
                }));
            }
        }
    }
    Ok(None)
}

/// The corners of `face` at each stored point that it passes at two
/// vertices or more, whichever of its loops they are on.
///
/// # Errors
///
/// [`SplitFinishError::ConeCornerUnread`] where a corner there does not read.
fn pinches<T: Decide>(
    body: &Body<T>,
    face: FaceView<'_, T>,
) -> Result<Vec<Vec<PointCorner<T>>>, SplitFinishError> {
    // A lone loop has no corner.
    let cycles: Vec<Vec<HalfEdgeKey>> = face.cycle_loops().map(|(lp, _)| lp.cycle()).collect();
    let mut at: BTreeMap<PointKey, Vec<(VertexKey, usize, usize)>> = BTreeMap::new();
    for (l, cycle) in cycles.iter().enumerate() {
        for (i, &he) in cycle.iter().enumerate() {
            let vertex = proven(&body.half_edges, he, EntityId::HalfEdge).start;
            let point = proven(&body.vertices, vertex, EntityId::Vertex).point;
            at.entry(point).or_default().push((vertex, l, i));
        }
    }
    at.into_values()
        .filter(|corners| corners.iter().any(|c| c.0 != corners[0].0))
        .map(|corners| {
            let read: Vec<PointCorner<T>> = corners
                .iter()
                .flat_map(|&(_, l, i)| point_corners(body, &cycles[l], &[i]))
                .collect();
            if read.len() < corners.len() {
                let vertex = corners[0].0;
                return Err(SplitFinishError::ConeCornerUnread { vertex });
            }
            Ok(read)
        })
        .collect()
}

/// The first `(i, j)`, corners at two vertices, where `i`'s wedge holds
/// another side and the wedge from `i`'s leaving side to `j`'s arriving
/// side holds none.
fn fusion_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    corners: &[PointCorner<T>],
    band: Band,
) -> Result<Option<(usize, usize)>, SplitFinishError> {
    let n = normal_at(body, face, corners[0].0, band)?;
    // Whether the wedge from `leaving` to `arriving` holds a side of the
    // point other than those two.
    let holds = |vertex: VertexKey,
                 leaving: &CornerSide<T>,
                 arriving: &CornerSide<T>|
     -> Result<bool, SplitFinishError> {
        let unread = || SplitFinishError::ConeCornerUnread { vertex };
        let (a, b) = (
            leaving.2.ok_or_else(unread)?,
            arriving.2.ok_or_else(unread)?,
        );
        for (_, sides) in corners {
            for d in sides {
                if d.0 == leaving.0 || d.0 == arriving.0 {
                    continue;
                }
                let dep = d.2.ok_or_else(unread)?;
                if wedge_holds_named(
                    &CONE_CORNER,
                    n,
                    WedgeSide::of(&a),
                    WedgeSide::of(&b),
                    WedgeSide::of(&dep),
                    band,
                )
                .map_err(|why| SplitFinishError::ConeCornerEscalated {
                    vertex,
                    source: why.erased(),
                })? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    };
    for (i, (vi, [leaving, arriving])) in corners.iter().enumerate() {
        if !holds(*vi, leaving, arriving)? {
            continue;
        }
        for (j, (vj, [_, other])) in corners.iter().enumerate() {
            if vj != vi && !holds(*vi, leaving, other)? {
                return Ok(Some((i, j)));
            }
        }
    }
    Ok(None)
}
