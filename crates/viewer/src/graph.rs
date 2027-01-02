//! **The recipe graph** (`crates/viewer/GUI-DESIGN.md` G6): the
//! document as boxes and arrows, before anything is drawn of it.
//!
//! A box is one recipe node, wearing its node's row
//! ([`crate::nodes::row`]): its name, its status and the row a failure
//! sends the eye to ([`crate::nodes::cause_row`]), its readout and its
//! placed badge, and whether nothing uses it ([`Doc::unused`]). Every
//! node with a row is a box ([`nodes::has_row`]): every node but the
//! world, a `new_space()` included, which has no result and so wears
//! no status.
//!
//! An arrow is one read, from the node read to its reader: one per
//! node an operand seat reaches ([`Doc::operand_reads`]), with the seat
//! and its class ([`crate::seatclass`]), a revolve about a piece of the
//! profile it turns reading that profile once, and one per node
//! [`Doc::upstream`] schedules the reader after that no seat reaches,
//! classed [`ArrowClass::Observed`]: the reader's expressions read a
//! measure's value, directly or through definitions. A seat reading a
//! space draws no arrow, since the scheduler has no edge for it, so the
//! arrows' endpoint pairs are exactly the scheduler's edges: the graph
//! cannot draw an edge evaluation does not have.
//!
//! The cones are transitive closures over the arrows, where
//! [`Doc::upstream`] is one step: what a node reads
//! ([`RecipeGraph::upstream_cone`]) and what reads it
//! ([`RecipeGraph::downstream_cone`]), the nodes an edit to it
//! recomputes. That is not what deleting it takes with it, which
//! splices. A selection's neighbourhood ([`Around`]) is the selected
//! box and its two cones, or for a selected variable the boxes reading
//! it ([`Doc::var_readers`]) and their downstream cones.
//!
//! A space is read by name, so no arrow leaves a `new_space()`'s box,
//! nor the box of a construction for what is placed into its own space.
//! Membership is marked instead ([`Cone::Space`]), from the recipe
//! alone ([`Doc::spaces`]): the selected box of a space, a
//! `new_space()` or the construction minting its own, marks every other
//! box whose body is in it, and a selected box marks the box of the
//! space it is in. The world is no box, so it marks nothing.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeSet, HashMap};

use pncad::document::{Doc, Evaluation, Node, OperandSlot, ProfileProgram, RecipeNodeId};

use crate::graph_layout::{self, Layout, Size, Spacing, Weight};
use crate::nodes::{self, NodeRow};
use crate::parts::PartFiles;
use crate::relations::Seat;
use crate::seatclass::{self, SeatClass};

/// **One box**: a recipe node, as its row says it.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphBox {
    /// The node's row: its name, status, readout and placements.
    pub row: NodeRow,
    /// **The box a failure of this node sends the eye to**
    /// ([`nodes::cause_row`]): the node itself when its own operation
    /// refused, the node it is downstream of when it is poisoned, and
    /// `None` when it has a value, never ran or there is no evaluation.
    pub cause: Option<RecipeNodeId>,
    /// Whether nothing uses the node ([`Doc::unused`]'s operations).
    pub unused: bool,
    /// What kind of node it is, at a glance ([`kind_glyph`]).
    pub glyph: &'static str,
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
    /// The reader's expressions, which read a measure's value directly
    /// or through definitions: an edge the scheduler has that no
    /// operand seat accounts for.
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

impl ArrowClass {
    /// **Whether the reader is built FROM what it reads**: material and
    /// shape. A reference and an observed value it only looks AT. The
    /// one grouping the layout's weight and the drawn line both read.
    #[must_use]
    pub fn builds(self) -> bool {
        match self {
            Self::Seat(SeatClass::Material | SeatClass::Shape) => true,
            Self::Seat(SeatClass::Reference) | Self::Observed => false,
        }
    }

    /// **How heavily the layout pulls an arrow of this class into
    /// line**: solid for a read the reader is built from
    /// ([`Self::builds`]).
    #[must_use]
    pub fn weight(self) -> Weight {
        if self.builds() {
            Weight::Solid
        } else {
            Weight::Reference
        }
    }
}

/// **The size of every box**, in layout units: one size whatever the
/// box says, so no value of the document reaches the layout through
/// it. What does not fit is elided where it is drawn.
pub const BOX: Size = Size { w: 184, h: 46 };

/// **How opaque a box nothing uses is drawn** ([`GraphBox::unused`]),
/// its frame and any mark on it included.
pub const UNUSED_OPACITY: f32 = 0.45;

