//! **The world, as the viewer reads it**: which bodies the picture
//! draws, in which spaces, and what a pick on a drawn body is a pick on.
//!
//! The picture draws bodies, not placements (`crates/viewer/README.md`,
//! *The picture draws bodies*). **A body is drawn unless an operation
//! that has a value reads it as a body** ([`Picture::of`]), at a
//! material seat (`crate::seatclass`): as an operator's operand
//! (`∪ − ∩ ⊔`), as a one-input operation's input (through the
//! selection a fillet, a chamfer, a shell or a draft reads, or the body
//! a split or a mirror reads), or as a placement's source, wherever the copy
//! lands. A read of one member of a family, or of one half of a split,
//! takes over that body alone. A mate, a selection, a measure and an
//! assertion read no body as a body, so none of them hides one. A `⊔`
//! is drawn as its pieces: each operand it reads is drawn as itself,
//! where it stands. Which readers have a value is the landed run's
//! ([`RunStanding`]): a body some reader with no value reads is drawn,
//! and is a **stand-in** for every such reader
//! ([`Picture::stands_in_for`]).
//! **A profile or a path is left out by the same rule** where a node is
//! built from it, at a shape seat: it is drawn while a node built from
//! it has no value, and then stands in for it
//! ([`Picture::outline_stand_ins`]).
//! What this derives is the picture only: the product stays the slot the
//! document writes, and nothing here re-enters the model.
//!
//! Each drawn body is drawn in its own space, and the **shown spaces**
//! are the world and every space that holds a drawn body
//! ([`shown_spaces`], IDENTITY DI5). Every placement is a copy, wherever
//! its target stands, and a copy carries its body's names as they are,
//! so a pick on a copy names the copied body's entity, read on the copy:
//! a pick seats the drawn body it lands on ([`seat_read`]), and
//! [`copy_source`] is the way from a copy to the body it places.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{
    BodyRead, Constraint, ConstraintKind, Doc, Evaluation, KeptMember, Node, Operand, PortKind,
    ProfileProgram, RecipeNodeId, Spell, VarDef, VarId, VarKind,
};

use pncad::select::SplitHalf;

use crate::seatclass::{self, SeatClass};
use crate::spaces::Stands;

/// **Which of a node's bodies a read takes, or a drawing covers**, by
/// the body index the node's value holds them at (a family's members in
/// index order, a split's halves by `SplitHalf::output_body`, and of a
/// split of each member of a family, each member's halves in turn:
/// [`half_body`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Covers {
    /// Every body of the value but these.
    AllBut(BTreeSet<u32>),
    /// These bodies alone.
    Only(BTreeSet<u32>),
}

impl Covers {
    /// Every body of the value.
    pub fn all() -> Self {
        Self::AllBut(BTreeSet::new())
    }

    /// The bodies covered, of a value of `count`.
    pub fn within(&self, count: u32) -> BTreeSet<u32> {
        (0..count).filter(|&body| self.covers(body)).collect()
    }

    /// Whether the body at `body` is covered.
    pub fn covers(&self, body: u32) -> bool {
        match self {
            Self::AllBut(taken) => !taken.contains(&body),
            Self::Only(bodies) => bodies.contains(&body),
        }
    }

    /// The bodies covered but those of `out`.
    #[must_use]
    pub fn without(&self, out: &BTreeSet<u32>) -> Self {
        match self {
            Self::AllBut(but) => Self::AllBut(but | out),
            Self::Only(bodies) => Self::Only(bodies - out),
        }
    }
}

/// **One drawing of a body**: the bodies of `node`'s value it covers,
/// and the `⊔`s it is drawn as a piece of, outermost first (empty for a
/// body drawn on its own). A body two drawings cover — a piece two `⊔`s
/// draw, the product's piece an operator also reads — is drawn once,
/// and is out of the picture only once every drawing of it is
/// ([`crate::display::DisplayView::hides`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The node whose value is drawn.
    pub node: RecipeNodeId,
    /// Which of its bodies.
    pub covers: Covers,
    /// The `⊔`s this is a piece of, outermost first.
    pub within: Vec<RecipeNodeId>,
}

impl Drawn {
    /// Every body of `node`, drawn on its own.
    pub fn whole(node: RecipeNodeId) -> Self {
        Self {
            node,
            covers: Covers::all(),
            within: Vec::new(),
        }
    }

    /// Whether this draws body `body` of `node`.
    pub fn draws(&self, node: RecipeNodeId, body: u32) -> bool {
        self.node == node && self.covers.covers(body)
    }

    /// Whether this is a drawing of `node`'s body: `node`'s own, or a
    /// piece of `node` when it is a `⊔`.
    pub fn of_node(&self, node: RecipeNodeId) -> bool {
        self.node == node || self.within.contains(&node)
    }

    /// Whether this is a drawing of the body of some node of `nodes`
    /// ([`Drawn::of_node`]).
    pub fn of_any(&self, nodes: &BTreeSet<RecipeNodeId>) -> bool {
        core::iter::once(&self.node)
            .chain(&self.within)
            .any(|node| nodes.contains(node))
    }
}

/// **What one read of a body shows**: the operation defining it, which of
/// its bodies, and, for a read of one piece of a copy, that piece. The
/// one answer to "which body is this read", down sources and picks, which
/// the picture, the lists ([`crate::lists`]) and what an operation takes
/// over all ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadBody {
    /// The operation defining the body.
    pub node: RecipeNodeId,
    /// Which of its bodies.
    pub covers: Covers,
    /// The piece of `node`'s copy read, where the read is a pick. The
    /// picture draws the copy as one body, so `covers` does not say it.
    pub piece: Option<pncad::document::Pick>,
}

/// **A member of a family, by its place in it.** A split of each member
/// has two bodies for each, so a member's place is no body's index, and has
/// a type of its own. [`ReadBody::bodies_of`] leads from the one to the
/// other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct MemberAt(pub(crate) u32);

impl ReadBody {
    /// The bodies of the family's member `member` that this shows.
    pub(crate) fn bodies_of(
        &self,
        doc: &Doc<ProfileProgram>,
        MemberAt(member): MemberAt,
    ) -> BTreeSet<u32> {
        let of_it = crate::lists::bodies_of_member(doc, self.node, member);
        let shown = of_it.into_iter().filter(|&body| self.covers.covers(body));
        shown.collect()
    }

    /// The whole value of `node`.
    pub(crate) fn whole(node: RecipeNodeId) -> Self {
        Self {
            node,
            covers: Covers::all(),
            piece: None,
        }
    }
}

/// **What `var`, read as a body by `reader` with the indices `at`,
/// shows** ([`ReadBody`]). A read of a split's port shows that half; an
/// indexed read (`xs[i]`) the members its indices name, over every member
/// of `reader` ([`members_read`]); a plain read the whole value. A
/// selection shows the body it is read in. `None` for a variable that is
/// no body's.
pub(crate) fn shown_by(
    doc: &Doc<ProfileProgram>,
    reader: RecipeNodeId,
    var: VarId,
    at: &[VarId],
) -> Option<ReadBody> {
    match doc.var(var)?.def() {
        VarDef::Output { node, port } => {
            let members = || match at {
                [] => None,
                at => members_read(doc, reader, *node, at),
            };
            let covers = if matches!(doc.node(*node)?, Node::Split { .. }) {
                let half = |member| half_body(member, *port);
                match members().or_else(|| every_member(doc, *node)) {
                    Some(members) => Covers::Only(members.into_iter().map(half).collect()),
                    None => Covers::all(),
                }
            } else {
                members().map_or_else(Covers::all, |members| {
                    Covers::Only(members.into_iter().collect())
                })
            };
            Some(ReadBody {
                node: *node,
                covers,
                piece: None,
            })
        }
        VarDef::Select(select) => shown_by(doc, reader, select.body.read, &select.body.at),
        VarDef::Pick(pick) => Some(ReadBody {
            piece: Some(pick.clone()),
            ..shown_by(doc, reader, pick.placement, &[])?
        }),
        // A source is read as the body it reads, a member by the source's
        // own indices where the reader's are none; a chain that repeats
        // (which no door admits) reaches nothing, so the walk ends.
        VarDef::Source(body) if doc.source_root(var).is_some() => {
            let at = if at.is_empty() { &body.at[..] } else { at };
            shown_by(doc, reader, body.read, at)
        }
        _ => None,
    }
}

/// **The body index of the half at `port` of a split's member `member`**,
/// member 0 for a split evaluated once: the member's two halves in turn,
/// as the kernel orders them ([`SplitHalf::member_body`]).
pub fn half_body(member: u32, port: u8) -> u32 {
    SplitHalf::of_output_body(u32::from(port))
        .unwrap_or_else(|| unreachable!("a split has two ports"))
        .member_body(member)
}

/// **Which member's half `body` of a split is, and its port**: the inverse
/// of [`half_body`].
pub fn half_at(body: u32) -> (u32, u8) {
    let (member, half) = SplitHalf::of_member_body(body);
    (member, half.port())
}

/// **The member of `node`'s family that its body `body` is of**, by its
/// place: a split's half is its member's ([`half_at`]), and any other body
/// is a member itself.
pub(crate) fn member_of_body(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: u32) -> u32 {
    if matches!(doc.node(node), Some(Node::Split { .. })) {
        half_at(body).0
    } else {
        body
    }
}

/// **The port that body `body` of `node` is read by**: for a split its
/// half ([`half_at`]).
fn port_of_body(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: u32) -> Option<u8> {
    let split = matches!(doc.node(node), Some(Node::Split { .. }));
    if split {
        Some(half_at(body).1)
    } else {
        u8::try_from(body).ok()
    }
}

/// **The members whose half at `port` `covers` covers**, of a split's
/// bodies, `of` how many members it has where it is a family: `Some(None)`
/// for every member's, and `None` where it covers no half at `port`.
pub(crate) fn halves_covered(
    covers: &Covers,
    port: u8,
    of: Option<u32>,
) -> Option<Option<BTreeSet<MemberAt>>> {
    let count = of.unwrap_or(1);
    let bodies = covers.within(count * 2).into_iter().map(half_at);
    let at_port = bodies.filter(|&(_, at)| at == port);
    let members: BTreeSet<MemberAt> = at_port.map(|(member, _)| MemberAt(member)).collect();
    let every = members.len() == usize::try_from(count).unwrap_or(usize::MAX);
    match members.is_empty() {
        true => None,
        false => Some((!every).then_some(members)),
    }
}

