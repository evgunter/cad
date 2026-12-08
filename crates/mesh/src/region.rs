//! **Which CDT faces a face's loops bound**: the even-odd reading the
//! planar and chart lanes classify their triangles by, the two
//! refusals it implies (for loops that bound nothing, and for loops
//! whose fill puts the face on the wrong side of one of them), and the
//! ring rule both lanes read before they fill.
//!
//! The reading is combinatorial: a boundary side's crossing count is how
//! often the loops' constraints realise that CDT edge, and the flood
//! fill toggles across a side of odd count. Which sides two traversals
//! share is decided upstream of it, by the triangulator merging chart
//! points that are bitwise equal (`crate::cdt`'s equality): a float
//! equality, on which the parities are then exact.

use std::collections::HashMap;

use spade::{
    ConstrainedDelaunayTriangulation, Point2 as SpadePoint, Triangulation,
    handles::{
        DirectedEdgeHandle, FixedDirectedEdgeHandle, FixedFaceHandle, FixedVertexHandle, InnerTag,
    },
};
use topo::FaceKey;

use geom_brep::PolygonOrientation;

use crate::types::TessellateError;

/// A loop's orientation in its chart, read off its shoelace sum
/// ([`crate::planar::shoelace2`], [`PolygonOrientation::of_signed_area`]):
/// `None` for a loop of no area, or of a poisoned one.
pub(crate) fn orientation_of(poly: &[[f64; 2]]) -> Option<PolygonOrientation> {
    PolygonOrientation::of_signed_area(crate::planar::shoelace2(poly))
}

/// **The ring rule**: a ring bounds its face from inside and winds the
/// other way from its outer loop (the interior-left rule,
/// `crates/topo/README.md` "Topology conventions"), on either lane and
/// wherever the ring lies. Both lanes read it before they fill, on
/// loops that have an orientation ([`orientation_of`]); a loop with
/// none is each lane's own: the chart lane carries it on as a polygon
/// with no orientation (`trimmed::trim_orientation`), the planar lane
/// meshes it (a slit's two traversals have no area).
///
/// # Errors
///
/// [`TessellateError::TrimLoopOrientation`] where `ring` winds as
/// `outer` does.
pub(crate) fn require_ring_against_outer(
    face: FaceKey,
    outer: PolygonOrientation,
    ring: PolygonOrientation,
) -> Result<(), TessellateError> {
    if ring == outer {
        return Err(TessellateError::TrimLoopOrientation { face });
    }
    Ok(())
}

/// A CDT edge's identity as an unordered pair of vertex indices.
pub(crate) fn edge_key(
    e: DirectedEdgeHandle<'_, SpadePoint<f64>, (), spade::CdtEdge<()>, ()>,
) -> (usize, usize) {
    side_key(e.from().fix(), e.to().fix())
}

/// The side from `p` to `q` as [`edge_key`] keys it.
fn side_key(p: FixedVertexHandle, q: FixedVertexHandle) -> (usize, usize) {
    let (p, q) = (p.index(), q.index());
    (p.min(q), p.max(q))
}

/// **The boundary as the triangulation realised it**: each side's
/// crossing count, keyed by [`edge_key`] (the even-odd input to
/// [`classify_faces`], #116), and every traversal of a side with the
/// direction its loop runs it, from vertex to vertex.
#[derive(Default)]
pub(crate) struct Sides {
    crossings: HashMap<(usize, usize), u32>,
    traversed: Vec<(FixedVertexHandle, FixedVertexHandle)>,
}

impl Sides {
    /// Records the loop segment from `a` to `b` as the constraint
    /// edges `realised` that join them: `try_add_constraint`'s answer,
    /// the constraint edges along the segment, which form a path from
    /// `a` to `b` in no stated order and each in no stated direction.
    /// The walk orders them from `a`, so the direction is read off the
    /// path, never off a coordinate.
    pub(crate) fn traverse(
        &mut self,
        cdt: &ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
        (a, b): (FixedVertexHandle, FixedVertexHandle),
        realised: &[FixedDirectedEdgeHandle],
    ) {
        let mut left: Vec<(FixedVertexHandle, FixedVertexHandle)> = realised
            .iter()
            .map(|&e| {
                let e = cdt.directed_edge(e);
                (e.from().fix(), e.to().fix())
            })
            .collect();
        let mut at = a;
        while !left.is_empty() {
            let Some(k) = left.iter().position(|&(p, q)| p == at || q == at) else {
                unreachable!(
                    "the constraint edges spade realised for a segment do not form a path \
                     from its start: {realised:?} from {a:?}"
                );
            };
            let (p, q) = left.swap_remove(k);
            let next = if p == at { q } else { p };
            *self.crossings.entry(side_key(at, next)).or_insert(0) += 1;
            self.traversed.push((at, next));
            at = next;
        }
        assert_eq!(
            at, b,
            "the constraint edges spade realised for a segment end off its end"
        );
    }
}

