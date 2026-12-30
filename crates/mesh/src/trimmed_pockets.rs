//! **One side of the mesh is one side of the chart** (`super`, "A vertex
//! at two chart places").
//!
//! The triangulation runs where a vertex can stand at several places: a
//! collapsed side is a row of copies of its one vertex, and a vertex of a
//! seam is on both ends of the chart. Nothing there keeps a point `x` from
//! being joined to two of them, and the mesh holds the two chart sides as
//! one side, of four triangles where an edge has two.
//!
//! - **At a singular vertex the two sides enclose a pocket**
//!   ([`TrimmedFace::without_pockets`]): the chart triangle on the two
//!   copies and `x`. In space it is the segment from the vertex to `x`, and
//!   what stands in it is a sheet that leaves that segment and comes back
//!   to it. Where the certificate holds the chart triangle within δ the
//!   segment stands for it, as it does for a triangle the triangulation
//!   itself lays on two copies ([`super::SidePoints`]), and nothing in it
//!   is kept.
//! - **Anywhere else, and in a pocket the certificate does not hold**, each
//!   such side takes a point at its middle ([`doubled`]), as a triangle
//!   read over δ does and in the same rounds.
//!
//! A face that still holds one when the rounds end refuses
//! [`TessellateError::Triangulation`](crate::types::TessellateError::Triangulation),
//! so no accepted patch does.

use std::collections::{BTreeMap, HashSet};

use spade::Triangulation;
use spade::handles::FixedVertexHandle;

use super::{Cdt, Slot, TrimmedFace};
use crate::cert::{Verdict, verdict};
use crate::chart_table::ChartRow;
use crate::region::edge_key;
use crate::tessellate::PatchVertex;

/// One triangle's use of a side with an end at two chart places: the
/// side's ends, the lesser first, and the point that would divide it,
/// `None` where the side is not the face's to divide.
pub(super) type SideUse = ([PatchVertex; 2], Option<(f64, f64)>);

/// A side between `a` and `b` as [`SideUse`] names it.
pub(super) fn side(a: PatchVertex, b: PatchVertex) -> [PatchVertex; 2] {
    [a.min(b), a.max(b)]
}

/// **The sides that more than two triangles use**, each by the points that
/// would divide it, in the sides' order and then the triangles'.
pub(super) fn doubled(mut uses: Vec<SideUse>) -> Vec<Vec<(f64, f64)>> {
    uses.sort_by_key(|&(side, _)| side);
    uses.chunk_by(|a, b| a.0 == b.0)
        .filter(|of_side| of_side.len() > 2)
        .map(|of_side| of_side.iter().filter_map(|&(_, at)| at).collect())
        .collect()
}

/// **A triangle that three points in a row of one loop make, the first a
/// singular vertex**: `P`, `near` and `far`, on another copy of `P` than
/// the loop has beside `near`.
///
/// In space it lies along the edge the three are on, so where the edge
/// runs straight away from the collapsed side in the chart (a meridian)
/// the triangle stands edge-on to the surface. The face across the edge
/// can lay the same three points, and the join cannot part the two: the
/// middle of the side from `P` to `far` is `near`, or beside it
/// ([`crate::join::split`]). So that side takes its middle in the chart,
/// which is off the edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Ear {
    pole: PatchVertex,
    near: FixedVertexHandle,
    far: FixedVertexHandle,
}

impl Ear {
    /// The ear a triangle would be with its side `k` the one from the
    /// singular vertex to `far`, whichever way that side runs.
    pub(super) fn of(ids: [PatchVertex; 3], at: [FixedVertexHandle; 3], k: usize) -> [Self; 2] {
        let (a, b, near) = (k, (k + 1) % 3, at[(k + 2) % 3]);
        [(a, b), (b, a)].map(|(pole, far)| Self {
            pole: ids[pole],
            near,
            far: at[far],
        })
    }
}

