//! **Which CDT faces a face's loops bound**: the even-odd reading the
//! planar and chart lanes classify their triangles by, and the two
//! refusals it implies: for loops that bound nothing, and for loops
//! whose fill puts the face on the wrong side of one of them.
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

use crate::types::TessellateError;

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

/// Each realised boundary edge's crossing count, keyed by
/// [`edge_key`]: the even-odd input to [`classify_faces`] (#116).
pub(crate) type Crossings = HashMap<(usize, usize), u32>;

/// **The boundary as the triangulation realised it**: each side's
/// crossing count, and every traversal of a side with the direction
/// its loop runs it, from vertex to vertex.
#[derive(Default)]
pub(crate) struct Sides {
    pub(crate) crossings: Crossings,
    traversed: Vec<(FixedVertexHandle, FixedVertexHandle)>,
}

impl Sides {
    /// Records the loop segment from `a` to `b` as the constraint
    /// edges `realised` that join them. Those form a path from `a` to
    /// `b`, in no stated order and each in no stated direction, so the
    /// walk orders them from `a`: the direction is read off the path,
    /// never off a coordinate.
    ///
    /// # Errors
    ///
    /// [`TessellateError::Triangulation`] where the edges are not such
    /// a path.
    pub(crate) fn traverse(
        &mut self,
        face: FaceKey,
        cdt: &ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
        (a, b): (FixedVertexHandle, FixedVertexHandle),
        realised: &[FixedDirectedEdgeHandle],
    ) -> Result<(), TessellateError> {
        let mut left: Vec<(FixedVertexHandle, FixedVertexHandle)> = realised
            .iter()
            .map(|&e| {
                let e = cdt.directed_edge(e);
                (e.from().fix(), e.to().fix())
            })
            .collect();
        let mut at = a;
        while !left.is_empty() {
            let k = left
                .iter()
                .position(|&(p, q)| p == at || q == at)
                .ok_or(TessellateError::Triangulation { face })?;
            let (p, q) = left.swap_remove(k);
            let next = if p == at { q } else { p };
            *self.crossings.entry(side_key(at, next)).or_insert(0) += 1;
            self.traversed.push((at, next));
            at = next;
        }
        if at != b {
            return Err(TessellateError::Triangulation { face });
        }
        Ok(())
    }
}

/// **Whether a face's loops bound a region of its chart**, read off the
/// parities [`classify_faces`] takes: that reading toggles only across a
/// side traversed an odd number of times, so with none it marks no face
/// inside, and the loops bound no region. The one home of that fact,
/// for every lane that classifies by [`Crossings`].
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

/// **Whether the fill [`classify_faces`] read bounds the face.** A face
/// lies on one hand of each of its loops, the same hand of every loop,
/// and the chart keeps or reverses that hand everywhere at once. So
/// every side traversed exactly once has the fill's inside on one hand
/// of its traversal, the same for all of them. Chorded loops need not
/// nest as the loops do: a ring whose polygon lies outside its outer
/// loop's (a small hole in the lens between a rim's arc and its chord),
/// or inside another ring's, is filled, and its sides then have the
/// inside on the other hand. A side traversed more than once (a slit's,
/// a seam's, two loops' coincident sides) has no single direction and
/// is not read; nor is the hand checked against the lane's own
/// orientation read, which decides only how the kept triangles wind.
///
/// A lane reads this last, where it would otherwise accept the face, so
/// that every refusal it makes of the same triangulation keeps its own
/// words: a crossed pinch's lobes, for one, also have the inside on
/// both hands.
///
/// # Errors
///
/// [`TessellateError::ChordedLoopsDoNotBoundFace`] where two sides
/// traversed once have the inside on different hands, or one has it on
/// neither or both.
pub(crate) fn require_fill_bounds_face(
    face: FaceKey,
    cdt: &ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
    sides: &Sides,
    inside: &[bool],
) -> Result<(), TessellateError> {
    let crossings = &sides.crossings;
    let refuse = TessellateError::ChordedLoopsDoNotBoundFace { face };
    let kept = |f: spade::handles::FaceHandle<'_, _, _, _, _, _>| {
        f.as_inner().is_some_and(|f| inside[f.fix().index()])
    };
    let mut hand = None;
    for &(p, q) in &sides.traversed {
        if crossings.get(&side_key(p, q)) != Some(&1) {
            continue;
        }
        let e = cdt
            .get_edge_from_neighbors(p, q)
            .ok_or(TessellateError::Triangulation { face })?;
        let (on_left, on_right) = (kept(e.face()), kept(e.rev().face()));
        if on_left == on_right || *hand.get_or_insert(on_left) != on_left {
            return Err(refuse);
        }
    }
    Ok(())
}