/// Every member of `node` by its place, the one of a node evaluated once;
/// `None` where a count does not evaluate.
fn every_member(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<Vec<u32>> {
    if doc.node_reach(node).chain()?.is_empty() {
        return Some(vec![0]);
    }
    let count = u32::try_from(doc.members(node)?.len()).ok()?;
    Some((0..count).collect())
}

/// [`shown_by`], as the bodies the picture draws.
fn taken_by(
    doc: &Doc<ProfileProgram>,
    reader: RecipeNodeId,
    var: VarId,
    at: &[VarId],
) -> Option<(RecipeNodeId, Covers)> {
    shown_by(doc, reader, var, at).map(|shown| (shown.node, shown.covers))
}

/// **What a key names of a family** ([`named_by`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Named {
    /// The members it covers, by their places: one for a member's own key,
    /// and for a shorter one every member of its row, which may have none.
    Members(Vec<u32>),
    /// No member and no row, though each index has a value: a count came
    /// down.
    Gone,
    /// An index has no value there.
    Unsaid,
}

/// **What the key `key` of the family `family` names**, its indices read as
/// `reader`, one member of what reads them, reads them, or as the document
/// does for `None`: the members that it covers
/// ([`pncad::document::key_covers`]).
pub(crate) fn named_by(
    doc: &Doc<ProfileProgram>,
    reader: Option<&KeptMember>,
    family: RecipeNodeId,
    key: &[VarId],
) -> Named {
    let values = key.iter().map(|&index| doc.count_at(index, reader));
    let (Some(values), Some(members)) = (values.collect::<Option<Vec<i64>>>(), doc.members(family))
    else {
        return Named::Unsaid;
    };
    let covers =
        |member: &KeptMember| pncad::document::key_covers(&values, &member.at, |a, b| a == b);
    let covered: Vec<u32> = (0u32..)
        .zip(members)
        .filter(|(_, member)| covers(member))
        .map(|(place, _)| place)
        .collect();
    let reach = doc.node_reach(family);
    let chain = reach.chain().unwrap_or_default();
    // A row with no member in it is there where the outer indices reach it.
    let there = || {
        chain.get(..key.len()).is_some_and(|outer| {
            key.len() < chain.len()
                && doc
                    .member_envs::<f64>(outer)
                    .any(|row| row.is_ok_and(|row| row.at == values))
        })
    };
    if covered.is_empty() && !there() {
        return Named::Gone;
    }
    Named::Members(covered)
}

/// **The members of the family `family` an indexed read by `reader`
/// names**, one per member of `reader` in its member order (one for a
/// reader evaluated once): each member's index values, the read's
/// indices evaluated in that member's environment, found among the
/// family's own ([`named_by`]). A read of one body names one member, by a key
/// as long as the family's.
/// `None` where a count, an index or a member does not evaluate: that
/// read refuses at evaluation, and is taken to read the family whole.
pub(crate) fn members_read(
    doc: &Doc<ProfileProgram>,
    reader: RecipeNodeId,
    family: RecipeNodeId,
    at: &[VarId],
) -> Option<Vec<u32>> {
    let rank = doc.node_reach(family).chain()?.len();
    let position = |reader: Option<&KeptMember>| match named_by(doc, reader, family, at) {
        Named::Members(members) if at.len() == rank => members.first().copied(),
        _ => None,
    };
    if doc.node_reach(reader).chain()?.is_empty() {
        return Some(vec![position(None)?]);
    }
    let readers = doc.members(reader)?.iter();
    readers.map(|reader| position(Some(reader))).collect()
}

/// **The members of the family `family`, by their index values**: one
/// entry per body of its value, in body order, each the values of the
/// indices it reaches in the order an indexed read of it (`xs[i]`)
/// spells them — the enumeration [`members_read`] finds a read's
/// members in. `None` for a node evaluated once, and where a count does
/// not evaluate, which refuses the node at evaluation.
pub fn members_of(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> Option<Vec<Vec<i64>>> {
    let members = doc.members(family)?.iter();
    Some(members.map(|member| member.at.clone()).collect())
}

/// **How many bodies `node` builds**, read off the recipe: a family's
/// members ([`Doc::members`]), one body otherwise, and a split's two halves
/// of each. `None` where a count does not evaluate, which refuses the node
/// at evaluation.
pub(crate) fn body_count(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<u32> {
    let members = u32::try_from(every_member(doc, node)?.len()).ok()?;
    let split = matches!(doc.node(node)?, Node::Split { .. });
    Some(if split { members * 2 } else { members })
}

/// **The reads the node `id` takes bodies by**, each resolved to what
/// it takes ([`taken_by`]), in field order.
pub(crate) fn takes(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<(RecipeNodeId, Covers)> {
    reads(doc, id, |_| true)
        .into_iter()
        .map(|read| (read.node, read.covers))
        .collect()
}

/// **What the value of `id` is made of**, one step down: the entries of a
/// `⊔`, the body a copy copies, a feature's input, each operand of a union
/// or an intersection, and the body a subtract cuts. A tool is read and is
/// not in the result. The one step of every walk that asks what a list or
/// the product holds ([`crate::lists`]).
pub fn made_of(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<ReadBody> {
    reads(doc, id, |seat| !is_tool(seat))
}

/// **What the subtract `id` cuts away**, one step down: its tools; empty for
/// any other node. The other half of [`made_of`].
pub(crate) fn cut_by(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<ReadBody> {
    if matches!(doc.node(id), Some(Node::Subtract { .. })) {
        reads(doc, id, is_tool)
    } else {
        Vec::new()
    }
}

/// Whether `seat` is a subtract's tool.
fn is_tool(seat: pncad::document::OperandSlot) -> bool {
    use pncad::document::OperandSlot;
    matches!(seat, OperandSlot::Cut(_) | OperandSlot::Cuts)
}

/// Each seat of `node` that takes a body's material, with the entry there: one
/// read, or a family spliced in.
fn material_seats(
    node: &Node<ProfileProgram>,
) -> impl Iterator<Item = (pncad::document::OperandSlot, Spell<VarId>)> + '_ {
    let rows = node.operand_rows().into_iter();
    let rows = rows.filter(|&(seat, _)| seatclass::class(seat) == SeatClass::Material);
    rows.map(|(seat, var)| {
        let read = node.body_read(seat).cloned();
        let read = read.unwrap_or_else(|| BodyRead::plain(var));
        let entry = match node.family_read(seat) {
            Some(less) => Spell::less(read, less.to_vec()),
            None => Spell::One(read),
        };
        (seat, entry)
    })
}

/// The entries of the bodies that the feature `node` puts in what it makes: each
/// seat's that takes material, but a subtract's tools.
pub(crate) fn operands(node: &Node<ProfileProgram>) -> impl Iterator<Item = Spell<VarId>> + '_ {
    let seats = material_seats(node).filter(|&(seat, _)| !is_tool(seat));
    seats.map(|(_, entry)| entry)
}

/// The bodies `id` reads at the seats that `of` admits.
fn reads(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    of: impl Fn(pncad::document::OperandSlot) -> bool,
) -> Vec<ReadBody> {
    let Some(node) = doc.node(id) else {
        return Vec::new();
    };
    if let Node::Assemble { members } = node {
        return members
            .entries()
            .iter()
            .filter_map(|entry| crate::lists::shows(doc, id, entry))
            .collect();
    }
    material_seats(node)
        .filter(|&(seat, _)| of(seat))
        .filter_map(|(_, entry)| crate::lists::shows(doc, id, &entry))
        .collect()
}

/// **Whether `node` builds a body the picture can draw**: one of its
/// ports is a body, a family of bodies, or a placement's copy.
pub fn builds_a_body(node: &Node<ProfileProgram>) -> bool {
    node.outputs().iter().any(|port| match port.kind {
        PortKind::Of(kind) => matches!(kind, VarKind::Body | VarKind::Bodies),
        PortKind::Placed => true,
    })
}

/// **Which committed outline `node` is drawn as**, if any — the ONE
/// dispatch [`crate::sketch::committed`] draws by and every display
/// reader of an outline asks ([`draws_an_outline`]), so a new kind of
/// outline added here is drawn, toggled, listed and free-moved at
/// once. It is drawn from its value where that landed, and for a
/// profile or path that failed, as far as it was written
/// (`crate::sketch::StandIn`); whether the picture draws it by default
/// is [`Picture::taken_outlines`]'s.
pub fn outline_kind(node: &Node<ProfileProgram>) -> Option<OutlineKind> {
    if node.is_datum() {
        Some(OutlineKind::Datum)
    } else {
        node.read_as().map(|_| OutlineKind::Steps)
    }
}

/// **A kind of committed outline** ([`outline_kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineKind {
    /// The outline written in steps: a profile's loops, or a path's legs.
    Steps,
    /// A datum's square ([`crate::sketch::ShownDatum`]).
    Datum,
}

/// **Whether `node` is drawn as a committed outline**
/// ([`outline_kind`]): a profile's loops, a path's legs, or a datum's
/// square.
pub fn draws_an_outline(node: &Node<ProfileProgram>) -> bool {
    outline_kind(node).is_some()
}

/// **Whether `node` is a free profile**: a profile drawn on no frame
/// (its [`ProfileProgram::on`] is `None`; IDENTITY DI5's letter), whose
/// numbers are read only against each other (DESIGN
/// `[variables.kinds]`), each construction that reads it lifting it into
/// coordinates of its own, so it stands in no space. Its picture is its
/// own: DI5 keys a free-move frame by it
/// ([`crate::display::FrameKey::Outline`]). A profile drawn on a frame is
/// not one, even where its frame reaches no space (its read stranded):
/// that profile is in no picture a free-move moves. A path is drawn on
/// no frame ever, and is one.
pub fn is_free_outline(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
    crate::sketch::steps_of(doc, node).is_some_and(|(_, program)| program.on.is_none())
}

/// **Whether the picture draws anything of `node`**: a body
/// ([`builds_a_body`]) or an outline ([`draws_an_outline`]) — what a
/// display toggle and a free-move are admitted on
/// ([`crate::display::drawing_check`]).
pub fn draws_something(node: &Node<ProfileProgram>) -> bool {
    builds_a_body(node) || draws_an_outline(node)
}

/// **How the drawn picture differs from the document's default**
/// ([`Picture::showing`]): the bodies the author's toggles show, and
/// the nodes the picture stands before, if any
/// ([`crate::display::DisplayState::set_before`]). Display state, and
/// the third part of the picture's key
/// ([`crate::pickindex::PictureKey`]), compared by both. Shared, so a
/// key and a request carry it cheaply.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    nodes: std::sync::Arc<BTreeSet<RecipeNodeId>>,
    before: std::sync::Arc<BTreeSet<RecipeNodeId>>,
}

impl Shown {
    /// No show: the default picture.
    pub fn none() -> Self {
        Self::default()
    }

    /// The show of `nodes`, standing at the document's end.
    pub fn of(nodes: BTreeSet<RecipeNodeId>) -> Self {
        Self {
            nodes: std::sync::Arc::new(nodes),
            before: std::sync::Arc::default(),
        }
    }

    /// The same show, the picture standing before each of `nodes`
    /// ([`Picture::before`]), or at the document's end for none.
    #[must_use]
    pub fn standing_before(self, nodes: BTreeSet<RecipeNodeId>) -> Self {
        Self {
            before: std::sync::Arc::new(nodes),
            ..self
        }
    }

    /// The nodes shown, in id order.
    pub fn nodes(&self) -> &BTreeSet<RecipeNodeId> {
        &self.nodes
    }

    /// The nodes the picture stands before, none at the document's end.
    pub fn before(&self) -> &BTreeSet<RecipeNodeId> {
        &self.before
    }
}

/// **Whether `run`, a run as far as it has got, has no result for `node`
/// yet.** Never of a whole run, which holds one for every node.
pub fn is_owed(run: &Evaluation<f64>, node: RecipeNodeId) -> bool {
    // Asks only whether the run got to the node, never why it has no value
    matches!(
        run.stand(node),
        Err(pncad::document::NodeStanding::NotAsked { .. })
    )
}

/// **The landed run's standing, as the picture reads it**: the nodes
/// in that run's order it leaves without a value — failed, poisoned
/// through a failure, or never reached. A node added since the run is
/// in no run's order, so it is no such node: the run says nothing of
/// it.
///
/// A function of the run alone, so the picture's key, which names the
/// run's generation ([`crate::pickindex::PictureKey`]), names it too.
/// Shared, so a session hands it to every reader of the picture
/// cheaply.
///
/// A node with no value because it is still being worked out is told from
/// one that has none and will get none ([`Self::awaits`]): what stands in
/// the place of the first is no sign of a failure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunStanding {
    lacking: std::sync::Arc<BTreeSet<RecipeNodeId>>,
    /// Those of `lacking` that are being worked out, or wait to be.
    awaited: std::sync::Arc<BTreeSet<RecipeNodeId>>,
}