impl TrimmedFace<'_> {
    /// Every [`Ear`] the polygon could be cut at, on a spline face
    /// triangulated in its chart: an analytic face reads its triangles for
    /// folds, and a development holds the vertex at one place.
    pub(super) fn ears(&self, at: &Cdt) -> HashSet<Ear> {
        let points = &self.polygon.points;
        if !matches!(self.row, ChartRow::Spline { apex: None, .. }) {
            return HashSet::new();
        }
        (0..points.len())
            .filter(|&i| self.singular.contains(&points[i].2))
            .flat_map(|i| {
                let (j, h) = (self.polygon.next(i), self.polygon.prev(i));
                [(i, j, self.polygon.next(j)), (i, h, self.polygon.prev(h))]
            })
            .filter(|&(i, near, far)| points[near].2 != points[i].2 && points[far].2 != points[i].2)
            .map(|(i, near, far)| Ear {
                pole: PatchVertex::Shared(points[i].2),
                near: at.handles[near],
                far: at.handles[far],
            })
            .collect()
    }

    /// **`inside` without the triangles of every pocket the certificate
    /// holds.** A pocket is the chart triangle on two copies of a singular
    /// vertex, consecutive among those that `x` is joined to, and `x`,
    /// where the triangulation laid something in it.
    ///
    /// **Why the segment stands for it.** The spline certificate bounds how
    /// far the surface over a chart triangle is from the flat triangle on
    /// its corners, point for point
    /// ([`crate::nurbs_cert::NurbsCellGrid::cert`]). With two corners on
    /// one vertex that flat triangle is the segment, a side of the
    /// triangles either side of the pocket: so every point of the surface
    /// there is within δ of the mesh. An analytic arm's certificate says
    /// how far a triangle is from its surface and nothing of the surface
    /// over it, so no pocket is read there.
    ///
    /// **A pocket holds the mesher's points alone.** One with a point of
    /// another edge in it is left: a ring inside it is the face's boundary.
    pub(super) fn without_pockets(&self, at: &Cdt, inside: &[bool]) -> Vec<bool> {
        let mut kept = inside.to_vec();
        let ChartRow::Spline { grid, apex: None } = *self.row else {
            return kept;
        };
        for copies in self.singular_stretches(at) {
            // Each vertex joined to a copy, with the copies it is joined to
            // in walk order.
            let mut joined: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for (k, &copy) in copies.iter().enumerate() {
                for e in at.cdt.vertex(copy).out_edges() {
                    let is_inside = |f: Option<usize>| f.is_some_and(|f| inside[f]);
                    let of = [e, e.rev()].map(|e| e.face().as_inner().map(|f| f.fix().index()));
                    if of.into_iter().any(is_inside) {
                        joined.entry(e.to().fix().index()).or_default().push(k);
                    }
                }
            }
            for copy in &copies {
                joined.remove(&copy.index());
            }
            for (x, to) in joined {
                for w in to.windows(2) {
                    let ends = [copies[w[0]], copies[w[1]]];
                    let Some(faces) = pocket(at, inside, &copies, (w[0], w[1]), x) else {
                        continue;
                    };
                    let uv = [ends[0].index(), ends[1].index(), x].map(|h| {
                        let (u, v, _) = at.meta[h];
                        [u, v]
                    });
                    if verdict(grid.cert(uv), self.tol.delta) == Verdict::Certified {
                        for f in faces {
                            kept[f] = false;
                        }
                    }
                }
            }
        }
        kept
    }

    /// The polygon's runs of copies of one singular vertex: each the CDT
    /// vertices of consecutive points of one loop that are that vertex, in
    /// walk order, two or more. The walk goes straight from one to the
    /// next along a collapsed side ([`super::SidePoints`]).
    fn singular_stretches(&self, at: &Cdt) -> Vec<Vec<FixedVertexHandle>> {
        let points = &self.polygon.points;
        let mut out = Vec::new();
        for i in 0..points.len() {
            let id = points[i].2;
            if !self.singular.contains(&id) || points[self.polygon.prev(i)].2 == id {
                continue;
            }
            let mut copies = vec![at.handles[i]];
            let mut j = self.polygon.next(i);
            while points[j].2 == id {
                copies.push(at.handles[j]);
                j = self.polygon.next(j);
            }
            copies.dedup();
            if copies.len() > 1 {
                out.push(copies);
            }
        }
        out
    }
}

/// The triangles between the sides from `x` to the copies `from` and `to`
/// of `copies`, `None` where they are the one triangle on all three, or
/// where a point that is neither the mesher's nor one of the copies stands
/// among them.
///
/// They are what is reached from the collapsed side between the two copies
/// without crossing either side from `x` or a side of the polygon.
fn pocket(
    at: &Cdt,
    inside: &[bool],
    copies: &[FixedVertexHandle],
    (from, to): (usize, usize),
    x: usize,
) -> Option<Vec<usize>> {
    let along = at
        .cdt
        .get_edge_from_neighbors(copies[from], copies[from + 1])?;
    let first = [along, along.rev()]
        .into_iter()
        .filter_map(|e| e.face().as_inner())
        .find(|f| inside[f.fix().index()])?;
    if first.vertices().iter().any(|v| v.fix().index() == x) {
        return None;
    }
    let key = |copy: usize| {
        let c = copies[copy].index();
        (c.min(x), c.max(x))
    };
    let walls = [key(from), key(to)];
    let mut seen: HashSet<usize> = HashSet::from([first.fix().index()]);
    let mut queue = vec![first];
    while let Some(f) = queue.pop() {
        for v in f.vertices() {
            let h = v.fix();
            if h.index() != x
                && !copies.contains(&h)
                && matches!(at.meta[h.index()].2, Slot::Boundary(_))
            {
                return None;
            }
        }
        for e in f.adjacent_edges() {
            if e.is_constraint_edge() || walls.contains(&edge_key(e)) {
                continue;
            }
            if let Some(g) = e.rev().face().as_inner()
                && seen.insert(g.fix().index())
            {
                queue.push(g);
            }
        }
    }
    Some(seen.into_iter().collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **A side of two triangles is none, one of three or four is**, each
    /// given the points of its free uses, whatever order the uses come in.
    #[test]
    fn a_side_of_more_than_two_triangles_is_doubled() {
        let [p, x, y] = [
            PatchVertex::Shared(0),
            PatchVertex::Local(0),
            PatchVertex::Shared(7),
        ];
        assert_eq!(side(x, p), side(p, x));
        let (a, b) = (Some((0.25, 0.5)), Some((0.75, 0.5)));
        let two = vec![(side(p, x), a), (side(p, y), b), (side(x, p), a)];
        assert!(doubled(two.clone()).is_empty());
        let mut four = two.clone();
        four.extend([(side(p, x), b), (side(p, x), b)]);
        assert_eq!(doubled(four), [[a, a, b, b].map(Option::unwrap).to_vec()]);
        // Three, one of them the boundary's own: nothing divides that one.
        let mut three = two;
        three.extend([(side(p, y), None), (side(p, y), b)]);
        assert_eq!(doubled(three), [vec![(0.75, 0.5); 2]]);
    }
}