/// **What [`graph_layout::layout`] reads of a graph**: each box's size,
/// in box order, and each arrow between two boxes, keyed by its place
/// among its reader's reads, with the arrow it is in `drawn`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutInput {
    /// Each box's size: [`BOX`].
    pub sizes: Vec<Size>,
    /// Each arrow, as the layout reads it.
    pub arrows: Vec<graph_layout::Arrow>,
    /// The graph's arrow each of `arrows` is.
    pub drawn: Vec<Arrow>,
}

impl LayoutInput {
    /// Where everything goes, at the default spacing.
    #[must_use]
    pub fn layout(&self) -> Layout {
        graph_layout::layout(&self.sizes, &self.arrows, Spacing::default())
    }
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

#[cfg(test)]
thread_local! {
    /// How many graphs this thread has built.
    pub(crate) static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// **A document as its recipe graph** ([`RecipeGraph::of`]).
#[derive(Clone, Debug)]
pub struct RecipeGraph {
    boxes: Vec<GraphBox>,
    /// Each box's position in `boxes`.
    at: HashMap<RecipeNodeId, usize>,
    /// Each box's incoming arrows, by position: its seats' in field
    /// order, then its observed ones in schedule order.
    reads: Vec<Vec<Arrow>>,
    /// Each box's readers, by position, each once, in box order.
    readers: Vec<Vec<RecipeNodeId>>,
    /// Each box in another box's space, with that space's box: a
    /// `new_space()`, or the construction whose own space it is.
    space_of: HashMap<RecipeNodeId, RecipeNodeId>,
    /// Each space's box, with the other boxes in it, in box order.
    members: HashMap<RecipeNodeId, Vec<RecipeNodeId>>,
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
        #[cfg(test)]
        BUILT.with(|built| built.set(built.get() + 1));
        let index = doc.read_index();
        let unused: BTreeSet<RecipeNodeId> = doc.unused().operations.into_iter().collect();
        let mut boxes = Vec::new();
        let mut reads = Vec::new();
        for id in doc.ids() {
            let Some(node) = doc.node(id).filter(|node| nodes::has_row(node)) else {
                continue;
            };
            boxes.push(GraphBox {
                row: nodes::row(doc, index, id, node, evaluation, files),
                cause: evaluation.and_then(|ev| nodes::cause_row(id, ev)),
                unused: unused.contains(&id),
                glyph: kind_glyph(node),
            });
            reads.push(arrows_into(doc, id, node));
        }
        let at: HashMap<RecipeNodeId, usize> = boxes
            .iter()
            .enumerate()
            .map(|(position, held)| (held.id(), position))
            .collect();
        let mut readers: Vec<Vec<RecipeNodeId>> = vec![Vec::new(); boxes.len()];
        for arrow in reads.iter().flatten() {
            if let Some(&read) = at.get(&arrow.from)
                && !readers[read].contains(&arrow.to)
            {
                readers[read].push(arrow.to);
            }
        }
        let mut space_of = HashMap::new();
        let mut members: HashMap<RecipeNodeId, Vec<RecipeNodeId>> = HashMap::new();
        let spaces = doc.spaces();
        for held in &boxes {
            let space = spaces
                .get(&held.id())
                .and_then(|&var| doc.defined_by(var))
                .map(|(definer, _)| definer)
                .filter(|definer| *definer != held.id() && at.contains_key(definer));
            if let Some(space) = space {
                space_of.insert(held.id(), space);
                members.entry(space).or_default().push(held.id());
            }
        }
        Self {
            boxes,
            at,
            reads,
            readers,
            space_of,
            members,
        }
    }

    /// The box of each of `built` wears that row as it is: one that the
    /// frame has built and dressed already.
    #[must_use]
    pub fn wearing(mut self, built: &[(RecipeNodeId, nodes::NodeRow)]) -> Self {
        for (id, row) in built {
            if let Some(&at) = self.at.get(id) {
                self.boxes[at].row = row.clone();
            }
        }
        self
    }

    /// All that the graph holds, to compare, its maps in box order.
    #[cfg(test)]
    pub(crate) fn said(&self) -> String {
        let mut said = format!("{:?}\n{:?}\n{:?}\n", self.boxes, self.reads, self.readers);
        for id in self.boxes.iter().map(GraphBox::id) {
            let place = (self.at.get(&id), self.space_of(id), self.members_of(id));
            said += &format!("{place:?}\n");
        }
        said
    }

    /// The boxes, in document order.
    #[must_use]
    pub fn boxes(&self) -> &[GraphBox] {
        &self.boxes
    }

    /// The box of `id`, if it is one.
    #[must_use]
    pub fn node_box(&self, id: RecipeNodeId) -> Option<&GraphBox> {
        self.at.get(&id).map(|&position| &self.boxes[position])
    }

    /// Every arrow, grouped by reader in box order.
    pub fn arrows(&self) -> impl Iterator<Item = &Arrow> {
        self.reads.iter().flatten()
    }

    /// The arrows into `id`: what it reads.
    #[must_use]
    pub fn reads_of(&self, id: RecipeNodeId) -> &[Arrow] {
        self.at
            .get(&id)
            .map_or(&[], |&position| self.reads[position].as_slice())
    }

    /// The nodes reading `id`, one step: each once, in box order.
    #[must_use]
    pub fn readers_of(&self, id: RecipeNodeId) -> &[RecipeNodeId] {
        self.at
            .get(&id)
            .map_or(&[], |&position| self.readers[position].as_slice())
    }

    /// **The box of the space the box of `id` is in**: a `new_space()`,
    /// or the construction whose own space it is. `None` for a box in
    /// the world or in no space, and for a construction in its own.
    #[must_use]
    pub fn space_of(&self, id: RecipeNodeId) -> Option<RecipeNodeId> {
        self.space_of.get(&id).copied()
    }

    /// **The other boxes in the space whose box is `space`**
    /// ([`Self::space_of`]), in box order; empty for a box that defines
    /// no space, or whose space holds nothing else.
    #[must_use]
    pub fn members_of(&self, space: RecipeNodeId) -> &[RecipeNodeId] {
        self.members.get(&space).map_or(&[], Vec::as_slice)
    }

    /// **Each box's row, to dress**: the session's rows for the same run
    /// carry what the session reads beside the evaluation
    /// (`DocSession::recipe_graph`).
    pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut NodeRow> {
        self.boxes.iter_mut().map(|held| &mut held.row)
    }

    /// **What the layout reads of this graph** ([`LayoutInput`]): a
    /// function of the boxes' order and the arrows alone. Two seats of
    /// one reader reading one box are told apart by their place in the
    /// reader's field order, so each keeps its own lane however the
    /// arrows are listed.
    ///
    /// # Panics
    ///
    /// On an arrow from a node that is no box, which [`Self::of`] never
    /// builds: every arrow's source is a node the scheduler orders, and
    /// the world and the space definers are no operation's read.
    #[must_use]
    pub fn layout_input(&self) -> LayoutInput {
        let mut arrows = Vec::new();
        let mut drawn = Vec::new();
        for (reader, reads) in self.reads.iter().enumerate() {
            for (key, arrow) in reads.iter().enumerate() {
                let Some(&read) = self.at.get(&arrow.from) else {
                    unreachable!("an arrow is drawn from a box: {arrow:?}")
                };
                let Ok(key) = u32::try_from(key) else {
                    unreachable!("a reader has fewer than 2^32 reads")
                };
                arrows.push(graph_layout::Arrow {
                    read,
                    reader,
                    weight: arrow.class().weight(),
                    key,
                });
                drawn.push(*arrow);
            }
        }
        LayoutInput {
            sizes: vec![BOX; self.boxes.len()],
            arrows,
            drawn,
        }
    }

    /// **The nodes `id` reads, transitively**; empty for a node that is
    /// no box.
    #[must_use]
    pub fn upstream_cone(&self, id: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        cone(id, |at| {
            self.reads_of(at).iter().map(|arrow| arrow.from).collect()
        })
    }

    /// **The nodes reading `id`, transitively**: what an edit to it
    /// recomputes. Empty for a node that is no box.
    #[must_use]
    pub fn downstream_cone(&self, id: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        cone(id, |at| self.readers_of(at).to_vec())
    }

    /// **What the graph marks around the box of `id`**: its two cones,
    /// and its space's membership: the other boxes in the space it
    /// defines, or the box of the space it is in. Nothing for a node that
    /// is no box.
    #[must_use]
    pub fn around_node(&self, id: RecipeNodeId) -> Around {
        if self.node_box(id).is_none() {
            return Around::default();
        }
        Around {
            anchored: true,
            selected: Some(id),
            centre: Some(id),
            upstream: self.upstream_cone(id),
            downstream: self.downstream_cone(id),
            readers: BTreeSet::new(),
            space: self
                .members_of(id)
                .iter()
                .copied()
                .chain(self.space_of(id))
                .collect(),
        }
    }

    /// **What the graph marks around a variable** that `readers` read:
    /// the boxes among them, and downstream what reads those. A
    /// variable is no box, so nothing is upstream of it.
    #[must_use]
    pub fn around_readers(&self, readers: impl IntoIterator<Item = RecipeNodeId>) -> Around {
        let readers: BTreeSet<RecipeNodeId> = readers
            .into_iter()
            .filter(|&id| self.node_box(id).is_some())
            .collect();
        let downstream = readers
            .iter()
            .flat_map(|&id| self.downstream_cone(id))
            .filter(|id| !readers.contains(id))
            .collect();
        Around {
            anchored: true,
            selected: None,
            centre: None,
            upstream: BTreeSet::new(),
            downstream,
            readers,
            space: BTreeSet::new(),
        }
    }
}

/// **Which mark a box or an arrow around a selection wears.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cone {
    /// What the selection reads, transitively.
    Upstream,
    /// What reads the selection, transitively: what an edit to it
    /// recomputes.
    Downstream,
    /// A box reading the selected variable.
    Reader,
    /// A box in the space the selected box defines, or the box of the
    /// space the selected box is in: a membership, which no arrow draws.
    Space,
}