/// **Whether a face's loops bound a region of its chart**, read off the
/// parities [`classify_faces`] takes: that reading toggles only across a
/// side traversed an odd number of times, so with none it marks no face
/// inside, and the loops bound no region. The one home of that fact,
/// for every lane that classifies by [`Sides`].
///
/// Which sides two traversals share is the triangulator's: it merges
/// chart points that are bitwise equal, so two traversals through the
/// same points realise the same sides. That equality is a float input,
/// and the parities are decided exactly on what it gives. Traversals
/// whose points differ by rounding share no side, and are not this
/// refusal's.
///
/// # Errors
///
/// [`TessellateError::BoundaryBoundsNoRegion`] when no side is odd.
pub(crate) fn require_a_region(face: FaceKey, sides: &Sides) -> Result<(), TessellateError> {
    if sides.crossings.values().all(|n| n % 2 == 0) {
        return Err(TessellateError::BoundaryBoundsNoRegion { face });
    }
    Ok(())
}

/// Even-odd interior flag per CDT face, indexed by face index (0 is
/// spade's outer face, which is outside every loop).
///
/// A breadth-first walk of the face-adjacency graph from the outer face,
/// toggling the flag exactly when it steps across a boundary segment
/// traversed an odd number of times. Purely combinatorial: the result
/// depends on the triangulation's connectivity and on integer crossing
/// counts, never on a coordinate comparison.
pub(crate) fn classify_faces(
    cdt: &ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
    sides: &Sides,
) -> Vec<bool> {
    let crossings = &sides.crossings;
    let toggles = |e| crossings.get(&edge_key(e)).is_some_and(|n| n % 2 == 1);
    let mut inside = vec![false; cdt.num_all_faces()];
    let mut seen = vec![false; cdt.num_all_faces()];
    let mut queue: Vec<FixedFaceHandle<InnerTag>> = Vec::new();

    // Seed: step inwards across every convex-hull edge. The hull bounds
    // the outer face, which is outside every loop; a hull edge that is
    // itself a boundary segment toggles on the way in.
    for hull in cdt.convex_hull() {
        let e = if hull.face().is_outer() {
            hull.rev()
        } else {
            hull
        };
        let Some(f) = e.face().as_inner() else {
            continue; // both sides outer: a degenerate, edge-only CDT
        };
        let i = f.fix().index();
        if !seen[i] {
            seen[i] = true;
            inside[i] = toggles(e);
            queue.push(f.fix());
        }
    }

    let mut head = 0;
    while head < queue.len() {
        let f = queue[head];
        head += 1;
        let here = inside[f.index()];
        for e in cdt.face(f).adjacent_edges() {
            let Some(g) = e.rev().face().as_inner() else {
                continue; // the outer face, already the walk's origin
            };
            let j = g.fix().index();
            if !seen[j] {
                seen[j] = true;
                inside[j] = here ^ toggles(e);
                queue.push(g.fix());
            }
        }
    }
    inside
}

/// **Whether the fill [`classify_faces`] read bounds the face.** Its
/// premise is the body's: a face's interior lies on one hand of every
/// half-edge of its loops (the interior-left rule, `crates/topo/README.md`
/// "Topology conventions"), and a chart keeps or reverses that hand
/// everywhere at once. So in a fill that bounds the face, every side
/// traversed exactly once has the inside on the same hand of its
/// traversal. A ring whose chorded polygon lies outside the polygon it
/// is nested in (a small hole in the lens between an arc and its chord,
/// whether the outer loop's or another ring's) is filled, and its sides
/// have the inside on the other hand. A side traversed more than once
/// (a slit's, a seam's) has no single direction and is not read.
///
/// A ring wound with its outer loop breaks the premise, and the ring
/// rule refuses it before the fill ([`require_ring_against_outer`]);
/// loops wound against each other that reach this check are rings
/// nested in rings (a clockwise island in a clockwise ring), refused
/// here under the chord words.
///
/// A lane reads this where it would otherwise accept the face, after
/// every refusal of its own, which keep their words.
///
/// # Errors
///
/// [`TessellateError::ChordedLoopsDoNotBoundFace`] where two sides
/// traversed once have the inside on different hands.
pub(crate) fn require_fill_bounds_face(
    face: FaceKey,
    cdt: &ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
    sides: &Sides,
    inside: &[bool],
) -> Result<(), TessellateError> {
    let crossings = &sides.crossings;
    let kept = |f: spade::handles::FaceHandle<'_, _, _, _, _, _>| {
        f.as_inner().is_some_and(|f| inside[f.fix().index()])
    };
    let mut hand = None;
    for &(p, q) in &sides.traversed {
        // A side traversed more than once is not read; the notch row
        // (`planar::fill_rows`) is what guards this filter.
        if crossings.get(&side_key(p, q)) != Some(&1) {
            continue;
        }
        // Every traversal is a constraint edge, and nothing removes one.
        let Some(e) = cdt.get_edge_from_neighbors(p, q) else {
            unreachable!("face {face:?}: boundary side {p:?}-{q:?} is no edge of its CDT");
        };
        let on_left = kept(e.face());
        // The loops are closed, so the fill is the parity of a path's
        // crossings whatever the path, and it differs across a side of
        // odd count.
        assert_ne!(
            on_left,
            kept(e.rev().face()),
            "face {face:?}: a side of count 1"
        );
        if *hand.get_or_insert(on_left) != on_left {
            return Err(TessellateError::ChordedLoopsDoNotBoundFace { face });
        }
    }
    Ok(())
}