impl RunStanding {
    /// No node without a value: what the picture reads before any run
    /// has landed.
    pub fn healthy() -> Self {
        Self::default()
    }

    /// The standing `run` reports.
    pub fn of(run: &Evaluation<f64>) -> Self {
        let lacking = std::sync::Arc::new(
            run.order
                .iter()
                .copied()
                // A family evaluated once per member built, as its members
                // did: it lacks no value a reader reads.
                // standing-read: admitted — `RunStanding::of` asks only whether a node built (a
                // value, or a family evaluated once per member); the graph's re-read moves a
                // standing between failed and poisoned, never to or from a value, and the hover on
                // a stand-in names its reader as the document says it
                .filter(|&node| run.built(node).is_err())
                .collect(),
        );
        Self {
            lacking,
            ..Self::default()
        }
    }

    /// **The standing of a run of `doc` that goes on**, `run` its settled
    /// nodes. A node with no result yet lacks no value where the picture
    /// draws the last body it finished (`pictured`), which is what its
    /// readers read meanwhile; nor where it draws that of a node that takes
    /// this one, directly or through others, whose place that is; nor does a
    /// `⊔`, which is drawn as what it holds, whether it is worked out or
    /// not. Any other is awaited.
    pub fn in_part(
        doc: &Doc<ProfileProgram>,
        run: &Evaluation<f64>,
        pictured: impl Fn(RecipeNodeId) -> bool,
    ) -> Self {
        let mut standing = Self::of(run);
        let mut stood: BTreeSet<RecipeNodeId> = BTreeSet::new();
        // What takes a node comes after it.
        for &node in run.order.iter().rev().filter(|&&node| is_owed(run, node)) {
            if stood.contains(&node) || pictured(node) {
                stood.insert(node);
                stood.extend(takes(doc, node).into_iter().map(|(taken, _)| taken));
            } else if matches!(doc.node(node), Some(Node::Assemble { .. })) {
                stood.insert(node);
            }
        }
        std::sync::Arc::make_mut(&mut standing.lacking)
            .retain(|node| !(is_owed(run, *node) && stood.contains(node)));
        let awaited = (standing.lacking.iter().copied()).filter(|&node| is_owed(run, node));
        standing.awaited = std::sync::Arc::new(awaited.collect());
        standing
    }

    /// This, with each of `nodes` awaited as well.
    #[must_use]
    pub fn awaiting(mut self, nodes: impl IntoIterator<Item = RecipeNodeId>) -> Self {
        for node in nodes {
            std::sync::Arc::make_mut(&mut self.lacking).insert(node);
            std::sync::Arc::make_mut(&mut self.awaited).insert(node);
        }
        self
    }

    /// Whether the run leaves `node` without a value, for now or for good.
    pub fn lacks(&self, node: RecipeNodeId) -> bool {
        self.lacking.contains(&node)
    }

    /// Whether `node` has no value yet, and is being worked out.
    pub fn awaits(&self, node: RecipeNodeId) -> bool {
        self.awaited.contains(&node)
    }
}

/// **A stand-in** (module docs): body `covers` of `node`, drawn because
/// `reader`, which has no value, reads it as a body. One whose reader is
/// being worked out is no stand-in ([`Picture::awaited`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandIn {
    /// The node whose value is drawn.
    pub node: RecipeNodeId,
    /// Which of its bodies the reader reads.
    pub covers: Covers,
    /// The reader with no value it stands in for.
    pub reader: RecipeNodeId,
}

/// **The picture a document draws**, computed once (module docs): every
/// drawing of a body, the product's pieces among them, and which are
/// stand-ins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Every drawing: in document order, each body no operation with a
    /// value reads as a body (a family less the members such a read
    /// takes alone), a `⊔` as its pieces; then the product's pieces no
    /// such drawing is, since the product slot's body is always drawn.
    pub drawn: Vec<Drawn>,
    /// What the product slot reaches, a `⊔` as its pieces: a drawn
    /// body none of these covers is outside the product, and the
    /// picture tints it so.
    pub product: Vec<Drawn>,
    /// Every read as a body by a reader with no value, in document
    /// order: a drawn body one covers is a stand-in, and the picture
    /// marks it so.
    pub stand_ins: Vec<StandIn>,
    /// Every read as a body by a reader that has no value yet
    /// ([`RunStanding::awaits`]): a drawn body one covers stands until the
    /// reader's own comes, and is marked as nothing that failed.
    pub awaited: Vec<StandIn>,
    /// **The profiles and paths the picture leaves out**: each that a
    /// node is built from, at a shape seat (`crate::seatclass`), where
    /// every such node has a value — as a body read as a body is left
    /// out ([`Picture::before`]). A datum is drawn whatever reads it.
    pub taken_outlines: BTreeSet<RecipeNodeId>,
    /// **The profiles and paths drawn for a node built from them that has
    /// no value and none coming**, each with those nodes, in document
    /// order: it stands in for them. One whose readers are only still
    /// being worked out is drawn as itself.
    pub outline_stand_ins: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
}

impl Picture {
    /// The picture `doc` draws, its readers' values `standing`'s.
    pub fn of(doc: &Doc<ProfileProgram>, standing: &RunStanding) -> Self {
        Self::before(doc, standing, &BTreeSet::new())
    }

    /// **The picture `doc` drew before `nodes`**: [`Picture::of`] with
    /// each of them and every node that reads one ([`at_and_after`]) left
    /// out, as readers and as drawings both — what the document showed
    /// before they took over what they read. A pick on it names only
    /// what stands upstream of them, which is what a re-pick of one
    /// of a node's reads may name ([`crate::combine::RepickTool`]).
    ///
    /// A copy left out for what it reads takes its body with it, unless
    /// something else left out read that body too: a body drawn only
    /// through copies is not drawn at its own origin because its copies
    /// are away.
    pub fn before(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        nodes: &BTreeSet<RecipeNodeId>,
    ) -> Self {
        let left_out = &at_and_after(doc, nodes);
        let copy_away = |id: RecipeNodeId| {
            left_out.contains(&id)
                && !nodes.contains(&id)
                && doc.node(id).is_some_and(Node::makes_a_copy)
        };
        let given_back: BTreeSet<RecipeNodeId> = left_out
            .iter()
            .filter(|&&id| !copy_away(id))
            .flat_map(|&id| takes(doc, id))
            .map(|(at, _)| at)
            .collect();
        // Per node: `None` where some read with a value takes it whole,
        // else the bodies such reads take alone; and the same of the
        // reads with no value, which give back what they read.
        let mut taken: BTreeMap<RecipeNodeId, Option<BTreeSet<u32>>> = BTreeMap::new();
        let mut freed: BTreeMap<RecipeNodeId, Option<BTreeSet<u32>>> = BTreeMap::new();
        let mut stand_ins = Vec::new();
        let mut awaited = Vec::new();
        for id in doc.ids() {
            let valued = !standing.lacks(id);
            let away = copy_away(id);
            if left_out.contains(&id) && !(away && valued) {
                continue;
            }
            for (at, covers) in takes(doc, id) {
                if away && given_back.contains(&at) {
                    continue;
                }
                let into = if valued { &mut taken } else { &mut freed };
                let entry = into.entry(at).or_insert_with(|| Some(BTreeSet::new()));
                match (&covers, entry.as_mut()) {
                    (Covers::Only(bodies), Some(held)) => held.extend(bodies),
                    // A family less some of its members.
                    (Covers::AllBut(but), Some(held)) if !but.is_empty() => {
                        match body_count(doc, at) {
                            Some(count) => held.extend(covers.within(count)),
                            None => *entry = None,
                        }
                    }
                    _ => *entry = None,
                }
                if !valued {
                    let of = if standing.awaits(id) {
                        &mut awaited
                    } else {
                        &mut stand_ins
                    };
                    of.push(StandIn {
                        node: at,
                        covers,
                        reader: id,
                    });
                }
            }
        }
        let mut drawn = Vec::new();
        for id in doc.ids() {
            if left_out.contains(&id) || !doc.node(id).is_some_and(builds_a_body) {
                continue;
            }
            let kept = match (taken.get(&id), freed.get(&id)) {
                (Some(_), Some(None)) => Covers::all(),
                (None, _) => Covers::all(),
                (Some(None), None) => continue,
                (Some(None), Some(Some(freed))) if freed.is_empty() => continue,
                (Some(None), Some(Some(freed))) => Covers::Only(freed.clone()),
                (Some(Some(bodies)), freed) => {
                    let bodies: BTreeSet<u32> = bodies
                        .difference(freed.and_then(Option::as_ref).unwrap_or(&BTreeSet::new()))
                        .copied()
                        .collect();
                    // Every body read alone is the node read whole.
                    if body_count(doc, id)
                        .is_some_and(|count| (0..count).all(|body| bodies.contains(&body)))
                    {
                        continue;
                    }
                    Covers::AllBut(bodies)
                }
            };
            pieces(doc, standing, id, kept, &mut Vec::new(), &mut drawn);
        }
        let mut product = product_of(doc, standing);
        product.retain(|piece| !piece.of_any(left_out));
        let (taken_outlines, outline_stand_ins) = taken_outlines(doc, standing, left_out);
        let mut picture = Self {
            drawn,
            product: Vec::new(),
            stand_ins,
            awaited,
            taken_outlines,
            outline_stand_ins,
        };
        // The product slot's body is in the picture whatever reads it.
        picture.draw(product.iter().cloned());
        picture.product = product;
        picture
    }