/// **The selection's neighbourhood on the graph**: the selected box
/// and its two cones ([`RecipeGraph::around_node`]), or the boxes
/// reading a selected variable and what reads them
/// ([`RecipeGraph::around_readers`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    /// Whether a selection anchors it: a box or a variable. A
    /// variable nothing reads anchors an empty neighbourhood.
    pub anchored: bool,
    /// The selected node, whether or not the graph holds its box: one
    /// just made has none until it lands.
    pub selected: Option<RecipeNodeId>,
    /// The selected box.
    pub centre: Option<RecipeNodeId>,
    /// What the centre reads, transitively.
    pub upstream: BTreeSet<RecipeNodeId>,
    /// What reads the centre or a reader, transitively, the readers
    /// themselves apart.
    pub downstream: BTreeSet<RecipeNodeId>,
    /// The boxes reading the selected variable.
    pub readers: BTreeSet<RecipeNodeId>,
    /// The boxes in the space the selected box defines, or the box of
    /// the space the selected box is in.
    pub space: BTreeSet<RecipeNodeId>,
}

impl Around {
    /// The mark the box of `id` wears; `None` for the centre and for a
    /// box outside both cones.
    #[must_use]
    pub fn cone_of(&self, id: RecipeNodeId) -> Option<Cone> {
        if self.upstream.contains(&id) {
            Some(Cone::Upstream)
        } else if self.readers.contains(&id) {
            Some(Cone::Reader)
        } else if self.downstream.contains(&id) {
            Some(Cone::Downstream)
        } else if self.space.contains(&id) {
            Some(Cone::Space)
        } else {
            None
        }
    }

