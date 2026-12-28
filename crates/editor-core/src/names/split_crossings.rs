//! **Which side of the vertex a Split's half holds a crossed edge on**, by
//! the split's own records (`names/README.md`, Vertices). Nothing here reads a
//! point or a direction, so it answers alike on every carrier.
//!
//! The split that made a crossing left two pieces there, one that ends at the
//! vertex and one that starts at it, each running the operand edge's way
//! (`SplitNaming::edge_pieces`). A half holds a piece as the live edge that
//! its joins made it part of (`topo::joined_edge`). So the edge enters a half
//! at a vertex where the half holds the piece that starts there, and leaves
//! where it holds the one that ends there.
//!
//! One live edge can hold both pieces and end at two copies of the one
//! crossing, the cusps of a half pinched at a touch. Which piece is at which
//! of them is read by following the joins from the edge they kept, whose
//! direction they keep.

use std::collections::{BTreeMap, BTreeSet};

use topo::{EdgeJoin, EdgeKey, VertexKey};

use super::emit::NamingError;
use super::role::Sense;

/// The two pieces of one operand edge at one crossing of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pieces {
    /// The piece that ends at the crossing.
    ends: EdgeKey,
    /// The piece that starts there. The one that ends there too, where the
    /// crossing is at the vertex of a closed edge that no split divided.
    starts: EdgeKey,
}

/// One piece of an operand edge, with the vertices it starts and ends at: the
/// operand's own, or the crossing the split minted.
type Piece = (EdgeKey, [VertexKey; 2]);

/// One end of a live edge: the vertex, and the one it stands for.
pub(super) type End = (VertexKey, VertexKey);

/// What one half holds, by its own records.
#[derive(Default)]
pub(super) struct HalfEdges {
    /// Each live edge → its start and its end.
    pub(super) live: BTreeMap<EdgeKey, [End; 2]>,
    /// The joins the half ended with, in order, each with what its
    /// joined-away vertex stood for.
    pub(super) joins: Vec<(EdgeJoin, VertexKey)>,
}

impl HalfEdges {
    /// The live edge that holds piece `p`.
    fn holder(&self, p: EdgeKey) -> Option<EdgeKey> {
        let e = self
            .joins
            .iter()
            .fold(p, |at, (j, _)| if j.gone == at { j.kept } else { at });
        self.live.contains_key(&e).then_some(e)
    }
}

/// Every crossed edge's pieces in order, and what each half holds.
pub(super) struct SplitCrossings {
    /// Operand edge → its pieces, in order along it.
    pieces: BTreeMap<EdgeKey, Vec<Piece>>,
    halves: [HalfEdges; 2],
}

const NOT_DIVIDED: &str = "a split's crossing vertex is on an operand edge that no record of the \
                           split divides there";
const HELD_BY_NEITHER: &str = "a split's crossing vertex holds neither one piece of the edge it \
                               crosses nor both, and the other half does not hold both";
const JOINS_LEAD_ELSEWHERE: &str = "the joins of a split's edge that ends twice at one crossing \
                                    do not lead from the edge they kept to a piece that the \
                                    crossing cut";
const ONE_END_OF_BOTH: &str = "an edge of a split's half holds both pieces of the edge it crosses, \
                               and has one end alone at the crossing";

const fn refuse(what: &'static str) -> NamingError {
    NamingError::Emission { what }
}

impl SplitCrossings {
    /// The records read: the operand's edges with their ends, the crossing
    /// `splits` as `(divided edge, vertex, new edge)` in the order made, the
    /// divided edge's key staying on the piece from its start, and the two
    /// `halves`.
    pub(super) fn of(
        operand: impl IntoIterator<Item = Piece>,
        splits: impl IntoIterator<Item = (EdgeKey, VertexKey, EdgeKey)>,
        halves: [HalfEdges; 2],
    ) -> Self {
        let mut pieces: BTreeMap<EdgeKey, Vec<Piece>> =
            operand.into_iter().map(|p| (p.0, vec![p])).collect();
        let mut root_of: BTreeMap<EdgeKey, EdgeKey> = BTreeMap::new();
        for (parent, vertex, child) in splits {
            let root = *root_of.get(&parent).unwrap_or(&parent);
            let Some(line) = pieces.get_mut(&root) else {
                continue;
            };
            let Some(i) = line.iter().position(|&(k, _)| k == parent) else {
                continue;
            };
            let [start, end] = line[i].1;
            line[i].1 = [start, vertex];
            line.insert(i + 1, (child, [vertex, end]));
            root_of.insert(child, root);
        }
        Self { pieces, halves }
    }