    /// **The picture `doc` draws with `shown` drawn too**: [`Picture::of`],
    /// or [`Picture::before`] the nodes `shown` stands before, covers and
    /// all, and every body of a node `shown` names drawn whole where it
    /// stands, a `⊔` as its pieces — an operand a boolean took over, a
    /// fillet's input, a piece of a hidden `⊔` drawn on its own. A show
    /// of a node the picture stands before or after draws nothing. What
    /// a show adds is the picture's only: the product is the document's.
    pub fn showing(doc: &Doc<ProfileProgram>, standing: &RunStanding, shown: &Shown) -> Self {
        let left_out = at_and_after(doc, shown.before());
        let mut picture = Self::before(doc, standing, shown.before());
        for &node in shown.nodes() {
            if left_out.contains(&node) || !doc.node(node).is_some_and(builds_a_body) {
                continue;
            }
            let mut added = Vec::new();
            pieces(
                doc,
                standing,
                node,
                Covers::all(),
                &mut Vec::new(),
                &mut added,
            );
            picture.draw(added);
        }
        picture
    }

    /// Add `drawings`, each one the picture does not already hold: a
    /// drawing is drawn once however many reasons draw it.
    fn draw(&mut self, drawings: impl IntoIterator<Item = Drawn>) {
        for drawn in drawings {
            if !self.drawn.contains(&drawn) {
                self.drawn.push(drawn);
            }
        }
    }

    /// **Whether a drawing is of `node`'s body**: the body itself, or
    /// for a `⊔` one of its pieces.
    pub fn draws_node(&self, node: RecipeNodeId) -> bool {
        self.drawn.iter().any(|drawn| drawn.of_node(node))
    }

    /// **The spaces the picture shows** (DI5; D10 `[placement.spaces]`):
    /// the world, and every space that holds a drawn body, read off the
    /// recipe ([`Doc::node_space`]).
    pub fn shown_spaces(&self, doc: &Doc<ProfileProgram>) -> BTreeSet<VarId> {
        self.drawn
            .iter()
            .filter_map(|drawn| doc.node_space(drawn.node))
            .chain([VarId::WORLD])
            .collect()
    }

    /// The nodes some body of which is drawn, in document order, each
    /// once.
    pub fn nodes(&self) -> Vec<RecipeNodeId> {
        let mut seen = BTreeSet::new();
        self.drawn
            .iter()
            .map(|drawn| drawn.node)
            .filter(|&node| seen.insert(node))
            .collect()
    }

    /// Whether some body of `node` is drawn.
    pub fn is_drawn(&self, node: RecipeNodeId) -> bool {
        self.drawn.iter().any(|drawn| drawn.node == node)
    }

    /// Whether body `body` of `node` is drawn and the product does not
    /// reach it, nor will, through a reader that has no value yet: such a
    /// body keeps the shade of what it is drawn for.
    pub fn is_outside(&self, node: RecipeNodeId, body: u32) -> bool {
        let mut seen = BTreeSet::new();
        let mut next: Vec<RecipeNodeId> = self.awaited_by(node, body);
        while let Some(reader) = next.pop() {
            if self.product.iter().any(|piece| piece.of_node(reader)) {
                return false;
            }
            if seen.insert(reader) {
                next.extend(
                    (self.awaited.iter())
                        .filter(|read| read.node == reader)
                        .map(|read| read.reader),
                );
            }
        }
        !self.product.iter().any(|piece| piece.draws(node, body))
    }

    /// **The readers with no value body `body` of `node` stands in for**,
    /// in document order, each once; empty for a body no such reader
    /// reads.
    pub fn stands_in_for(&self, node: RecipeNodeId, body: u32) -> Vec<RecipeNodeId> {
        readers_of(&self.stand_ins, node, body)
    }

    /// **The readers with no value yet that body `body` of `node` is drawn
    /// for** ([`Self::awaited`]), as [`Self::stands_in_for`].
    pub fn awaited_by(&self, node: RecipeNodeId, body: u32) -> Vec<RecipeNodeId> {
        readers_of(&self.awaited, node, body)
    }

    /// **Which bodies of `node` the drawings cover**, by body index, or
    /// `None` for every body of its value: a node drawn whole, or one
    /// whose bodies the recipe does not count ([`body_count`]), which
    /// is then built whole and narrowed by [`Drawn::draws`].
    pub fn indices(&self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<Vec<u32>> {
        let mut indices = BTreeSet::new();
        for covers in self
            .drawn
            .iter()
            .filter(|d| d.node == node)
            .map(|d| &d.covers)
        {
            match covers {
                Covers::Only(bodies) => indices.extend(bodies),
                Covers::AllBut(taken) if taken.is_empty() => return None,
                Covers::AllBut(taken) => {
                    indices.extend((0..body_count(doc, node)?).filter(|k| !taken.contains(k)));
                }
            }
        }
        Some(indices.into_iter().collect())
    }
}

/// **The profiles and paths a node left in is built from**, split as
/// [`Picture::taken_outlines`] and [`Picture::outline_stand_ins`]:
/// taken where every such node has a value, standing in where one has
/// none and is not being worked out. A node `left_out` reads none.
fn taken_outlines(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    left_out: &BTreeSet<RecipeNodeId>,
) -> (
    BTreeSet<RecipeNodeId>,
    BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
) {
    let index = doc.read_index();
    let mut taken = BTreeSet::new();
    let mut stands_in = BTreeMap::new();
    for node in doc.ids() {
        let steps = doc.node(node).and_then(outline_kind) == Some(OutlineKind::Steps);
        if !steps || left_out.contains(&node) {
            continue;
        }
        let mut readers = (index.read_by(node).iter())
            .filter(|&&(reader, seat)| {
                seatclass::class(seat) == SeatClass::Shape && !left_out.contains(&reader)
            })
            .map(|&(reader, _)| reader)
            .peekable();
        if readers.peek().is_none() {
            continue;
        }
        let mut lacking: Vec<RecipeNodeId> = readers.filter(|&r| standing.lacks(r)).collect();
        if lacking.is_empty() {
            taken.insert(node);
            continue;
        }
        lacking.retain(|&reader| !standing.awaits(reader));
        lacking.dedup();
        if !lacking.is_empty() {
            stands_in.insert(node, lacking);
        }
    }
    (taken, stands_in)
}

/// The readers in `reads` of body `body` of `node`, each once.
fn readers_of(reads: &[StandIn], node: RecipeNodeId, body: u32) -> Vec<RecipeNodeId> {
    let mut readers = Vec::new();
    for read in reads {
        if read.node == node && read.covers.covers(body) && !readers.contains(&read.reader) {
            readers.push(read.reader);
        }
    }
    readers
}

/// **The bodies the picture draws** ([`Picture::of`]'s drawings).
pub fn drawn_bodies(doc: &Doc<ProfileProgram>, standing: &RunStanding) -> Vec<Drawn> {
    Picture::of(doc, standing).drawn
}

/// **What the product slot reaches**, a `⊔` that has a value as its
/// pieces ([`pieces`]).
fn product_of(doc: &Doc<ProfileProgram>, standing: &RunStanding) -> Vec<Drawn> {
    let mut product = Vec::new();
    if let Some(var) = doc.product()
        && let Some((node, covers)) = taken_by(doc, RecipeNodeId::WORLD, var, &[])
    {
        pieces(doc, standing, node, covers, &mut Vec::new(), &mut product);
    }
    product
}

/// **`node`'s `covers`, drawn**: as itself, or for a `⊔` that has a
/// value as each operand it reads, taken as the read takes it, `within`
/// naming the `⊔`s around it. A `⊔` with no value is drawn as itself,
/// which draws nothing: its operands are drawn on their own, as the
/// stand-ins of a reader with no value.
fn pieces(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
    covers: Covers,
    within: &mut Vec<RecipeNodeId>,
    out: &mut Vec<Drawn>,
) {
    if matches!(doc.node(node), Some(Node::Assemble { .. }))
        && !standing.lacks(node)
        && !within.contains(&node)
    {
        within.push(node);
        for (operand, taken) in takes(doc, node) {
            pieces(doc, standing, operand, taken, within, out);
        }
        within.pop();
    } else {
        out.push(Drawn {
            node,
            covers,
            within: within.clone(),
        });
    }
}

/// **Each of `nodes` and every node that reads one**, directly or
/// through another — what [`Picture::before`] leaves out. A node `doc`
/// does not hold adds nothing.
///
/// The relation is [`Doc::upstream`]'s, the edges a node is scheduled
/// by, which is the one the slot door's cycle check walks
/// (`EditError::WouldCycle`): a node outside this set is exactly one a
/// read of theirs may reach without a cycle. It is not
/// [`crate::graph::RecipeGraph::downstream_cone`]'s, though it walks
/// with the same [`crate::graph::cone`]: the recipe graph holds boxes
/// only (no space or world node to pass through), adds the definer of
/// a space a seat reads as an arrow, and is built with every box's row
/// from an evaluation and the part files.
pub fn at_and_after<'n>(
    doc: &Doc<ProfileProgram>,
    nodes: impl IntoIterator<Item = &'n RecipeNodeId>,
) -> BTreeSet<RecipeNodeId> {
    let mut held = nodes
        .into_iter()
        .copied()
        .filter(|&node| doc.node(node).is_some())
        .peekable();
    if held.peek().is_none() {
        return BTreeSet::new();
    }
    let mut readers: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = BTreeMap::new();
    for id in doc.ids() {
        for read in doc.upstream(id) {
            readers.entry(read).or_default().push(id);
        }
    }
    held.flat_map(|node| {
        let mut after =
            crate::graph::cone(node, |at| readers.get(&at).cloned().unwrap_or_default());
        after.insert(node);
        after
    })
    .collect()
}