    /// **Whether the box of `id` is drawn around the selection**: the
    /// centre or a box in a cone.
    #[must_use]
    pub fn holds(&self, id: RecipeNodeId) -> bool {
        self.centre == Some(id) || self.cone_of(id).is_some()
    }

    /// **The cone `arrow` lies within**: an arrow into the centre or an
    /// upstream box is upstream, one out of the centre, a reader or a
    /// downstream box downstream. Any other arrow is in neither. That
    /// includes an arrow from an upstream box straight to a downstream
    /// one: it is a read the centre is not on, so it belongs to no cone,
    /// though both its boxes are in the neighbourhood and it is drawn
    /// between them, unmarked.
    #[must_use]
    pub fn cone_of_arrow(&self, arrow: &Arrow) -> Option<Cone> {
        let from_centre = self.centre == Some(arrow.from);
        let to_centre = self.centre == Some(arrow.to);
        match (self.cone_of(arrow.from), self.cone_of(arrow.to)) {
            (Some(Cone::Upstream), Some(Cone::Upstream)) => Some(Cone::Upstream),
            (Some(Cone::Upstream), None) if to_centre => Some(Cone::Upstream),
            (Some(Cone::Reader | Cone::Downstream), Some(Cone::Reader | Cone::Downstream)) => {
                Some(Cone::Downstream)
            }
            (None, Some(Cone::Downstream)) if from_centre => Some(Cone::Downstream),
            _ => None,
        }
    }
}

/// **Every glyph [`kind_glyph`] answers.** The chrome draws only glyphs
/// its bundled fonts hold (the rule beside `GLYPH_HANDLE`), and the
/// pane's tests hold each of these to it.
pub const KIND_GLYPHS: [&str; 9] = ["🖊", "⌖", "■", "⊞", "▣", "⊟", "🛠", "⬣", "⚖"];

