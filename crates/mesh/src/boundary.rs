//! A face's boundary as the lanes and the memo read it, and the side
//! key the censuses share:
//!
//! * [`loop_edges`] and [`loop_half_edges`]: each loop's traversals in
//!   `next` order, with or without the half-edge (the one cycle walk);
//! * [`edge_curve`]: an edge's certified curve, every miss typed;
//! * [`edge_key`] and [`sides`]: the order-free key of a triangle side,
//!   and a triangle's three, which every census of sides reads;
//! * [`by_side`]: entries keyed by side, grouped for a census of every
//!   shared side;
//! * [`overused_identified_edge_in`]: the fan census about an
//!   identified vertex, which finds an edge one patch uses three or more
//!   times (the chart lane runs it on each emitted patch whose polygon
//!   repeats an id).

use std::collections::HashMap;

use topo::{Body, EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey};

use crate::types::TessellateError;

/// The loop's half-edge traversal list `(edge, forward)` in `next`
/// order.
pub(crate) fn loop_edges(
    body: &Body<f64>,
    lk: LoopKey,
    face: FaceKey,
) -> Result<Vec<(EdgeKey, bool)>, TessellateError> {
    Ok(loop_half_edges(body, lk, face)?
        .into_iter()
        .map(|(_, ek, forward)| (ek, forward))
        .collect())
}

/// [`loop_edges`] with each traversal's half-edge beside its edge —
/// the form a reader of per-half-edge data (a stored pcurve) walks.
/// The one cycle walk both are; `loop_edges` is its projection.
pub(crate) fn loop_half_edges(
    body: &Body<f64>,
    lk: LoopKey,
    face: FaceKey,
) -> Result<Vec<(HalfEdgeKey, EdgeKey, bool)>, TessellateError> {
    let lp = body
        .get_loop(lk)
        .ok_or(TessellateError::MissingEntity { what: "loop" })?;
    let LoopBoundary::Cycle { first } = lp.boundary else {
        unreachable!(
            "face {face:?} of a finished body has an empty loop, which tier 2 refuses at rest"
        );
    };
    let cycle = body
        .loop_cycle(first)
        .ok_or(TessellateError::MissingEntity { what: "loop cycle" })?;
    let mut out = Vec::with_capacity(cycle.len());
    for hek in cycle {
        let he = body
            .get_half_edge(hek)
            .ok_or(TessellateError::MissingEntity { what: "half-edge" })?;
        let edge = body
            .get_edge(he.edge)
            .ok_or(TessellateError::MissingEntity { what: "edge" })?;
        out.push((hek, he.edge, edge.he_plus == hek));
    }
    Ok(out)
}

/// The points of the face's vertices, loop by loop, each at every
/// traversal that starts at it.
pub(crate) fn face_vertex_points(
    body: &Body<f64>,
    face: FaceKey,
) -> Result<Vec<geom_core::Point3<f64>>, TessellateError> {
    let f = body
        .get_face(face)
        .ok_or(TessellateError::MissingEntity { what: "face" })?;
    let mut out = Vec::new();
    for &lk in core::iter::once(&f.outer).chain(&f.rings) {
        for (hek, ..) in loop_half_edges(body, lk, face)? {
            let at = body
                .get_half_edge(hek)
                .and_then(|he| topo::readback::vertex_point(body, he.start).ok());
            out.push(at.ok_or(TessellateError::MissingEntity { what: "vertex" })?);
        }
    }
    Ok(out)
}