/// **The spaces the picture shows** ([`Picture::shown_spaces`]).
pub fn shown_spaces(doc: &Doc<ProfileProgram>, standing: &RunStanding) -> BTreeSet<VarId> {
    Picture::of(doc, standing).shown_spaces(doc)
}

/// **The nodes the picture draws some body of** ([`Picture::nodes`]).
pub fn drawn_nodes(doc: &Doc<ProfileProgram>, standing: &RunStanding) -> Vec<RecipeNodeId> {
    Picture::of(doc, standing).nodes()
}

/// **Whether the picture draws some body of `node`** ([`Picture::is_drawn`]).
pub fn is_drawn(doc: &Doc<ProfileProgram>, standing: &RunStanding, node: RecipeNodeId) -> bool {
    Picture::of(doc, standing).is_drawn(node)
}

/// **What a copy's body copies**: the source the placement reads
/// (VARIABLES VR4), the operation defining the body it reads and the
/// port, and the body of that operation's value its body `body` is a
/// copy of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    /// The source read, which the mate `on` sides select in
    /// (`bracket.top`).
    pub var: VarId,
    /// The body it reads, down any sources it reads: a body, or a family
    /// for a member read.
    pub body_var: VarId,
    /// The operation defining it.
    pub operation: RecipeNodeId,
    /// Its port.
    pub port: u8,
    /// The body of the operation's value copied: the member an indexed
    /// read names, the member of a family copied whole, the port's
    /// body otherwise.
    pub body: u32,
    /// Whether the read names members of a family (`xs[i]`).
    pub member: bool,
}

/// **The one copy-to-body door**: what body `body` of `node` copies,
/// where `node` is a `Place`, wherever its target stands (D10
/// `[placement.placement]`: each placement is a copy of its own);
/// `None` for any other node. A seat never reads through it: a pick on
/// a copy seats the copy. It is the way from a copy to its original
/// body, for the placement editor's `on` side and
/// the re-point offer.
pub fn copy_source(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: u32) -> Option<Source> {
    let Some(Node::Place { source, .. }) = doc.node(node) else {
        return None;
    };
    let read = doc.through_sources(source.read);
    let (operation, port) = doc.defined_by(read.read)?;
    let at = if source.is_indexed() {
        &source.at
    } else {
        &read.at
    };
    let member = !at.is_empty();
    let body = if !member && doc.node_reach(operation).is_none() {
        u32::from(port)
    } else {
        let of = if member {
            let members = members_read(doc, node, operation, at)?;
            *members
                .get(usize::try_from(body).ok()?)
                .or(members.first())?
        } else {
            body
        };
        // The member's half that the source reads.
        if matches!(doc.node(operation), Some(Node::Split { .. })) {
            half_body(of, port)
        } else {
            of
        }
    };
    Some(Source {
        var: source.read,
        body_var: read.read,
        operation,
        port,
        body,
        member,
    })
}

/// **The `⊔` whose copy `placement` is**, where it places one: a group of
/// bodies placed as one body.
pub fn group_copied(doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> Option<RecipeNodeId> {
    copy_source(doc, placement, 0)
        .map(|source| source.operation)
        .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })))
}

/// **The placements a pick on `node` of the entity `name` stands
/// through**, the picked piece's own first and the copy drawn last. A
/// piece of a placed `⊔` carries the `⊔`'s name for it, which says the
/// member ([`pncad::document::member_reading`], A11's walk), so the walk
/// goes from the group's placement to the member's, and on through a
/// member that is itself a placed `⊔`. A `⊔` read by a `⊔` with no
/// placement between adds none: it moves nothing. A member that repeats
/// is its pattern's one placement, and a member that is no copy, native
/// to the group's space, adds none. A copy of anything else is one
/// placement, and a node that is no copy, none.
pub fn placements_through(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    name: Option<&pncad::prelude::StableName>,
) -> Vec<RecipeNodeId> {
    let copies = |at: RecipeNodeId| doc.node(at).is_some_and(Node::makes_a_copy);
    let mut through: Vec<RecipeNodeId> = copies(node).then_some(node).into_iter().collect();
    let mut next = name.map(|name| pncad::document::SitedRef::new(node, name.clone()));
    while let Some(head) = next.take() {
        let Some((member, inner)) = pncad::document::member_reading(doc, &head) else {
            break;
        };
        let at = member.instance;
        if !copies(at) {
            break;
        }
        if !through.contains(&at) {
            through.push(at);
        }
        next = group_copied(doc, at).map(|group| pncad::document::SitedRef::new(group, inner));
    }
    through.reverse();
    through
}

/// The `⊔`s that read `node`, in document order.
pub(crate) fn groups_over(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> impl Iterator<Item = RecipeNodeId> + '_ {
    doc.ids().into_iter().filter(move |&id| {
        matches!(doc.node(id), Some(Node::Assemble { .. }))
            && takes(doc, id).iter().any(|&(read, _)| read == node)
    })
}

/// **The `⊔`s that hide `placement`'s copy in its own space**: each that
/// reads the copy and that some placement copies, itself or as a `⊔`
/// reads it, so the picture draws the group where it is placed and not
/// the copy where it stands. The picture standing before them all
/// ([`Picture::before`]) draws the copy, and what stands beside it, in
/// their space.
pub fn hiding_groups(doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    groups_over(doc, placement)
        .filter(|&group| !carried_through(doc, group).is_empty() || is_placed(doc, group))
        .collect()
}

fn is_placed(doc: &Doc<ProfileProgram>, group: RecipeNodeId) -> bool {
    !doc.placements_of(group).is_empty()
}