/// **What kind of node a box is, at a glance**, by what it makes: a
/// profile, a datum or a space, a body built from a shape, a combination of
/// bodies, an assembly, a body split or mirrored, a finished body, a
/// placed copy, an observation. The box's name says which kind exactly.
#[must_use]
pub fn kind_glyph(node: &Node<ProfileProgram>) -> &'static str {
    let [
        profile,
        datum,
        built,
        combined,
        assembled,
        cut,
        finished,
        placed,
        observed,
    ] = KIND_GLYPHS;
    match node {
        Node::Profile(_) | Node::Path(_) => profile,
        Node::Datum { .. } | Node::World | Node::Space => datum,
        Node::Extrude { .. }
        | Node::Revolve { .. }
        | Node::Tube { .. }
        | Node::HollowTube { .. }
        | Node::Loft { .. }
        | Node::Sweep { .. } => built,
        Node::Union { .. } | Node::Subtract { .. } | Node::Intersect { .. } => combined,
        Node::Assemble { .. } => assembled,
        Node::Split { .. } | Node::Mirror { .. } => cut,
        Node::Fillet { .. } | Node::Chamfer { .. } | Node::Shell { .. } | Node::Draft { .. } => {
            finished
        }
        Node::Place { .. } | Node::InstantiatePart { .. } => placed,
        Node::Measure { .. } | Node::Assertion(_) => observed,
    }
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
    // A revolve or a screw about a piece of the section it turns reads that
    // section once.
    let turned = match node {
        Node::Revolve { profile: read, .. } | Node::Sweep { section: read, .. } => {
            doc.read_operation(*read)
        }
        _ => None,
    };
    let mut arrows: Vec<Arrow> = doc
        .operand_reads(id)
        .into_iter()
        .filter(|read| !spaces.contains(&read.seat))
        // A step's point reaches an operation through its numbers alone,
        // which draw as the profile's other numbers do.
        .filter(|read| !matches!(read.seat, OperandSlot::Point { .. }))
        .filter(|read| {
            read.seat != OperandSlot::AxisLine || read.reaches.iter().any(|&at| Some(at) != turned)
        })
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
pub(crate) fn cone(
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pncad::document::RecipeNodeId;

    use super::{Around, Arrow, ArrowRead, Cone};

    /// An arrow from `from` to `to`, read through the reader's
    /// expressions.
    fn arrow(from: RecipeNodeId, to: RecipeNodeId) -> Arrow {
        Arrow {
            from,
            to,
            read: ArrowRead::Observed,
        }
    }

    /// **Where the arrow rule draws its lines**: an arrow that skips the
    /// centre is in neither cone; around a variable, one reader read by
    /// another, and a reader read by a downstream box, are downstream,
    /// and an arrow into a reader from outside is in neither.
    ///
    /// *Breaks if* a skip arrow is counted to a cone (both its ends are
    /// in one), or an arrow out of a reader or a downstream box that
    /// lands on a reader is not downstream.
    #[test]
    fn the_arrow_rule_at_its_edges() {
        let [profile, extrude, placed, tip] = [1, 2, 3, 4].map(|n| RecipeNodeId::new(0, n));
        let node = Around {
            anchored: true,
            selected: Some(extrude),
            centre: Some(extrude),
            upstream: BTreeSet::from([profile]),
            downstream: BTreeSet::from([placed]),
            readers: BTreeSet::new(),
            space: BTreeSet::new(),
        };
        assert_eq!(
            node.cone_of_arrow(&arrow(profile, extrude)),
            Some(Cone::Upstream)
        );
        assert_eq!(
            node.cone_of_arrow(&arrow(extrude, placed)),
            Some(Cone::Downstream)
        );
        assert_eq!(
            node.cone_of_arrow(&arrow(profile, placed)),
            None,
            "a skip arrow"
        );
        let var = Around {
            anchored: true,
            selected: None,
            centre: None,
            upstream: BTreeSet::new(),
            downstream: BTreeSet::from([placed]),
            readers: BTreeSet::from([extrude, tip]),
            space: BTreeSet::new(),
        };
        assert_eq!(
            var.cone_of_arrow(&arrow(extrude, tip)),
            Some(Cone::Downstream),
            "reader to reader"
        );
        assert_eq!(
            var.cone_of_arrow(&arrow(placed, tip)),
            Some(Cone::Downstream),
            "downstream to reader"
        );
        assert_eq!(
            var.cone_of_arrow(&arrow(profile, extrude)),
            None,
            "outside to reader"
        );
    }
}
