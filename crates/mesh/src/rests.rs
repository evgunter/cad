//! **A vertex that rests on a straight edge is a point of its chords**
//! (`crates/mesh/README.md` `[mesh.ties]`, the edges of one tie are chorded
//! alike).
//!
//! Where a body touches itself with a corner on the inside of an edge, a
//! vertex–edge record of the finished body says so. A face can hold both: its
//! outline runs along the edge and comes back to the corner, a slit of no
//! width. A chord that ran past the corner would put it on the chord but for
//! rounding, and which side it fell on would decide whether the face can be
//! triangulated. So the edge takes a chord point there, at the vertex's own
//! position to the bit, and the slit's two sides are one line of the chart.
//! The point is the edge's own mesh id, as every chord point is, and both
//! faces beside the edge read it off the one chain.
//!
//! **Which vertices those are is read off the records**, never off positions.
//! A body with none keeps every chain as it was scheduled.
//!
//! **Straight edges alone.** *Not yet*: a curved edge, whose chord takes a
//! point at the foot of a corner that stands in its lens (`crate::lens`), a
//! rounding off the corner, and on a rim moves the run's division with it.

use std::collections::BTreeMap;

use geom::Curve3;
use topo::{AtRestBody, EdgeKey};

use crate::chords::Chains;
use crate::types::TessellateError;

/// **Lays every recorded corner on the chains of the straight edges it rests
/// on** (module docs). The records are read edge by edge and along each edge,
/// so their order does not show.
///
/// # Errors
///
/// [`TessellateError::MissingEntity`] where a record names a cell that the
/// body does not hold.
pub(crate) fn lay(body: &AtRestBody<f64>, chains: &mut Chains<'_>) -> Result<(), TessellateError> {
    let missing = |what| TessellateError::MissingEntity { what };
    let mut on: BTreeMap<EdgeKey, Vec<_>> = BTreeMap::new();
    for (vk, ek) in topo::FinishedBody::records(body).vertex_edge() {
        let vertex = body
            .get_vertex(vk)
            .ok_or(missing("a vertex a record rests on an edge"))?;
        let at = body
            .get_point(vertex.point)
            .ok_or(missing("the point of a vertex on an edge"))?;
        on.entry(ek).or_default().push(*at);
    }
    for (ek, points) in on {
        let curve = crate::boundary::edge_curve(body, ek)?;
        if !matches!(curve.carrier(), Curve3::Line(_)) {
            continue;
        }
        chains
            .get_mut(&ek)
            .ok_or(missing("edge chords"))?
            .rest(points);
    }
    Ok(())
}
