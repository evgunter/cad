//! **The recipe graph** (`crates/viewer/GUI-DESIGN.md` G6): the
//! document as boxes and arrows, before anything is drawn of it.
//!
//! A box is one recipe node evaluation schedules, wearing the tree's
//! row for it ([`crate::tree::row`]): its name, its status and the row
//! a failure sends the eye to ([`crate::tree::cause_row`]), its readout
//! and its placed badge, and whether nothing uses it
//! ([`Doc::unused`]). The world and the space definers are no boxes:
//! a space is read by name, and no operation's value depends on one.
//!
//! An arrow is one read, from the node read to its reader: one per
//! node an operand seat reaches ([`Doc::operand_reads`]), with the seat
//! and its class ([`crate::seatclass`]), and one per node
//! [`Doc::upstream`] schedules the reader after that no seat reaches,
//! classed [`ArrowClass::Observed`] (an assertion reading a measure's
//! value through a definition). A seat reading a space draws no arrow,
//! since the scheduler has no edge for it, so the arrows' endpoint
//! pairs are exactly the scheduler's edges: the graph cannot draw an
//! edge evaluation does not have.
//!
//! The cones are what a node reads, transitively ([`RecipeGraph::upstream`]),
//! and what reads it, transitively ([`RecipeGraph::downstream`]): the
//! nodes an edit to it recomputes. That is not what deleting it takes
//! with it, which splices.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{Doc, Evaluation, Node, ProfileProgram, ReadIndex, RecipeNodeId};

use crate::parts::PartFiles;
use crate::relations::Seat;
use crate::seatclass::{self, SeatClass};
use crate::tree::{self, TreeRow};

/// **One box**: a recipe node, as the tree's row says it.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphBox {
    /// The node's row: its name, status, readout and placements.
    pub row: TreeRow,
    /// **The box a failure of this node sends the eye to**
    /// ([`tree::cause_row`]): the node itself when its own operation
    /// refused, the node it is downstream of when it is poisoned, and
    /// `None` when it has a value, never ran or there is no evaluation.
    pub cause: Option<RecipeNodeId>,
    /// Whether nothing uses the node ([`Doc::unused`]'s operations).
    pub unused: bool,
}

impl GraphBox {
    /// The node this box is.
    #[must_use]
    pub fn id(&self) -> RecipeNodeId {
        self.row.id
    }
}

/// **What an arrow is a read through.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArrowRead {
    /// An operand seat of the reader, and the seat's class.
    Seat {
        /// The seat, as the reader's Properties name it.
        seat: Seat,
        /// What the seat reads its operand as.
        class: SeatClass,
    },
    /// The reader's expressions, through the definitions they read: an
    /// edge the scheduler has that no operand seat accounts for.
    Observed,
}

/// **How an arrow reads its source.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArrowClass {
    /// Through a seat, as its class says.
    Seat(SeatClass),
    /// Through the reader's expressions.
    Observed,
}

/// **One arrow**: `from` is read by `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Arrow {
    /// The node read.
    pub from: RecipeNodeId,
    /// The reader.
    pub to: RecipeNodeId,
    /// What the read goes through.
    pub read: ArrowRead,
}

impl Arrow {
    /// The arrow's class: its seat's, or observed.
    #[must_use]
    pub fn class(&self) -> ArrowClass {
        match self.read {
            ArrowRead::Seat { class, .. } => ArrowClass::Seat(class),
            ArrowRead::Observed => ArrowClass::Observed,
        }
    }
}

/// **A document as its recipe graph** ([`RecipeGraph::of`]).
#[derive(Clone, Debug)]
pub struct RecipeGraph {
    boxes: Vec<GraphBox>,
    /// Each box's incoming arrows, its seats' in field order and then
    /// its observed ones in schedule order.
    reads: BTreeMap<RecipeNodeId, Vec<Arrow>>,
    /// The document's read index: the seat readers of each node.
    index: ReadIndex,
    /// The observed arrows, which the index does not hold.
    observed: Vec<Arrow>,
}

