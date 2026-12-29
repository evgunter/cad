//! **What a Boolean made of each cell of an operand** ([`BooleanBody::lineage`]),
//! as the split, the shell and the draft state it of theirs
//! ([`crate::Lineage`]).
//!
//! It is read from what the finished result records of every stage of the
//! operation: its naming, and which operand faces' area each of its faces
//! holds. The operation's own carry of records reads the same facts from its
//! ledger, part way through the run and of the cells that a record names alone
//! (`super::ops::carry`), before the partings and the merge after them.

use std::collections::{BTreeMap, BTreeSet};

use super::holdings::Held;
use super::material::Own;
use super::ops::BooleanBody;
use super::{Cell, Operand};
use crate::Lineage;
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::lineage::{Division, Fate, Holders};
use crate::props::AtRestPolicy;

/// The pieces of a cell of the operand, and the cells that the operation
/// minted in it.
type Made = (Vec<Cell>, Vec<Cell>);

impl<T: AtRestPolicy> BooleanBody<T> {
    /// The faces of `operand` whose area `face`, one of the result's, holds.
    pub(super) fn held(&self, operand: Operand, face: FaceKey) -> BTreeSet<FaceKey> {
        match self.holdings.of(face) {
            Some(Held::Faces(faces)) => {
                let own = faces.iter().filter(|(place, _)| *place == operand.index());
                own.map(|&(_, f)| f).collect()
            }
            _ => BTreeSet::new(),
        }
    }

    /// **Whether the result is the `solid` of `operand`, `body`, as it was**:
    /// each of its faces holds a piece of that solid's, and no face of the solid
    /// is gone. One that filled a hollow of the solid took the hollow's.
    pub(super) fn is_all_of(
        &self,
        operand: Operand,
        body: &Body<T>,
        solid: crate::SolidKey,
    ) -> bool {
        let mut left = BTreeSet::new();
        for (f, _) in self.body.faces() {
            let held = self.held(operand, f);
            if held.is_empty() {
                return false;
            }
            left.extend(held);
        }
        let faces = body.faces_of_solid(solid).unwrap_or_default();
        faces.into_iter().all(|f| left.contains(&f)) || crate::review_fault(6)
    }

    /// The cells of the result that are each one of `operand`'s, `body`.
    fn own(&self, operand: Operand, body: &Body<T>) -> Own {
        let (cells, member) = match operand {
            Operand::A => (Own::of(body), None),
            Operand::B => (Own::default(), Some(body)),
        };
        cells.through(&self.naming, &self.body, member).0
    }

    /// **What the Boolean made of each cell of `operand`**, in the keys of its
    /// result. `body` is the operand as the naming tells of it, and may hold
    /// more solids than the run read: each cell that the result holds nothing
    /// of is removed.
    ///
    /// An edge of the result that is no piece of the operand's lies in the
    /// faces it borders, and a vertex in the edges it ends, or where none is
    /// the operand's in the faces round it: those the run minted there. A face
    /// of the result that holds the area of two faces of the operands grew past
    /// each.
    pub(super) fn lineage(&self, operand: Operand, body: &Body<T>) -> Lineage {
        let result: &Body<T> = &self.body;
        let own = self.own(operand, body);
        let mut made: BTreeMap<Cell, Made> = BTreeMap::new();
        for (f, _) in result.faces() {
            for of in self.held(operand, f) {
                made.entry(Cell::Face(of))
                    .or_default()
                    .0
                    .push(Cell::Face(f));
            }
        }
        let round = |cells: &[HalfEdgeKey]| -> BTreeSet<FaceKey> {
            let faces = cells.iter().filter_map(|&h| result.face_of_half_edge(h));
            faces.flat_map(|f| self.held(operand, f)).collect()
        };
        let mut at: BTreeMap<VertexKey, (BTreeSet<EdgeKey>, Vec<HalfEdgeKey>)> = BTreeMap::new();
        for (e, edge) in result.edges() {
            let sides = [edge.he_plus, edge.he_minus];
            let of = own.edge(result, e);
            match of {
                Some(of) => made
                    .entry(Cell::Edge(of))
                    .or_default()
                    .0
                    .push(Cell::Edge(e)),
                None => {
                    for f in round(&sides) {
                        made.entry(Cell::Face(f)).or_default().1.push(Cell::Edge(e));
                    }
                }
            }
            for h in sides {
                if let Some(half) = result.get_half_edge(h) {
                    let at = at.entry(half.start).or_default();
                    at.0.extend(of);
                    at.1.extend(sides);
                }
            }
        }
        for (v, _) in result.vertices() {
            if let Some(&of) = own.vertices.get(&v) {
                made.entry(Cell::Vertex(of))
                    .or_default()
                    .0
                    .push(Cell::Vertex(v));
                continue;
            }
            let Some((edges, sides)) = at.get(&v) else {
                continue;
            };
            let within: Vec<Cell> = if edges.is_empty() && crate::review_fault(3) {
                Vec::new()
            } else if edges.is_empty() {
                round(sides).into_iter().map(Cell::Face).collect()
            } else {
                edges.iter().copied().map(Cell::Edge).collect()
            };
            for of in within {
                made.entry(of).or_default().1.push(Cell::Vertex(v));
            }
        }
        let grown = result.faces().map(|(f, _)| f).filter(|&f| {
            let held = |operand| self.held(operand, f).len();
            held(Operand::A) + held(Operand::B) > 1 && !crate::review_fault(2)
        });
        let lineage = Lineage::new().with_grown(grown.map(Cell::Face));
        every_cell(body).fold(lineage, |lineage, cell| {
            let fate = made
                .remove(&cell)
                .map_or(Fate::Removed, |made| fate(cell, made));
            stated(lineage, cell, fate)
        })
    }
}

/// The fate of `cell`, of what an operation made of it.
fn fate(cell: Cell, (pieces, minted): Made) -> Fate {
    let whole = minted.is_empty() && (pieces.len() == 1 || matches!(cell, Cell::Vertex(_)));
    let held = whole.then(|| Holders::of(pieces.clone())).flatten();
    let divided = Fate::Divided(Division {
        pieces,
        minted,
        removed: Vec::new(),
    });
    held.map_or(divided, Fate::Held)
}

/// Every cell of `body`.
pub(super) fn every_cell<T: geom_core::Real>(body: &Body<T>) -> impl Iterator<Item = Cell> + '_ {
    let faces = body.faces().map(|(f, _)| Cell::Face(f));
    let edges = body.edges().map(|(e, _)| Cell::Edge(e));
    let vertices = body.vertices().map(|(v, _)| Cell::Vertex(v));
    faces.chain(edges).chain(vertices)
}

/// `lineage` with the `fate` of `cell`, a cell it says nothing of.
pub(super) fn stated(lineage: Lineage, cell: Cell, fate: Fate) -> Lineage {
    lineage
        .with(cell, fate)
        .unwrap_or_else(|e| unreachable!("each cell is stated once: {e:?}"))
}
