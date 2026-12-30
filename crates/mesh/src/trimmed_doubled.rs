//! **A side of the mesh has two triangles, however often the chart lays
//! it.**
//!
//! The triangulation runs where a vertex can stand at several places: a
//! collapsed side is a row of copies of its one vertex, and a vertex of a
//! seam is on both ends of the chart. Nothing there keeps a point from
//! being joined to two of them, and the mesh then holds the two chart sides
//! as one side, of four triangles. Beside a pole it takes only that the
//! lattice's first rows are closer together than its columns: a copy on
//! either side of a column sees past the column's first node to its second,
//! and two of the four triangles are the same three points, back to back.
//!
//! So each chart side of such a side ([`doubled`]) takes a point at its
//! middle, as a triangle read over δ does and in the same rounds: the
//! middles are off the column, and they are different points of the mesh.
//! So does the like side of an [`Ear`], which another face can double. A
//! face that still holds a doubled side when the rounds end refuses
//! [`TessellateError::Triangulation`](crate::types::TessellateError::Triangulation),
//! so no accepted patch does.

use std::collections::HashSet;

use spade::handles::FixedVertexHandle;

use super::{Cdt, TrimmedFace};
use crate::chart_table::ChartRow;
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
}

#[cfg(test)]
#[path = "trimmed_doubled_rows.rs"]
mod rows;