/// The undirected key of the edge `(a, b)`: endpoints ascending.
///
/// One home for the spelling every edge census in this crate uses —
/// the two in [`mod@crate::tessellate`], the pole/seam one in
/// [`crate::trimmed`], `planar`'s crossing
/// bookkeeping and [`crate::validate::check_mesh`]'s manifoldness
/// census. `check_mesh` and the cross-face census where the patches
/// join (`tessellate::joined`, and `join::census`'s trigger) ask one
/// question of each edge they count, read from
/// [`crate::validate::EdgeUses`]; the others ask different ones (which
/// edges to count at all, what count is legal, whether winding is
/// tracked), and folding them together would state a shared conclusion
/// they do not share. What they all share is this key.
pub(crate) const fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// A triangle's three sides as it traverses them, in its winding: the
/// one spelling of "the sides of a triangle", for a census that reads
/// direction.
pub(crate) const fn directed_sides(t: [u32; 3]) -> [(u32, u32); 3] {
    [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
}

/// A triangle's three sides, each as its [`edge_key`]: [`directed_sides`]
/// for a census that does not read direction.
pub(crate) const fn sides(t: [u32; 3]) -> [(u32, u32); 3] {
    let [x, y, z] = directed_sides(t);
    [edge_key(x.0, x.1), edge_key(y.0, y.1), edge_key(z.0, z.1)]
}

/// **`entries` in side order**, each side's own together and ascending
/// among themselves: what a census of every shared side walks as runs.
///
/// Placed by the side's lesser end through a table over the ids, then
/// sorted within each end's few, so the cost is the entries' and the
/// greatest lesser end's. For sides between two shared ids of the whole
/// body, which are dense from 0; one face's are not, and would pay for
/// every other face's ids.
pub(crate) fn by_side<T: Copy + Ord>(entries: Vec<((u32, u32), T)>) -> Vec<((u32, u32), T)> {
    let ids = entries.iter().map(|&((a, _), _)| a as usize + 1).max();
    // Each id's entries: first how many, then where the next one goes.
    let mut at = vec![0usize; ids.unwrap_or(0)];
    for &((a, _), _) in &entries {
        at[a as usize] += 1;
    }
    let mut below = 0;
    for next in &mut at {
        below += core::mem::replace(next, below);
    }
    let mut out = entries.clone();
    for entry in entries {
        let next = &mut at[entry.0.0 as usize];
        out[*next] = entry;
        *next += 1;
    }
    // Each id's place is now its run's end.
    let mut from = 0;
    for to in at {
        out[from..to].sort_unstable();
        from = to;
    }
    out
}

/// The edge incident to an IDENTIFIED vertex that this patch uses more
/// than twice, if any — the emitted form of #678's class, re-derived
/// over the emission rather than argued from the grid, for whichever
/// lane hands it a patch.
///
/// A fan edge around an identified vertex is interior to the patch and
/// used twice, or on the patch boundary and used once with the
/// neighbouring face supplying the other use. THREE or more uses in
/// ONE patch means the collapse left something other than a fan, which
/// is the non-manifold state; four is #678's own signature, and the
/// threshold is at three because three is already the state
/// (`tests::three_uses_of_an_identified_edge_is_the_defect`).
///
/// An empty `identified` set means there is nothing to re-derive and
/// the scan does not run at all: a face whose polygon repeats no id pays
/// one branch.
#[cfg(debug_assertions)]
pub(crate) fn overused_identified_edge_in(
    identified: &std::collections::HashSet<u32>,
    triangles: &[[u32; 3]],
) -> Option<((u32, u32), usize)> {
    if identified.is_empty() {
        return None;
    }
    let mut uses: HashMap<(u32, u32), usize> = HashMap::new();
    for &t in triangles {
        for (a, b) in sides(t) {
            if identified.contains(&a) || identified.contains(&b) {
                *uses.entry((a, b)).or_insert(0) += 1;
            }
        }
    }
    uses.into_iter().filter(|&(_, n)| n > 2).min()
}

/// **Edge `ek`'s certified curve, every miss typed**: the one mesh read
/// of an edge's curve. [`crate::tessellate()`] takes a body it does not
/// re-validate and refuses a dangling key typed, so the curve is read
/// raw through [`Body::get_curve_geom`] rather than through
/// [`topo::EdgeView`], whose curve link panics:
/// [`TessellateError::MissingEntity`] for a stale edge (`"edge"`) or a
/// curve key it names that does not resolve (`"edge curve"`). A finished
/// body holds no null scaffolding (tier 2 refuses it at rest).
pub(crate) fn edge_curve(
    body: &Body<f64>,
    ek: EdgeKey,
) -> Result<&geom_brep::EdgeCurve<f64>, TessellateError> {
    let edge = body
        .get_edge(ek)
        .ok_or(TessellateError::MissingEntity { what: "edge" })?;
    body.get_curve_geom(edge.curve)
        .ok_or(TessellateError::MissingEntity { what: "edge curve" })?
        .certified()
        .map_or_else(
            || unreachable!("a finished body's edge {ek:?} is null scaffolding"),
            Ok,
        )
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use std::collections::HashSet;

    use super::overused_identified_edge_in;

    /// **Three uses of an identified edge in one patch is the defect, two
    /// are a fan.** Vertex 0 identified: the side `0–1` used by two
    /// triangles is the fan's interior; a third triangle on it is the
    /// non-manifold state, named with its count; a side between two
    /// vertices neither identified is not this census's, however used.
    #[test]
    fn three_uses_of_an_identified_edge_is_the_defect() {
        let identified: HashSet<u32> = [0].into_iter().collect();
        let fan = [[0, 1, 2], [1, 0, 3]];
        assert_eq!(overused_identified_edge_in(&identified, &fan), None);
        let three = [[0, 1, 2], [1, 0, 3], [0, 1, 4]];
        assert_eq!(
            overused_identified_edge_in(&identified, &three),
            Some(((0, 1), 3))
        );
        let elsewhere = [[5, 6, 2], [6, 5, 3], [5, 6, 4]];
        assert_eq!(overused_identified_edge_in(&identified, &elsewhere), None);
        assert_eq!(overused_identified_edge_in(&HashSet::new(), &three), None);
    }
}

#[cfg(test)]
mod side_order {
    /// **Placed by the lesser end, entries stand as a whole sort leaves
    /// them**: a hub's many, ids with none between, one entry repeated,
    /// and no entry at all.
    #[test]
    fn entries_by_side_stand_as_a_whole_sort_leaves_them() {
        let mut entries: Vec<((u32, u32), i64)> = (0..40).map(|i| ((3, 50 - i), 1)).collect();
        entries.extend([((9, 10), 1), ((0, 7), -1), ((9, 10), -1), ((0, 7), -1)]);
        let mut sorted = entries.clone();
        sorted.sort_unstable();
        assert_eq!(super::by_side(entries), sorted);
        assert_eq!(super::by_side::<i64>(Vec::new()), Vec::new());
    }
}