/// **Every way `node`'s body is carried into the picture by the groups it
/// is in**: the placements of the `⊔`s that read it, innermost first,
/// the last one's copy the drawing. A `⊔` read by a `⊔` with no placement
/// between adds none, as [`placements_through`] counts them. Empty for a
/// node in no placed group.
pub fn carried_through(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<Vec<RecipeNodeId>> {
    let mut ways = Vec::new();
    for group in groups_over(doc, node) {
        for placed in doc.placements_of(group) {
            let further = carried_through(doc, placed);
            if further.is_empty() {
                ways.push(vec![placed]);
            }
            for way in further {
                ways.push(core::iter::once(placed).chain(way).collect());
            }
        }
        ways.extend(carried_through(doc, group));
    }
    ways
}

/// **Whether `placement` repeats its source**: it reaches an index its
/// source does not, so it is a pattern's family and its values are the
/// pattern's rule.
pub fn repeats(doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> bool {
    doc.repeats_source(placement)
}

/// **The body `node` stands on, where the picture draws it**: the body
/// whose face the profile it is swept from is drawn on
/// ([`pncad::document::DrawnOn`]), or, where something with one body has
/// been made of that body since (a fillet, a union), what was made of it
/// last. What was cut with it holds none of it ([`seatclass::keeps_matter`]),
/// and a copy placed of it is another body, so neither is what was made of it.
///
/// `None` wherever that body is not itself drawn ([`Picture::of`]): it is
/// drawn as its copies, or went into something through a copy, or was cut
/// away, or `standing` leaves it without a value. The picture asked is the
/// document's, whatever the person shows or hides over it: a body hidden to
/// see behind it is still there to be joined, and one shown inside a union
/// is still in that union.
///
/// `None` too for a node swept from no profile on a face, for one member of
/// a family (the read does not say which drawn body it is), where the body
/// went into several things or into one that leaves several, and where it
/// is in `node` or in something made of `node` already.
pub fn stands_on(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
) -> Option<crate::nodes::DrawnBody> {
    let rows = |at: RecipeNodeId, of: fn(pncad::document::OperandSlot) -> bool| {
        doc.node(at)
            .into_iter()
            .flat_map(Node::operand_rows)
            .filter(move |&(seat, _)| of(seat))
            .flat_map(|(_, var)| doc.read_ports(var))
    };
    let on =
        rows(node, |seat| seatclass::class(seat) == SeatClass::Shape).find_map(|(shape, _)| {
            match doc.node(shape) {
                Some(Node::Profile(profile)) => profile.on.as_ref(),
                _ => None,
            }
        })?;
    let VarDef::Pose(pncad::document::pose::PoseDef::FaceChart { face, .. }) =
        doc.var(on.frame)?.def()
    else {
        return None;
    };
    let VarDef::Select(face) = doc.var(*face)?.def() else {
        return None;
    };
    if face.body.is_indexed() {
        return None;
    }
    let [mut under] = doc.read_ports(face.body.read)[..] else {
        return None;
    };
    // What each made is downstream of what it read, so the walk ends.
    loop {
        let made: BTreeSet<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| doc.node(id).is_some_and(|at| !at.makes_a_copy()))
            .filter(|&id| rows(id, seatclass::keeps_matter).any(|read| read == under))
            .collect();
        match made.into_iter().collect::<Vec<_>>()[..] {
            [] => break,
            [only] => {
                let body = doc.read_of_node(only)?;
                if doc.var(body)?.kind() != VarKind::Body {
                    return None;
                }
                under = doc.defined_by(body)?;
            }
            _ => return None,
        }
    }
    let (at, port) = under;
    let body = u32::from(port);
    let drawn = !standing.lacks(at)
        && Picture::of(doc, standing)
            .drawn
            .iter()
            .any(|drawn| drawn.draws(at, body));
    (drawn && !at_and_after(doc, [&node]).contains(&at))
        .then(|| crate::nodes::DrawnBody::new(at, body))
}

/// **What `node` is built on**: everything it reads as a body, at any
/// depth and in no order — down the [`SeatClass::Material`] seats
/// alone — the walk stopping at each copy it reaches ([`copy_source`]).
/// One rule for both questions (Ev, PR 6917): the copies reached answer
/// "built on a copy" ([`built_on_copy`]) and the outputs read answer
/// "built on bodies" ([`repoint_offer`]), and "a body built from
/// nothing" counts only bodies read as bodies, the same rule applied
/// once. A body that reaches `B` or a copy `C` only through a plane, a
/// frame or another reference reads neither as a body: a mirror whose
/// plane is picked on `B` is built on no `B`, and an extrude of a
/// profile drawn on `C`'s face on no `C`.
struct BuiltOn {
    /// The copies read as bodies.
    copies: BTreeSet<RecipeNodeId>,
    /// Every output read as a body other than through a copy, a copy's
    /// own included, as its operation and port.
    bodies: BTreeSet<(RecipeNodeId, u8)>,
    /// Whether a body that reads no body (an extrude, a revolve) is read
    /// other than through a copy.
    from_nothing: bool,
}

impl BuiltOn {
    /// The copy the node is built on ([`built_on_copy`]): the one minted
    /// first, where it reaches no body other than through a copy.
    fn copy(&self) -> Option<RecipeNodeId> {
        if self.from_nothing {
            return None;
        }
        self.copies.first().copied()
    }
}

/// [`BuiltOn`] of `node`.
fn built_on(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> BuiltOn {
    let mut built = BuiltOn {
        copies: BTreeSet::new(),
        bodies: BTreeSet::new(),
        from_nothing: false,
    };
    let mut seen = BTreeSet::from([node]);
    let mut next = vec![node];
    while let Some(at) = next.pop() {
        let reads: Vec<(RecipeNodeId, u8)> = doc
            .node(at)
            .into_iter()
            .flat_map(Node::operand_rows)
            .filter(|&(seat, _)| seatclass::class(seat) == SeatClass::Material)
            .flat_map(|(_, var)| doc.read_ports(var))
            .collect();
        built.from_nothing |= reads.is_empty() && at != node;
        for (read, port) in reads {
            built.bodies.insert((read, port));
            if copy_source(doc, read, 0).is_some() {
                built.copies.insert(read);
            } else if seen.insert(read) {
                next.push(read);
            }
        }
    }
    built
}

/// **The placed copy `node` is built on, and that copy's original
/// body** (Ev, PR 6353: a feature picked on a copy belongs to that
/// placed copy, with an easy way to the original body).
///
/// Read off what `node` is built on ([`built_on`]), which reads bodies
/// as bodies only. `node` is built on a copy where it reads at least one
/// copy as a body and reads no other body other than through a copy —
/// `fillet(C)`, `chamfer(fillet(C))`, `C ∪ mirror(C)`, a boss placed
/// on `C` and fused with it (the boss a copy of its own extrude, a
/// member of the union with `C`). A body that reaches `C` only through a plane
/// or a frame — a mirror of another body whose plane is picked on `C`,
/// an extrude of a profile drawn on `C`'s face — is not on `C`. `∪[B, C]`, which reads the body `B` as
/// well as a copy of it, is built on no copy, whichever operand comes
/// first: it is built on `B`, and offers `B`'s re-point. Where several
/// copies are reached, the answer is the one minted first. The original
/// is the body at the end of that copy's copies ([`original_of`]).
///
/// A profile reads no body as a body — one on its own plane stands
/// where what places it puts it, and one drawn on a face reads that face
/// as a frame alone — so a profile is asked of the bodies made from it
/// ([`copy_downstream_of`]).
/// `None` for a placement itself, and for a node built on no copy.
pub fn built_on_copy(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Option<(RecipeNodeId, RecipeNodeId)> {
    match doc.node(node)? {
        placement if placement.bundle().is_some() => return None,
        Node::Profile(_) | Node::Path(_) => return copy_downstream_of(doc, node),
        _ => {}
    }
    copy_of_walk(doc, &built_on(doc, node))
}

/// [`built_on_copy`] off a walk already taken.
fn copy_of_walk(
    doc: &Doc<ProfileProgram>,
    built: &BuiltOn,
) -> Option<(RecipeNodeId, RecipeNodeId)> {
    let copy = built.copy()?;
    Some((copy, original_of(doc, copy)))
}

/// **What a node says about placements**: the placed copy it is, or is
/// built on ([`built_on_copy`]), or else the re-point it offers
/// ([`repoint_offer`]) — the two read off one walk ([`built_on`]).
#[derive(Debug, Clone, PartialEq)]
pub enum PlacementReading {
    /// On the placed copy `copy` (`node` itself where it is one), whose
    /// original body is `original`.
    OnCopy {
        /// The placed copy.
        copy: RecipeNodeId,
        /// Its original body ([`original_of`]).
        original: RecipeNodeId,
    },
    /// Built on no copy, offering the re-point.
    Offer(RepointOffer),
}

/// [`PlacementReading`] of `node`; `None` where it says nothing.
pub fn placement_reading(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
    tol: pncad::geom_core::Tol,
) -> Option<PlacementReading> {
    let on_copy = |(copy, original)| PlacementReading::OnCopy { copy, original };
    if copy_source(doc, node, 0).is_some() {
        return Some(on_copy((node, original_of(doc, node))));
    }
    match doc.node(node)? {
        placement if placement.bundle().is_some() => None,
        Node::Profile(_) | Node::Path(_) => {
            copy_downstream_of(doc, node).map(on_copy).or_else(|| {
                repoint_offer_on(doc, standing, node, None, tol).map(PlacementReading::Offer)
            })
        }
        _ => {
            let built = built_on(doc, node);
            match copy_of_walk(doc, &built) {
                Some(copy) => Some(on_copy(copy)),
                None => repoint_offer_on(doc, standing, node, Some(built), tol)
                    .map(PlacementReading::Offer),
            }
        }
    }
}

/// **The copy a profile's sketch is built on**: among the nodes made
/// from `profile` at any depth, those built on a copy ([`built_on_copy`])
/// — the union a boss placed on a copy's face fuses into the copy — the copy
/// minted first; `None` where none is.
fn copy_downstream_of(
    doc: &Doc<ProfileProgram>,
    profile: RecipeNodeId,
) -> Option<(RecipeNodeId, RecipeNodeId)> {
    let mut made = BTreeSet::from([profile]);
    loop {
        let more: Vec<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|id| !made.contains(id))
            .filter(|&id| doc.upstream(id).iter().any(|at| made.contains(at)))
            .collect();
        if more.is_empty() {
            break;
        }
        made.extend(more);
    }
    made.into_iter()
        .filter(|&id| id != profile && !matches!(doc.node(id), Some(Node::Place { .. })))
        .filter_map(|id| built_on_copy(doc, id))
        .min()
}

/// **The sources a re-point of `body` onto `onto` offers to redefine**
/// (VARIABLES VR4): each source whose definition reads `body` directly
/// and some placement reads, with the placements it re-points — every
/// placement reading it, through a source defined as a read of it too
/// (`spare = bracket` follows `bracket` and is no row of its own). A row
/// is one the action lands: each is asked the re-point's own checks
/// (`session::repoint_refusal`, which `SessionOp::RepointPlacements`
/// asks before its takeover), the takeover's first edit (`bracket =
/// onto`) through the definition door included, with the load's own
/// whole-document check behind it — so a cycle through `onto`, a member
/// left reading a member of no family or of another rank, a pattern left
/// repeating a family, and a pick the re-point would strand are all no
/// row. The one list the offer names and the action writes
/// ([`repoint_offer`], `SessionOp::RepointPlacements`); the properties
/// pane reads it once per document change
/// (`session::DocSession::placement_offers`).
pub fn repoint_targets(
    doc: &Doc<ProfileProgram>,
    body: VarId,
    onto: RecipeNodeId,
    tol: pncad::geom_core::Tol,
) -> Vec<RepointRow> {
    doc.sources_of(body)
        .into_iter()
        .filter(|&source| doc.source(source).is_some_and(|read| !read.is_indexed()))
        .filter_map(|source| {
            let placements = doc.placements_of_var(source);
            (!placements.is_empty() && repoint_check(doc, source, onto, tol).is_ok()).then_some(
                RepointRow {
                    body,
                    source,
                    placements,
                },
            )
        })
        .collect()
}

/// **Whether the re-point of `source` onto `onto` lands**, or why not:
/// the action's own checks, its takeover's first edit included
/// (`session::repoint_refusal`), asked of `doc`. The one check every
/// re-point button reads: the offer's rows ([`repoint_targets`]), and
/// the source and "copy of" rows (`frame::repoint_button`).
///
/// # Errors
///
/// The refusal [`crate::session::SessionOp::RepointPlacements`] would
/// land with.
pub fn repoint_check(
    doc: &Doc<ProfileProgram>,
    source: VarId,
    onto: RecipeNodeId,
    tol: pncad::geom_core::Tol,
) -> Result<(), crate::session::Refusal> {
    crate::session::repoint_refusal(doc, source, &Operand::Node(onto), tol).map(drop)
}

/// **The source a Place of `body` shares** (VARIABLES VR4): `body` itself
/// where it reads a source; else the one source whose definition reads
/// it; `Ok(None)` where none does, and the placement mints one of its
/// own. Several answer `Err`, each in id order, for the person to choose
/// among.
pub fn source_to_place(
    doc: &Doc<ProfileProgram>,
    body: &Operand,
) -> Result<Option<VarId>, Vec<VarId>> {
    let Some(var) = read_var(doc, body) else {
        return Ok(None);
    };
    if doc.source(var).is_some() {
        return Ok(Some(var));
    }
    match doc.sources_of(var).as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        several => Err(several.to_vec()),
    }
}

/// **What a Place of `body` asks the person first** (VARIABLES VR4; the
/// placement editor's [`crate::placement::PlaceAsk`]): a name where the one
/// source it shares is anonymous and read already (VR2); a choice where
/// several sources read the body; nothing otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceAsks {
    /// Nothing: the Place mints a source, or shares a named one.
    Nothing,
    /// The name of the anonymous source it shares.
    Name(VarId),
    /// Which of these sources it shares.
    Source(Vec<VarId>),
}

/// [`PlaceAsks`] of a Place of `body`.
pub fn place_asks(doc: &Doc<ProfileProgram>, body: &Operand) -> PlaceAsks {
    match source_to_place(doc, body) {
        Err(sources) => PlaceAsks::Source(sources),
        Ok(Some(source))
            if doc.var_name(source).is_none() && !doc.placements_of_var(source).is_empty() =>
        {
            PlaceAsks::Name(source)
        }
        Ok(_) => PlaceAsks::Nothing,
    }
}

/// **One source a re-point offers to redefine**, and the placements that
/// read it ([`repoint_targets`]): one button of the offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepointRow {
    /// The body the source reads, which the node offering is built on.
    pub body: VarId,
    /// The source redefined: named (`bracket`), or the anonymous source
    /// of its one placement.
    pub source: VarId,
    /// The placements reading it, in document order.
    pub placements: Vec<RecipeNodeId>,
}