impl RecipeGraph {
    /// **The recipe graph of `doc`**, its boxes wearing `evaluation`'s
    /// results (every one unevaluated without one), in document order.
    /// `files` names the parts the document instantiates.
    #[must_use]
    pub fn of(
        doc: &Doc<ProfileProgram>,
        evaluation: Option<&Evaluation<f64>>,
        files: &PartFiles,
    ) -> Self {
        let index = doc.read_index();
        let unused: BTreeSet<RecipeNodeId> = doc.unused().operations.into_iter().collect();
        let mut boxes = Vec::new();
        let mut reads = BTreeMap::new();
        for id in doc.ids() {
            let Some(node) = doc.node(id).filter(|node| is_box(node)) else {
                continue;
            };
            boxes.push(GraphBox {
                row: tree::row(doc, &index, id, node, evaluation, files),
                cause: evaluation.and_then(|ev| tree::cause_row(id, ev)),
                unused: unused.contains(&id),
            });
            reads.insert(id, arrows_into(doc, id, node));
        }
        let observed = boxes
            .iter()
            .flat_map(|held| &reads[&held.id()])
            .filter(|arrow: &&Arrow| arrow.read == ArrowRead::Observed)
            .copied()
            .collect();
        Self {
            boxes,
            reads,
            index,
            observed,
        }
    }

    /// The boxes, in document order.
    #[must_use]
    pub fn boxes(&self) -> &[GraphBox] {
        &self.boxes
    }

    /// The box of `id`, if it is one.
    #[must_use]
    pub fn node_box(&self, id: RecipeNodeId) -> Option<&GraphBox> {
        self.boxes.iter().find(|held| held.id() == id)
    }

    /// Every arrow, grouped by reader in box order.
    pub fn arrows(&self) -> impl Iterator<Item = &Arrow> {
        self.boxes
            .iter()
            .flat_map(|held| self.reads_of(held.id()).iter())
    }

    /// The arrows into `id`: what it reads.
    #[must_use]
    pub fn reads_of(&self, id: RecipeNodeId) -> &[Arrow] {
        self.reads.get(&id).map_or(&[], Vec::as_slice)
    }

    /// **The nodes `id` reads, transitively**; empty for a node that is
    /// no box.
    #[must_use]
    pub fn upstream(&self, id: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        cone(id, |at| {
            self.reads_of(at).iter().map(|arrow| arrow.from).collect()
        })
    }

    /// **The nodes reading `id`, transitively**: what an edit to it
    /// recomputes. The seat readers are the document's [`ReadIndex`]'s,
    /// kept where the reader has an arrow from the node (a read of a
    /// space has none); the observed readers are the observed arrows'.
    #[must_use]
    pub fn downstream(&self, id: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        cone(id, |at| {
            let seats = self
                .index
                .read_by(at)
                .iter()
                .map(|&(reader, _)| reader)
                .filter(|&reader| {
                    self.reads_of(reader).iter().any(|arrow| {
                        arrow.from == at && matches!(arrow.read, ArrowRead::Seat { .. })
                    })
                });
            let observed = self
                .observed
                .iter()
                .filter(|arrow| arrow.from == at && arrow.read == ArrowRead::Observed)
                .map(|arrow| arrow.to);
            seats.chain(observed).collect()
        })
    }
}

/// **Whether `node` is a box**: every node but the world and a space's
/// definer, which hold no value an operation reads.
fn is_box(node: &Node<ProfileProgram>) -> bool {
    !matches!(node, Node::World | Node::Space)
}

/// **The arrows into `id`**: one per node each of its operand seats
/// reaches but a space's, in field order, then one per node
/// [`Doc::upstream`] has that no seat reaches, observed.
fn arrows_into(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
) -> Vec<Arrow> {
    let spaces: BTreeSet<_> = doc
        .spaces_read(node)
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    let mut arrows: Vec<Arrow> = doc
        .operand_reads(id)
        .into_iter()
        .filter(|read| !spaces.contains(&read.seat))
        .flat_map(|read| {
            let read_at = ArrowRead::Seat {
                seat: Seat::of(node, read.seat),
                class: seatclass::class(read.seat),
            };
            read.reaches.into_iter().map(move |from| Arrow {
                from,
                to: id,
                read: read_at,
            })
        })
        .collect();
    let seated: BTreeSet<RecipeNodeId> = arrows.iter().map(|arrow| arrow.from).collect();
    arrows.extend(
        doc.upstream(id)
            .into_iter()
            .filter(|from| !seated.contains(from))
            .map(|from| Arrow {
                from,
                to: id,
                read: ArrowRead::Observed,
            }),
    );
    arrows
}

/// **Everything `step` reaches from `id`, transitively**, `id` itself
/// only where a cycle returns to it.
fn cone(
    id: RecipeNodeId,
    step: impl Fn(RecipeNodeId) -> Vec<RecipeNodeId>,
) -> BTreeSet<RecipeNodeId> {
    let mut seen = BTreeSet::new();
    let mut next = vec![id];
    while let Some(at) = next.pop() {
        for reached in step(at) {
            if seen.insert(reached) {
                next.push(reached);
            }
        }
    }
    seen
}
