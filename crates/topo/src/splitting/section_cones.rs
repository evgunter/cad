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
//! every section loop that passes a point at corners of two vertices is
//! read through check 9's own reading
//! ([`crate::loop_points::loop_corners`],
//! [`crate::validate::point_corners`], the wedge about
//! [`crate::validate::corner_normal`]). Where corner `i` holds another
//! side of the loop at the point, and the wedge from `i`'s leaving side
//! round to the arriving side of corner `j`, at another vertex, holds
//! none, the two vertices fuse by a zero-length chord across the face
//! from `i` to `j` ([`crate::fuse::fuse`]). The chord swaps the two
//! corners' arriving sides, so `i` then runs to `j`'s and `j` to `i`'s;
//! it divides the face, and the face it makes is a section face of the
//! side, with the holes of the divided face that lie in it. Each fusion
//! leaves one vertex fewer at the point, so the reading ends.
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

use geom_core::{Band, Decide, Tol};

use super::SplitError;
use super::finish::{FinishDesync, SplitFinishError, SplitNaming};
use crate::PlaneSide;
use crate::body::Body;
use crate::chord_join::ChordJoiner;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::fuse::{Joint, fuse};
use crate::unresolved::Unresolved;
use crate::validate::{
    CornerSide, PointCorner, WedgeNames, WedgeSide, corner_normal, point_corners, wedge_holds_named,
};

/// The split's cone-corner names ([`wedge_holds_named`]).
const CONE_CORNER: WedgeNames<crate::rows::SplitRuleRead> = crate::rows::CONE_CORNER;

/// A fusion read: the leaving half-edges of two corners, at two
/// vertices of one point, of a loop of `face`.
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
///   divides is a hole's rim. No input is known to reach it: a hole that
///   touches its outline at a pinch refuses so before, in the finish's
///   placing of the holes
///   (`work/splitdoor/a-section-whose-hole-touches-its-outline-at-a-pinch-refuses-to-split.md`);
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
        // The outline divided leaves each hole in one of its two pieces. A
        // hole's own rim divided leaves holes, and a piece that is one is no
        // face, which nothing here reads.
        let outer = body
            .get_face(face)
            .ok_or(desync(Unresolved::Record(EntityId::Face(face))))?
            .outer;
        if body.get_half_edge(from).map(|h| h.parent_loop) != Some(outer) {
            return Err(SplitFinishError::UnplacedHole(super::UnplacedHole {
                hole: face,
                beside: None,
            })
            .into());
        }
        let fused = fuse(body, Joint::Chord { he1: from, he2: to }, keep, desync, tol)?;
        let fusion = fused.homing(|made| {
            naming.sections.push((made, side));
            naming
                .face_fragments
                .push((made, face))
                .map_err(SplitFinishError::LineageRow)?;
            ChordJoiner::home_whole(body, (face, outer), made, band, tol)?;
            Ok::<_, SplitError>(())
        })?;
        naming
            .vertex_fusions
            .push(fusion)
            .map_err(SplitFinishError::LineageRow)?;
    }
    Ok(())
}

/// The finish's refusal for a key that does not resolve.
fn desync(unresolved: Unresolved) -> SplitFinishError {
    SplitFinishError::Desync(FinishDesync::Unresolved(unresolved))
}

/// The first fusion `side`'s section faces call for, in section order
/// and check 9's order.
fn next_fusion<T: geom_brep::ScalarLanes>(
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
        // A lone loop has no corner.
        for (lp, _) in f.cycle_loops() {
            let loop_corners = crate::loop_points::loop_corners(lp);
            for group in loop_corners.groups().iter().filter(|g| g.pinches()) {
                let at = group.corners();
                let corners = point_corners(body, loop_corners.cycle(), at, band);
                if corners.len() < at.len() {
                    return Err(SplitFinishError::ConeCornerUnread {
                        vertex: group.vertices()[0],
                    });
                }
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
    }
    Ok(None)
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
    let first = corners[0].0;
    let n = corner_normal(body, face, first, band)
        .map_err(|source| SplitFinishError::ConeCornerEscalated {
            vertex: first,
            source,
        })?
        .ok_or(SplitFinishError::ConeCornerUnread { vertex: first })?;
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