/// **What re-pointing placements onto `node` would redefine** (Ev, PR
/// 6353, PR 6581 and PR 6915: a body built on a body that placements
/// read through a source offers, as one explicit step per source, to
/// redefine that source onto it, `bracket = F`). The offer is a reading
/// of the document, not a question: it stands on every drawn body that
/// reads, at any depth, as a body ([`built_on`]), one a source places,
/// for as long as that is true, and nothing records a decline. Each body
/// it reads as a body other than through a copy, a copy it reads
/// included, answers its rows ([`repoint_targets`]), so a cut `B − T`
/// offers the sources of `B` and of `T` alike, and a mirror whose plane
/// is picked on `B` offers nothing for `B`.
///
/// `None` for a placement, for a node the picture does not draw, itself
/// or as a `⊔`'s pieces (an intermediate body: a mirror's image its
/// union reads), for one built on a copy ([`built_on_copy`]: it belongs
/// to that copy alone), for a node with no one body output, and where
/// nothing is left to re-point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepointOffer {
    /// One row per source, in id order.
    pub rows: Vec<RepointRow>,
}

/// [`RepointOffer`] for `node`.
pub fn repoint_offer(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
    tol: pncad::geom_core::Tol,
) -> Option<RepointOffer> {
    repoint_offer_on(doc, standing, node, None, tol)
}

/// [`repoint_offer`], with `node`'s walk where it is already taken.
fn repoint_offer_on(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
    built: Option<BuiltOn>,
    tol: pncad::geom_core::Tol,
) -> Option<RepointOffer> {
    if doc.node(node)?.bundle().is_some()
        || !Picture::of(doc, standing)
            .drawn
            .iter()
            .any(|drawn| drawn.of_node(node))
    {
        return None;
    }
    let onto = doc.read_of_node(node)?;
    if doc.var(onto)?.kind() != VarKind::Body {
        return None;
    }
    let built = built.unwrap_or_else(|| built_on(doc, node));
    if built.copy().is_some() {
        return None;
    }
    let mut rows: Vec<RepointRow> = built
        .bodies
        .into_iter()
        .filter_map(|(read, port)| doc.output(read, port))
        .collect::<BTreeSet<VarId>>()
        .into_iter()
        .flat_map(|body| repoint_targets(doc, body, node, tol))
        .collect();
    rows.sort_by_key(|row| row.source);
    (!rows.is_empty()).then_some(RepointOffer { rows })
}

/// **The drawn body a read is**: the operation defining `var`, and its
/// port as the body's index in that operation's value — a split's
/// second half is its node's body 1. `None` for a variable no operation
/// defines: a placement's piece ([`Doc::pick`]) is a piece of a copy,
/// whose index among the bodies the copy draws the read does not say.
pub fn read_body(doc: &Doc<ProfileProgram>, var: VarId) -> Option<crate::nodes::DrawnBody> {
    let (operation, port) = doc.defined_by(var)?;
    Some(crate::nodes::DrawnBody::new(operation, u32::from(port)))
}

/// **The original body of `node`**: down the copies `node` is a copy of
/// ([`copy_source`]) — a member copy through its family — to the first
/// body that is no copy; any other node as it is. The way from a copy to
/// its body, which a finding on a copy selects and the pane's "Go to the
/// original body" names. Each step reads a source upstream of the copy,
/// so the walk ends.
pub fn original_of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> RecipeNodeId {
    let mut at = node;
    while let Some(source) = copy_source(doc, at, 0) {
        at = source.operation;
    }
    at
}

/// **The read a seat takes for a pick on `node`**: `node` itself with
/// the output a viewport pick hit (`body`) — a pick on a copy seats the
/// copy (Ev, PR 6353). The port is kept only for an operation that
/// defines several outputs (a split's halves); one with a single output
/// is read by naming it alone.
pub fn seat_read(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: Option<u32>,
) -> (RecipeNodeId, Option<u8>) {
    let port = body.and_then(|body| port_of_body(doc, node, body));
    (node, port.filter(|_| names_a_port(doc, node)))
}

/// **The member a pick on body `body` of `node` reaches**: the node the
/// seat reads ([`seat_read`]: a pick on a copy seats the copy) and the
/// index values of the member of it drawn there ([`members_of`]). `None`
/// where the seat's read is evaluated once.
pub fn seat_member(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: u32,
) -> Option<(RecipeNodeId, Vec<i64>)> {
    let (family, _) = seat_read(doc, node, Some(body));
    let place = member_of_body(doc, family, body);
    let at = members_of(doc, family)?
        .into_iter()
        .nth(usize::try_from(place).ok()?)?;
    Some((family, at))
}

/// **Whether a read of `node` names its port**: only where the node
/// holds several outputs — the document's own rule for a read naming a
/// node alone (`Doc::read_of_node`), under which a construction's space
/// is no second output. The one naming rule [`seat_read`] and
/// [`body_read`] share.
fn names_a_port(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
    doc.read_of_node(node).is_none() && !doc.outputs(node).is_empty()
}

/// **The output `read` names**: its operation, and the port where the
/// read names one. `None` for a selection, which is no output, and for
/// a variable the document does not define.
pub fn read_output(
    doc: &Doc<ProfileProgram>,
    read: &Operand,
) -> Option<(RecipeNodeId, Option<u8>)> {
    let defined = |var: VarId| {
        doc.var(var)?
            .def()
            .output()
            .map(|(node, port)| (node, Some(port)))
    };
    match read {
        Operand::Node(node) => Some((*node, None)),
        Operand::Output { node, port } => Some((*node, Some(*port))),
        Operand::Var(var) => defined(*var),
        Operand::Name(name) => defined(doc.var_named(name.as_str())?),
        Operand::Select { .. }
        | Operand::Pose(_)
        | Operand::Pose2(_)
        | Operand::Pick { .. }
        | Operand::Source(_) => None,
    }
}

/// **The placements reading the body `read` names**: a node
/// named alone reads its one output, a port the output it names.
pub fn placements_of_read(doc: &Doc<ProfileProgram>, read: &Operand) -> Vec<RecipeNodeId> {
    read_var(doc, read)
        .map(|var| doc.placements_of_var(var))
        .unwrap_or_default()
}

/// **The body variable `read` names**: a node named alone reads its
/// one output, a port the output it names. `None` for a selection, a
/// pose or a pick, and for a read the document does not define.
pub fn read_var(doc: &Doc<ProfileProgram>, read: &Operand) -> Option<VarId> {
    match read {
        Operand::Node(node) => doc.read_of_node(*node),
        Operand::Output { node, port } => doc.output(*node, *port),
        Operand::Var(var) => Some(*var),
        Operand::Name(name) => doc.var_named(name.as_str()),
        Operand::Select { .. }
        | Operand::Pose(_)
        | Operand::Pose2(_)
        | Operand::Pick { .. }
        | Operand::Source(_) => None,
    }
}

/// **The variables the product reads** (D10 `[operations]`), one per
/// entry of its list ([`crate::lists::of_the_product`]), in order: which bodies
/// it is made of, for a question. A member read answers its family, so
/// nothing writes the product back from this.
pub fn product_reads(doc: &Doc<ProfileProgram>) -> Vec<VarId> {
    crate::lists::of_the_product(doc)
        .iter()
        .map(|entry| entry.var())
        .collect()
}

/// **Whether `node` has a body to add to the product**: it draws one
/// ([`body_read`], for `body` of a node holding several) and the run
/// `standing` reports gave it a value — a node that failed to evaluate
/// has no body to add. The one test every viewer seat of
/// [`crate::session::SessionOp::AddToProduct`] offers the door by; the
/// door itself refuses the failed node
/// ([`crate::session::Refusal::NoValue`]).
pub fn has_a_body_to_add(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
    body: Option<u32>,
) -> bool {
    !standing.lacks(node) && body_read(doc, node, body).is_some()
}

/// **The read of the body `node` draws**: its one output holding a
/// body or a family — named alone where the document reads it so
/// ([`Doc::read_of_node`]), else by its port — or, for a node holding
/// several (a split's halves), the port `body` names. `None` for a node
/// that holds no body, and for one holding several where `body` names
/// none of them.
pub fn body_read(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: Option<u32>,
) -> Option<Operand> {
    let ports: Vec<u8> = doc
        .signature(node)?
        .into_iter()
        .enumerate()
        .filter(|(_, (_, kind))| matches!(kind, VarKind::Body | VarKind::Bodies))
        .filter_map(|(port, _)| u8::try_from(port).ok())
        .collect();
    let port = match (ports.as_slice(), body) {
        ([one], _) => *one,
        (several, Some(body)) => {
            let of_body = port_of_body(doc, node, body)?;
            *several.iter().find(|&&port| port == of_body)?
        }
        (_, None) => return None,
    };
    doc.output(node, port)?;
    Some(if names_a_port(doc, node) {
        Operand::Output { node, port }
    } else {
        Operand::Node(node)
    })
}

/// **The product's own `⊔`**: the one its slot reads, where nothing else
/// does. It says what the product is made of and is no use of a body on
/// its own, so a door that rewrites the product replaces it.
pub fn products_own_list(doc: &Doc<ProfileProgram>) -> Option<RecipeNodeId> {
    let read = doc.product()?;
    doc.operation_of(read)
        .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })))
        .filter(|&at| {
            doc.output(at, 0)
                .is_some_and(|out| doc.read_by_nothing_but_the_product(out))
        })
}

/// **What the product reads outside the world**, in the slot's order:
/// why it makes no body, whichever of its reads comes first.
pub fn strays(doc: &Doc<ProfileProgram>) -> Vec<VarId> {
    strays_of(doc, &product_reads(doc))
}

/// Which of `reads` are of bodies outside the world, in order.
pub(crate) fn strays_of(doc: &Doc<ProfileProgram>, reads: &[VarId]) -> Vec<VarId> {
    reads
        .iter()
        .copied()
        .filter(|&read| {
            doc.space_of(read)
                .is_some_and(|space| space != VarId::WORLD)
        })
        .collect()
}

/// **The read by which the product reads the body `var`**, itself or
/// through sources; `None` where it does not.
pub fn product_read_of(doc: &Doc<ProfileProgram>, var: VarId) -> Option<VarId> {
    product_reads(doc)
        .into_iter()
        .find(|&read| same_body(doc, read, var))
}

/// Whether two reads name one body, through the sources they read.
pub(crate) fn same_body(doc: &Doc<ProfileProgram>, a: VarId, b: VarId) -> bool {
    a == b || doc.through_sources(a) == doc.through_sources(b)
}