    /// **The sense of the crossing `at` of operand edge `edge`**, which
    /// vertex `v` of half `slot` stands for:
    ///
    /// - **one** piece held at `v`: the edge enters or leaves the half there.
    ///   A crossing has one such vertex in each half, and a half pinched to
    ///   two cusps at a touch has both;
    /// - **both**: the edge touches the plane from `Inside` the half;
    /// - **none**: it touches from `Outside`, where the other half holds both,
    ///   whether or not it has a vertex there. Short of that a record is
    ///   lost, and the crossing refuses.
    ///
    /// # Errors
    ///
    /// [`NamingError::Emission`] where the records say none of these.
    pub(super) fn sense(
        &self,
        slot: usize,
        v: VertexKey,
        (edge, at): (EdgeKey, VertexKey),
    ) -> Result<Sense, NamingError> {
        let pieces = self.at(edge, at).ok_or(refuse(NOT_DIVIDED))?;
        let half = &self.halves[slot];
        let leaves = self.meets(half, v, at, pieces, Sense::Leaves)?;
        let enters = self.meets(half, v, at, pieces, Sense::Enters)?;
        let other = &self.halves[1 - slot];
        match (enters, leaves) {
            (true, false) => Ok(Sense::Enters),
            (false, true) => Ok(Sense::Leaves),
            (true, true) => Ok(Sense::Inside),
            (false, false)
                if other.holder(pieces.ends).is_some() && other.holder(pieces.starts).is_some() =>
            {
                Ok(Sense::Outside)
            }
            (false, false) => Err(refuse(HELD_BY_NEITHER)),
        }
    }

    /// The pieces of `edge` at crossing `at`: either side of the division, or
    /// the last and the first of a closed edge crossed at its own vertex.
    fn at(&self, edge: EdgeKey, at: VertexKey) -> Option<Pieces> {
        let line = self.pieces.get(&edge)?;
        if let Some(w) = line.windows(2).find(|w| w[0].1[1] == at) {
            return Some(Pieces {
                ends: w[0].0,
                starts: w[1].0,
            });
        }
        let (first, last) = (line.first()?, line.last()?);
        (first.1[0] == at && last.1[1] == at).then_some(Pieces {
            ends: last.0,
            starts: first.0,
        })
    }

    /// Whether `half` holds at `v` the piece that ends at crossing `at`
    /// (`Leaves`) or the one that starts there (`Enters`).
    fn meets(
        &self,
        half: &HalfEdges,
        v: VertexKey,
        at: VertexKey,
        pieces: Pieces,
        way: Sense,
    ) -> Result<bool, NamingError> {
        let leaves = way == Sense::Leaves;
        let piece = if leaves { pieces.ends } else { pieces.starts };
        let Some(e) = half.holder(piece) else {
            return Ok(false);
        };
        let [start, end] = half.live[&e];
        if start.0 != end.0 && start.1 == at && end.1 == at {
            let runs_its_way = self
                .runs_its_way(half, e, at, pieces)
                .ok_or(refuse(JOINS_LEAD_ELSEWHERE))?;
            let there = if leaves == runs_its_way { end } else { start };
            return Ok(there.0 == v);
        }
        let ends_here = [start, end].contains(&(v, at));
        // It holds both pieces, and one of them passes the crossing's other
        // copy: which one ends at `v` is on no record.
        let holds_both = half.holder(pieces.ends) == half.holder(pieces.starts);
        if ends_here && holds_both && start.0 != end.0 {
            return Err(refuse(ONE_END_OF_BOTH));
        }
        Ok(ends_here)
    }

    /// **Whether live edge `e` of `half`, both ends of which are copies of the
    /// crossing `at`, runs the crossed edge's way**: the joins followed from
    /// the edge they kept, whose way `e` runs, to the piece at `e`'s end.
    /// `None` where they lead to neither of the crossing's `pieces`.
    fn runs_its_way(
        &self,
        half: &HalfEdges,
        e: EdgeKey,
        at: VertexKey,
        pieces: Pieces,
    ) -> Option<bool> {
        let joins: Vec<&(EdgeJoin, VertexKey)> = half
            .joins
            .iter()
            .filter(|(j, _)| half.holder(j.kept) == Some(e))
            .collect();
        let joints: BTreeSet<VertexKey> = joins.iter().map(|&&(_, w)| w).collect();
        let mut left: BTreeMap<EdgeKey, [VertexKey; 2]> = BTreeMap::new();
        let held = joins.iter().flat_map(|(j, _)| [j.kept, j.gone]);
        for k in held.chain([e]) {
            if let Some(&(_, ends)) = self.pieces.values().flatten().find(|(p, _)| *p == k) {
                left.insert(k, ends);
            }
        }
        let [_, mut to] = left.remove(&e)?;
        let mut last = (e, true);
        while joints.contains(&to) {
            let (&k, &[from, end]) = left.iter().find(|(_, ends)| ends.contains(&to))?;
            left.remove(&k);
            last = (k, from == to);
            to = if from == to { end } else { from };
        }
        match last {
            _ if to != at => None,
            (k, true) if k == pieces.ends => Some(true),
            (k, false) if k == pieces.starts => Some(false),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "split_crossings_rows.rs"]
mod rows;