/// **The copy the product door moves into the world rather than copy**:
/// `node`'s copy where `node` is a placement (a `Place` or an instance)
/// into a space other than the world whose copy nothing in that space
/// reads and whose own constraints read nothing there. A reader the
/// product's own `⊔` is not one ([`products_own_list`]), nor is one
/// standing in another space, which cannot read it until it moves.
/// `None` for any other node.
pub fn movable_into_world(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<VarId> {
    let held = doc.node(node).filter(|held| held.makes_a_copy())?;
    let space = doc
        .node_space(node)
        .filter(|&space| space != VarId::WORLD)?;
    let copy = doc.output(node, 0)?;
    let stands_on_it = held.bundle().into_iter().flatten().any(|constraint| {
        constraint
            .target_reads()
            .into_iter()
            .any(|&read| doc.space_of(read) == Some(space))
    });
    let own = products_own_list(doc);
    let read_there = doc.ids().into_iter().any(|reader| {
        if Some(reader) == own || reader == node {
            return false;
        }
        let reads = doc.upstream(reader);
        reads.contains(&node)
            && match doc.node_space(reader) {
                Some(stands) => stands == space,
                // A reader in no space (a measure) reads the copy
                // wherever it stands, unless it reads it against
                // something there.
                None => reads
                    .iter()
                    .any(|&other| other != node && doc.node_space(other) == Some(space)),
            }
    });
    (!stands_on_it && !read_there).then_some(copy)
}

/// **The world copies of the body `read` names**, in document order:
/// the copy each world placement reading it defines ([`world_copy`]). A copy
/// of one member of a family is that member's
/// ([`crate::lists::member_copied`]), and none of the family; one that copies
/// a member for each of its own, a grid's, copies them all.
pub fn world_copies_of_read(doc: &Doc<ProfileProgram>, read: &Operand) -> Vec<VarId> {
    let family = read_var(doc, read).filter(|&var| crate::lists::is_a_family(doc, var));
    placements_of_read(doc, read)
        .into_iter()
        .filter(|&placement| {
            family.is_none_or(|var| crate::lists::member_copied(doc, var, placement).is_none())
        })
        .filter_map(|placement| world_copy(doc, placement))
        .collect()
}

/// **The copy a world placement defines**, the body a product can read:
/// its output where `node` is a `Place` or an instance standing in the
/// world; `None` for any other node.
pub fn world_copy(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<VarId> {
    if !doc.node(node).is_some_and(Node::makes_a_copy) {
        return None;
    }
    doc.output(node, 0)
        .filter(|&copy| doc.space_of(copy) == Some(VarId::WORLD))
}

/// **Whether the copies `a` and `b` stand at one place as they are written**: two
/// placements into one space by the same constraints, each value the same
/// variable or the same formula. Two that are not written alike may stand at one
/// place at today's values, and at two places after an edit.
pub(crate) fn placed_alike(doc: &Doc<ProfileProgram>, a: VarId, b: VarId) -> bool {
    let bundle = |copy| match doc.node(doc.operation_of(copy)?)? {
        Node::Place {
            target,
            constraints,
            ..
        } => Some((*target, constraints)),
        _ => None,
    };
    let Some(((into_a, a), (into_b, b))) = bundle(a).zip(bundle(b)) else {
        return a == b;
    };
    let formula = |var| match doc.var(var)?.def() {
        VarDef::Defined(by) => Some(by),
        _ => None,
    };
    let alike = |a: &Constraint, b: &Constraint| match (&a.kind, &b.kind) {
        (ConstraintKind::Value(a), ConstraintKind::Value(b)) => {
            let same = formula(a.by).is_some_and(|by| Some(by) == formula(b.by));
            a.coord == b.coord && (a.by == b.by || same)
        }
        (a, b) => a == b,
    };
    into_a == into_b && a.len() == b.len() && a.iter().zip(b).all(|(a, b)| alike(a, b))
}

/// **Where the picture shows the space `space`** — the ONE walk of
/// the copy chain (DI5): `space` itself where the picture shows it (or
/// where it is `None`), else each copy out of it, carried on through
/// the copies showing that copy's own space; `space` itself where no
/// copy shows it, so a drawing in a space no body is drawn in still
/// stands where its space is. `shown` is [`shown_spaces`], read once
/// by the caller.
///
/// [`crate::sketch::committed`] composes each showing's copies' motions
/// to place an outline, [`drawn_spaces`] reads where they end, and
/// [`drawn_space`] and [`datum_space`] read that too.
///
/// **A copy chain can cycle through unshown spaces** — a box in S, a
/// copy of it in T, a copy of that copy back in S, each copy read by a
/// further placement so neither space holds a drawn body: the recipe
/// is acyclic as nodes, and nothing about spaces forbids it. A walk
/// that comes back to a space already on its path is dropped: every
/// space on it is unshown, so the picture draws nothing along it, and
/// following it would never end.
pub fn showings(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    space: Option<VarId>,
) -> Vec<Showing> {
    showings_from(doc, shown, space, &mut Vec::new())
}

/// [`showings`], with the unshown spaces the walk has come through.
fn showings_from(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    space: Option<VarId>,
    path: &mut Vec<VarId>,
) -> Vec<Showing> {
    let Some(unshown) = space.filter(|space| !shown.contains(space)) else {
        return vec![Showing {
            space,
            through: Vec::new(),
        }];
    };
    path.push(unshown);
    let mut through: Vec<Showing> = Vec::new();
    for copy in doc.copies() {
        if doc.copied_read(copy).and_then(|read| doc.space_of(read)) != Some(unshown) {
            continue;
        }
        let into = doc.node_space(copy);
        if into.is_some_and(|into| path.contains(&into)) {
            continue;
        }
        through.extend(
            showings_from(doc, shown, into, path)
                .into_iter()
                .map(|mut outer| {
                    outer.through.insert(0, copy);
                    outer
                }),
        );
    }
    path.pop();
    if through.is_empty() {
        vec![Showing {
            space: Some(unshown),
            through: Vec::new(),
        }]
    } else {
        through
    }
}

/// **One place the picture shows a space** ([`showings`]): the space
/// whose picture it is drawn in, and the copies that carry it there,
/// the one out of the shown space's own first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Showing {
    /// The space the drawing is in; `None` for a node in no space.
    pub space: Option<VarId>,
    /// The copies carrying it, innermost first; empty where the space
    /// is drawn itself.
    pub through: Vec<RecipeNodeId>,
}

/// **The spaces `node` is drawn in** ([`showings`] of its own space),
/// each once: its own where the picture shows it, else the spaces of
/// the copies that show it. The key an outline's toggle row, its
/// space's hide and frame, and a free-move opened on it all read
/// ([`crate::sketch::CommittedOutline::frame`] is read off one of these).
pub fn drawn_spaces(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    node: RecipeNodeId,
) -> BTreeSet<Option<VarId>> {
    showings(doc, shown, doc.node_space(node))
        .into_iter()
        .map(|showing| showing.space)
        .collect()
}

/// **The one space `node` is drawn in** ([`drawn_spaces`]): its own
/// where the picture shows that space, or else the space of the one
/// copy that shows it — the space a face picked on that copy reads, a
/// new datum for `node` goes in ([`datum_space`]) and a free-move opened
/// on an outline moves ([`crate::display::free_move_check`]).
///
/// **Two spaces or more is no one space**, the world among them
/// included: the world's drawing never moves, but it is still a drawing
/// of `node`, so a free-move opened on `node` would move one of its
/// drawings and leave the other, and a datum would go with one of two
/// copies. The copy itself is the handle that names one
/// ([`InSpaces`]).
///
/// # Errors
///
/// [`DrawnSpaceFault::NoSpace`] for a node in no space,
/// [`DrawnSpaceFault::InSpaces`] for one drawn in two spaces or more.
pub fn drawn_space(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    node: RecipeNodeId,
) -> Result<VarId, DrawnSpaceFault> {
    let spaces = drawn_spaces(doc, shown, node);
    match spaces.iter().collect::<Vec<_>>()[..] {
        [Some(space)] => Ok(*space),
        [None] | [] => Err(DrawnSpaceFault::NoSpace),
        _ => Err(DrawnSpaceFault::InSpaces(InSpaces {
            node: crate::nodes::Named::of(doc, node),
            spaces: spaces
                .iter()
                .flatten()
                .map(|&space| Stands::at(doc, space))
                .collect(),
        })),
    }
}

/// **Why no one space is the one a node is drawn in** ([`drawn_space`]).
#[derive(Debug, Clone, PartialEq)]
pub enum DrawnSpaceFault {
    /// It is in no space ([`Doc::node_space`]).
    NoSpace,
    /// It is drawn in two spaces or more.
    InSpaces(InSpaces),
}

/// **A node drawn through copies in two spaces or more** — the one
/// refusal a door asking for the space it is drawn in says
/// ([`drawn_space`], [`datum_space`],
/// [`crate::display::AdmissionFault::DrawnInSpaces`]).
#[derive(Debug, Clone, PartialEq)]
pub struct InSpaces {
    /// The node, as the document held it.
    pub node: crate::nodes::Named,
    /// The spaces it is drawn in, in id order, as the document held
    /// them.
    pub spaces: Vec<Stands>,
}

impl InSpaces {
    /// This refusal with its node and spaces spoken from `doc`, a later
    /// version of the document it was raised in.
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        Self {
            node: self.node.respoken(doc),
            spaces: self
                .spaces
                .iter()
                .map(|space| Stands::at(doc, space.id()))
                .collect(),
        }
    }
}

impl core::fmt::Display for InSpaces {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let said: Vec<String> = self.spaces.iter().map(ToString::to_string).collect();
        let spaces = crate::nodes::listed(&said);
        write!(
            f,
            "{node} is drawn through copies in {spaces}, so it stands in no one space: pick \
             the copy you mean",
            node = self.node
        )
    }
}

/// **The space a new datum goes in for the selected `node`**: the space
/// it is drawn in ([`drawn_space`]), so the graph's path and the
/// viewport's agree. A `new_space()` is in no space and names one, its
/// own. Any other node in no space (an assertion, say) says nothing of
/// where a datum goes, so it is read as nothing selected: the world.
///
/// # Errors
///
/// [`InSpaces`]: a node drawn in two spaces or more through copies.
pub fn datum_space(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
) -> Result<VarId, InSpaces> {
    match drawn_space(doc, &shown_spaces(doc, standing), node) {
        Ok(space) => Ok(space),
        Err(DrawnSpaceFault::NoSpace) => Ok(doc
            .node(node)
            .filter(|held| held.is_new_space())
            .and_then(|_| doc.outputs(node).first().copied())
            .unwrap_or(VarId::WORLD)),
        Err(DrawnSpaceFault::InSpaces(in_spaces)) => Err(in_spaces),
    }
}
