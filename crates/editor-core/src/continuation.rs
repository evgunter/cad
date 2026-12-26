//! **Delete by continuation** (DM6, `crates/editor-core/REFERENCES.md`):
//! the delete gesture hands each reader of a deleted node to the body
//! that node continues, as explicit edits in one action, derived from
//! the recipe and never recorded.
//!
//! A node **continues** a body when it is that body changed in place, in
//! its space, carrying its entities ([`continues`]): an operation that
//! works one body in place (a fillet, a chamfer, a shell and a draft
//! today) continues its input; an operator left with one operand
//! read whole continues that operand; a cut whose tool is deleted
//! continues its target. Nothing else continues anything — a placement,
//! a mirror image, a split half, a pattern, a construction — and the
//! readers of such a node go with it, by the walk
//! [`crate::cascade_delete_order`] takes (`edit::walk_readers`).
//!
//! **A member is handed as a member, by one rule.** What a deleted node
//! continues may be one member of a family — a cut of `xs[k]` whose tool
//! goes, a fillet of one member. A list operand is handed that member
//! (`SetMembers` keeps indices); an operator left with one member keeps
//! it as its one operand, so its readers still read one body. A
//! selection, a source and a body seat (a split's or a mirror's body, a
//! cut's target) are handed it too, each spelling a member. What reads a
//! body or a family whole — a measure's or a clearance's seat, a family that
//! a list reads or splices in, the product slot — has no member read, so a
//! member that would land there refuses typed ([`SpliceFault`]), and nothing
//! is deleted. A cut no one reads hands nothing and refuses nothing.
//!
//! **A member handed to a list that shows its family less that member
//! rejoins the family** ([`rejoin`]): `[…xs less xs[k], r]`, `r` deleted
//! and continuing `xs[k]`, is `[…xs]` again. So a feature on one member
//! of a listed family, added and then deleted, leaves the list as it
//! was. A `⊔` that is then one family whole, read by nothing but the
//! product slot, goes too where it was written after the deleted node,
//! and the slot reads the family: the takeover that gave the slot a list
//! to hold wrote it for the member that is back.
//!
//! The kernel's own [`DocEdit::DeleteNode`] picks no survivor (D10): it
//! leaves its readers unresolved. [`splice`] is the gesture's plan over
//! the doors every edit has — `SetParam`, `SetMembers`, `SetProduct`,
//! `DefineVar`, `Rebind`, then `DeleteNode` — so a reopened document
//! deletes the same way, and adding a fillet then deleting it leaves the
//! document as it was.
//!
//! **A definition is a reader.** A placement reads its body through a
//! source (VARIABLES VR4); a source reading a deleted operation's body is
//! redefined as a read of what it continues, and every seat reading the
//! deleted operation only through sources — a placement's source, a
//! mate's side selecting the source — keeps its read, its names handed
//! back with the copies'.
//!
//! **Names.** A name that a deleted node carried in from the body it
//! continues returns to the name it carried. A name that holds anything a
//! deleted node made is left whole, and strands: the doors report it (DM7).
//! A body further on holds such a name in its own names, however many
//! operations carried it there, and an operator that is handed another
//! member keys what it carries by its new read. So every selection in the
//! document is asked what its names return to ([`returned`]), at any depth,
//! and rebound where that is another name. A selection upstream of the
//! delete spells nothing of it, so its names return as they are. What holds
//! a name and is no selection is not asked: an appearance key and an
//! instance record's name strand and are reported, and a pick, which goes by
//! variables, is not followed
//! (`work/refs/a-delete-does-not-follow-a-pick-of-a-piece-it-hands-over.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::edit::{DocEdit, EditError, Recording};
use crate::names::{Carry, Level, PlacedPart, RoleSeg, SegRewrite, StableName, Whose};
use crate::node::{Node, RecipeNodeId, SlotId};
use crate::operand::{Bodies, BodyRead, Operand, OperandSlot, SeatRead};
use crate::var::{VarDef, VarId};
use crate::{Doc, Formula};

/// **The one body a list of operands continues**: its one operand where
/// it holds exactly one, read whole. The census rule both an operator's
/// own continuation and a delete's collapse of one read
/// ([`continues`], [`splice`]).
/// Each read is its variable and whether it names members.
fn sole_whole(reads: &[(VarId, bool)]) -> Option<VarId> {
    match reads {
        [(one, false)] => Some(*one),
        _ => None,
    }
}

/// **The body `node` continues, read off its recipe**: a fillet's, a
/// chamfer's, a shell's or a draft's input (the body its selection is read
/// in, or the member of a family), and an operator's one operand where it
/// holds exactly one, read whole. `None` for every other node, and for one
/// `doc` does not hold.
///
/// A cut continues its target only once its tool is deleted, which is
/// the delete's to say ([`splice`]), not the cut's.
fn continues<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
) -> Option<Continued> {
    // One member of a family is that member as written, except a read at
    // its binder's own indices by a node that binder yields:
    // `{k in xs: fillet(xs[k])}` continues the family `xs` whole (D10
    // `[repetition]`).
    let input = |body: &crate::BodyRead<VarId>| {
        let each = doc.reads_own_member(body)
            && doc
                .outputs(node)
                .iter()
                .any(|&out| doc.yielding(out) == doc.yielding(body.read));
        if each {
            return Continued::whole(body.read);
        }
        Continued {
            read: body.read,
            at: doc.written_body(body, Operand::Var(body.read)).at,
        }
    };
    match doc.node(node)? {
        Node::Fillet { selection, .. } | Node::Chamfer { selection, .. } => {
            doc.selection(*selection).map(|select| input(&select.body))
        }
        Node::Shell { open: faces, .. } | Node::Draft { walls: faces, .. } => {
            doc.selection(*faces).map(|select| input(&select.body))
        }
        Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
            match members {
                Bodies::Spelled(reads) => sole_whole(
                    &reads
                        .iter()
                        .map(|read| {
                            (
                                read.read().read,
                                read.is_splice() || read.read().is_indexed(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
                .map(Continued::whole),
                Bodies::Family(_) => None,
            }
        }
        Node::Profile(_)
        | Node::Path(_)
        | Node::Extrude { .. }
        | Node::Revolve { .. }
        | Node::Tube { .. }
        | Node::HollowTube { .. }
        | Node::Loft { .. }
        | Node::Sweep { .. }
        | Node::Split { .. }
        | Node::Mirror { .. }
        | Node::Subtract { .. }
        | Node::Place { .. }
        | Node::Datum { .. }
        | Node::World
        | Node::Space
        | Node::InstantiatePart { .. }
        | Node::Measure { .. }
        | Node::Assertion(_) => None,
    }
}

/// **One entry of a node's list of bodies**, as the document holds it and
/// in the two forms the edit doors take it back in.
#[derive(Debug, Clone, PartialEq)]
pub struct ListEntry {
    /// What it reads.
    pub reads: crate::Spell<VarId>,
    /// In the list that holds it: each variable it reads by itself, an
    /// anonymous one too ([`Node::authored`]).
    pub kept: crate::Spell<Formula>,
    /// For another reader: what it reads through an anonymous variable
    /// written out ([`Node::written`]), since such a variable has one.
    pub afresh: crate::Spell<Formula>,
}

/// The one list of bodies a node of either form reads.
fn list_of<P, S: crate::expr::Slot>(node: &Node<P, S>) -> Option<&Bodies<S>> {
    match node {
        Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
            Some(members)
        }
        Node::Subtract { tool, .. } => Some(tool),
        _ => None,
    }
}

/// **The entries of the list `id` reads**, in order: a `∪`'s, a `∩`'s or a
/// `⊔`'s operands, or a subtract's tools, a family read whole being the
/// one splice of it. `None` for any other node. The one re-authoring of a
/// list, for every edit that keeps some entries and drops or re-points
/// others.
pub fn entries<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    id: RecipeNodeId,
) -> Option<Vec<ListEntry>> {
    let node = doc.node(id)?;
    let stored = list_of(node)?.entries().into_owned();
    let (kept, afresh) = (node.authored(doc), node.written(doc));
    let (kept, afresh) = (list_of(&kept)?.entries(), list_of(&afresh)?.entries());
    let (kept, afresh) = (kept.into_owned(), afresh.into_owned());
    let rows = stored.into_iter().zip(kept).zip(afresh);
    Some(
        rows.map(|((reads, kept), afresh)| ListEntry {
            reads,
            kept,
            afresh,
        })
        .collect(),
    )
}

/// [`entries`] of a list written out, `None` where it is one family.
pub(crate) fn spelled<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    id: RecipeNodeId,
) -> Option<Vec<ListEntry>> {
    match list_of(doc.node(id)?)? {
        Bodies::Family(_) => None,
        Bodies::Spelled(_) => entries(doc, id),
    }
}

/// **A member handed back to a list that shows its family less that
/// member rejoins the family** (DM6): each entry of `kept` marked handed
/// that is one member of a family, where a splice of that family leaves
/// that member out, goes, and the splice leaves it out no more. The same
/// member is one written at the same index values
/// ([`crate::edit::written_index`]), or by the same expressions.
fn rejoin<P>(doc: &Doc<P>, kept: Vec<Kept>) -> Vec<Kept> {
    let one = |a: &Formula, b: &Formula| {
        a == b
            || crate::edit::written_index(doc, a)
                .is_some_and(|value| crate::edit::written_index(doc, b) == Some(value))
    };
    let mut out: Vec<Kept> = Vec::with_capacity(kept.len());
    let (back, stay): (Vec<_>, Vec<_>) = (kept.into_iter().enumerate())
        .partition(|(_, kept)| kept.handed && !kept.entry.is_splice() && kept.member);
    let mut listed: BTreeMap<usize, Kept> = stay.into_iter().collect();
    for (at, member) in back {
        let key = &member.entry.read().at;
        let rejoined = listed.values_mut().any(|held| {
            let crate::Spell::All { less, .. } = &mut held.entry else {
                return false;
            };
            let place = (held.read == member.read)
                .then(|| {
                    less.iter().position(|out| {
                        out.len() == key.len() && out.iter().zip(key).all(|(a, b)| one(a, b))
                    })
                })
                .flatten();
            place.map(|place| less.remove(place)).is_some()
        });
        if !rejoined {
            listed.insert(at, member);
        }
    }
    out.extend(listed.into_values());
    out
}

/// One operand a delete leaves in a list.
struct Kept {
    /// The variable it reads.
    read: VarId,
    /// Whether it names members of a family, one or several.
    member: bool,
    /// Whether the delete re-wrote it.
    handed: bool,
    /// The entry as written.
    entry: crate::Spell<Formula>,
}

/// **Why a delete cannot splice** ([`splice`]): a member of a family
/// that would land where no edit can write one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpliceFault {
    /// `reader` would be handed one member of a family at `seat`, which
    /// reads a body or a family whole (a measure's or a clearance's
    /// seat, a family that a list reads or splices in).
    MemberAtSeat {
        /// The reader.
        reader: RecipeNodeId,
        /// Its seat.
        seat: OperandSlot,
    },
    /// The product slot would be handed one member of a family, and it
    /// reads a whole body.
    MemberAtProduct,
    /// A reader of one member of `node`, deleted, would be handed a
    /// member of what `node` continues, itself one member: a member of a
    /// member, which no read spells.
    MemberOfAMember {
        /// The deleted node.
        node: RecipeNodeId,
    },
    /// The continuations reached `node` twice, which an acyclic recipe
    /// cannot do.
    ContinuationCycle {
        /// Where the walk came back to.
        node: RecipeNodeId,
    },
}

/// **A delete by continuation, planned**: the nodes it deletes,
/// consumers first and the target last, and the edits that hand every
/// surviving reader to what its deleted read continues, applied before
/// the deletes.
#[derive(Debug, Clone)]
pub struct Splice<P: crate::program::ProfilePayload> {
    /// The nodes deleted, in the order the door accepts them.
    pub deleted: Vec<RecipeNodeId>,
    /// The hand-over edits, in order.
    pub edits: Vec<DocEdit<P>>,
}

impl<P: crate::program::ProfilePayload + Clone> Splice<P> {
    /// **This plan, applied in `run`**: the hand-over edits, then the
    /// deletes.
    ///
    /// # Errors
    ///
    /// The first door that refuses.
    pub fn apply(self, run: &mut Recording<'_, P>) -> Result<(), EditError> {
        for edit in self.edits {
            run.apply(edit)?;
        }
        for id in self.deleted {
            run.apply(DocEdit::DeleteNode { id })?;
        }
        Ok(())
    }
}

/// **What a deleted node continues**: the variable its recipe reads, and
/// the indices of the member read, as written (empty for a body read
/// whole).
#[derive(Debug, Clone)]
struct Continued {
    read: VarId,
    at: Vec<Formula>,
}

impl Continued {
    fn whole(read: VarId) -> Self {
        Self {
            read,
            at: Vec::new(),
        }
    }

    fn is_member(&self) -> bool {
        !self.at.is_empty()
    }
}

/// **What each deleted node continues**, `None` where it continues
/// nothing.
type Dead = BTreeMap<RecipeNodeId, Option<Continued>>;

/// **What the body `var` reads stands for once `dead` is deleted**:
/// itself, or down the continuations of the deleted operations defining
/// it, a member where one continues a member; `None` where one continues
/// nothing.
///
/// # Errors
///
/// [`SpliceFault::MemberOfAMember`] where a member continues to a
/// member, and [`SpliceFault::ContinuationCycle`] where the
/// continuations come back to a node: each continues one of its own
/// inputs, so in an acyclic recipe they cannot.
fn live<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    var: VarId,
) -> Result<Option<Continued>, SpliceFault> {
    let mut now = Continued::whole(var);
    let mut seen = BTreeSet::new();
    while let Some(op) = doc.operation_of(now.read) {
        let Some(continued) = dead.get(&op) else {
            return Ok(Some(now));
        };
        if !seen.insert(op) {
            return Err(SpliceFault::ContinuationCycle { node: op });
        }
        let Some(next) = continued else {
            return Ok(None);
        };
        if now.is_member() && next.is_member() {
            return Err(SpliceFault::MemberOfAMember { node: op });
        }
        now = Continued {
            read: next.read,
            at: if now.is_member() {
                now.at
            } else {
                next.at.clone()
            },
        };
    }
    Ok(Some(now))
}

/// [`live`], where only a whole body can be written: `at`, a reader's
/// seat, or the product slot where `None`.
fn live_whole<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    var: VarId,
    at: Option<(RecipeNodeId, OperandSlot)>,
) -> Result<Option<VarId>, SpliceFault> {
    match live(doc, dead, var)? {
        Some(now) if now.is_member() => Err(match at {
            Some((reader, seat)) => SpliceFault::MemberAtSeat { reader, seat },
            None => SpliceFault::MemberAtProduct,
        }),
        now => Ok(now.map(|now| now.read)),
    }
}

/// **Whether `var` is a body of a deleted operation itself**, and no source
/// reading one: a source keeps its variable, its definition handed over
/// ([`source_handover`]).
fn of_dead<P>(doc: &Doc<P>, dead: &Dead, var: VarId) -> bool {
    doc.source(var).is_none()
        && doc
            .operation_of(var)
            .is_some_and(|op| dead.contains_key(&op))
}

/// **What the name `name`, read at `read`, returns to once a plan's `dead`
/// nodes are deleted**: the name that a body built without them has for the
/// entity. In it and in every name it carries, one that a deleted node
/// carried in from the body it continues is the name it carried, with any
/// piece's qualifier kept, and a read of a deleted operation is a read of
/// what that continues.
///
/// A name that would still spell something of a deleted node is answered
/// whole, as it was: a deleted node made what it names, or a wall or an end
/// that tells its piece, and it strands. A part's name is of none of them.
///
/// The names of a placed part hold the instance's mark where an operation
/// that is left continues the body between the instance and the read, and are
/// bare where none is ([`Doc::placed_part`]), so what a deleted node carried
/// bare takes the mark, and each name loses it where it is read bare.
fn returned<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    read: crate::doc::ReadIn<'_, P>,
    name: &StableName,
) -> StableName {
    if read.parts(name) {
        return name.clone();
    }
    let mut returning = Returning {
        doc,
        dead,
        read,
        strands: false,
    };
    let Ok(walked) = name.clone().rewrite_path(&mut returning);
    let to = returning.carried_by(name, walked);
    if returning.strands {
        return name.clone();
    }
    returning.bared(read, &to).unwrap_or(to)
}

/// **The family of which `read` is one member alone** once `dead` is
/// deleted, a deleted operation that carried the member's names on having
/// stood between (DM3).
fn read_alone<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    read: VarId,
) -> Option<RecipeNodeId> {
    let body = doc.through_sources(read);
    if body.is_indexed() || !of_dead(doc, dead, body.read) {
        return None;
    }
    let now = live(doc, dead, body.read).ok()??;
    now.is_member().then(|| doc.operation_of(now.read))?
}

/// `name`, read in one member of `family` alone, which gives its names
/// without saying which member it is; as it is where `family` is `None`.
fn of_member(family: Option<RecipeNodeId>, name: StableName) -> StableName {
    match name.path.split_first() {
        Some((RoleSeg::Member { of, .. }, pieces)) if family == Some(name.node) => {
            of.name().pieced(pieces)
        }
        _ => name,
    }
}

/// The walk behind [`returned`], over the names that a name carries.
struct Returning<'a, P> {
    doc: &'a Doc<P>,
    dead: &'a Dead,
    /// Where the name walked is read.
    read: crate::doc::ReadIn<'a, P>,
    /// Whether what comes back still spells something of a deleted node.
    strands: bool,
}

impl<P: crate::program::ProfilePayload> Returning<'_, P> {
    /// `walked`, which is `name` with what it carries returned already: the
    /// name that `name`'s node carried, where that node is deleted and
    /// carried it in from the body it continues, and `walked` itself for any
    /// other.
    ///
    /// The read is compared as it is handed over: the body that the node
    /// continues may itself be what a node deleted with it left.
    fn carried_by(&mut self, name: &StableName, walked: StableName) -> StableName {
        let Some(continued) = self.dead.get(&name.node) else {
            return walked;
        };
        if let Some(now) = continued
            && let Some(RoleSeg::From {
                read: was,
                of: bare,
            }) = name.path.first()
            && let Some((RoleSeg::From { read, of }, pieces)) = walked.path.split_first()
            && *read == now.read
        {
            let level = Level {
                at: name.node,
                read: Some(*was),
                piece: false,
                name: bare,
            };
            return match self.read.within(level).whose(bare) {
                Whose::Part(Some(instance)) => {
                    PlacedPart { instance }.marked(of.clone()).pieced(pieces)
                }
                Whose::Here => of.name().pieced(pieces),
                Whose::Part(None) | Whose::Unknown => {
                    self.strands = true;
                    walked
                }
            };
        }
        self.strands = true;
        walked
    }

    /// `name` without the mark of the placed part that it is of, where the
    /// delete is what leaves the body read at `place` holding that part's
    /// names bare.
    fn bared(&self, place: crate::doc::ReadIn<'_, P>, name: &StableName) -> Option<StableName> {
        let left = |op| self.dead.get(&op)?.as_ref().map(|now| now.read);
        let (part, false) = place.placed(&left)? else {
            return None;
        };
        if place.placed(&|_| None) == Some((part, false)) {
            return None;
        }
        part.unmarked(name)
    }
}

impl<P: crate::program::ProfilePayload> SegRewrite for Returning<'_, P> {
    type Error = core::convert::Infallible;

    fn section(&mut self, s: crate::SectionId) -> Result<crate::SectionId, Self::Error> {
        Ok(s)
    }

    fn strut(&mut self, s: crate::StrutId) -> Result<crate::StrutId, Self::Error> {
        Ok(s)
    }

    fn carried(&mut self, level: Level<'_>) -> Result<Carry, Self::Error> {
        Ok(match self.read.within(level).parts(level.name) {
            true => Carry::Keep,
            false => Carry::Descend,
        })
    }

    fn descended(
        &mut self,
        n: &StableName,
        walked: StableName,
    ) -> Result<Option<StableName>, Self::Error> {
        let to = self.carried_by(n, walked);
        Ok((to != *n).then_some(to))
    }

    fn at_place(&mut self, level: Level<'_>, now: &StableName) -> Option<StableName> {
        self.bared(self.read.within(level), now)
    }

    fn read(&mut self, r: VarId) -> Result<VarId, Self::Error> {
        if !of_dead(self.doc, self.dead, r) {
            return Ok(r);
        }
        let now = live(self.doc, self.dead, r).ok().flatten();
        self.strands |= now.is_none();
        Ok(now.map_or(r, |now| now.read))
    }

    fn index(&mut self, index: VarId) -> Result<VarId, Self::Error> {
        Ok(index)
    }
}

/// **`read` with every body it reads from a deleted operation handed to
/// what that operation continues**, the names of a selection whose body
/// that changes returned with it ([`returned`]; [`rebinds`] writes every
/// other); `None` where a read it holds continues to nothing, or is a
/// named read (shared, so not this reader's to
/// rewrite) that reaches a deleted operation. `at` is the reader and the
/// seat holding `read`, `None` for the product slot, which writes a whole
/// body.
fn handed<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    read: &Operand,
    at: Option<(RecipeNodeId, OperandSlot)>,
) -> Result<Option<Operand>, SpliceFault> {
    let touches = |var: VarId| {
        doc.read_ports(var)
            .iter()
            .any(|(at, _)| dead.contains_key(at))
    };
    let var_read = |var: VarId| -> Result<Option<Operand>, SpliceFault> {
        Ok(match doc.var(var).map(crate::Var::def) {
            Some(VarDef::Output { node, .. }) if dead.contains_key(node) => {
                live_whole(doc, dead, var, at)?.map(Operand::Var)
            }
            // A source is read as it is: its definition is handed over.
            Some(VarDef::Source(_)) if touches(var) => {
                source_survives(doc, dead, var, false)?.then_some(Operand::Var(var))
            }
            _ if touches(var) => None,
            _ => Some(Operand::Var(var)),
        })
    };
    match read {
        Operand::Var(var) => var_read(*var),
        Operand::Name(name) => match doc.var_named(name.as_str()) {
            Some(var) if touches(var) => var_read(var),
            _ => Ok(Some(read.clone())),
        },
        Operand::Node(node) if dead.contains_key(node) => match doc.read_of_node(*node) {
            Some(var) => var_read(var),
            None => Ok(None),
        },
        Operand::Output { node, port } if dead.contains_key(node) => {
            match doc.output(*node, *port) {
                Some(var) => var_read(var),
                None => Ok(None),
            }
        }
        Operand::Node(_) | Operand::Output { .. } => Ok(Some(read.clone())),
        Operand::Select { body, names } => {
            let at_body = doc.read_authored(&body.read);
            let of = match &body.read {
                Operand::Var(var) => Some(*var),
                Operand::Output { node, port } => doc.output(*node, *port),
                Operand::Node(node) => doc.read_of_node(*node),
                _ => None,
            };
            Ok(handed_body(doc, dead, body, at)?.map(|now| {
                if now == **body {
                    return read.clone();
                }
                let member = of
                    .filter(|_| !body.is_indexed())
                    .and_then(|of| read_alone(doc, dead, of));
                let names = names
                    .iter()
                    .map(|name| of_member(member, returned(doc, dead, at_body, name)));
                Operand::Select {
                    body: Box::new(now),
                    names: canonical(names.collect()),
                }
            }))
        }
        // A line of a profile reads numbers alone.
        Operand::Pose2(_) => Ok(Some(read.clone())),
        Operand::Pose(def) => {
            let mut fault = None;
            let def = def.try_map(
                &mut |_, read| match handed(doc, dead, read, at) {
                    Ok(Some(read)) => Ok(read),
                    Ok(None) => Err(()),
                    Err(error) => {
                        fault = Some(error);
                        Err(())
                    }
                },
                &mut |_, scalar: &Formula| Ok(scalar.clone()),
            );
            if let Some(fault) = fault {
                return Err(fault);
            }
            Ok(def.ok().map(|def| Operand::Pose(Box::new(def))))
        }
        Operand::Pick { placement, of } => {
            Ok(
                handed(doc, dead, placement, at)?.map(|placement| Operand::Pick {
                    placement: Box::new(placement),
                    of: of.clone(),
                }),
            )
        }
        Operand::Source(body) => {
            Ok(handed_body(doc, dead, body, at)?.map(|body| Operand::Source(Box::new(body))))
        }
    }
}

/// `names` in the order that a selection of their kind stores them.
fn canonical(names: Vec<StableName>) -> Vec<StableName> {
    let edges = names
        .first()
        .is_some_and(|name| name.kind == crate::names::EntityKind::Edge);
    let kind = if edges {
        crate::VarKind::Edges
    } else {
        crate::VarKind::Faces
    };
    crate::var::Select::canonical(kind, names)
}

/// [`handed`] of a selection's or a source's body, which spells a member:
/// a whole read of a deleted operation that continues one member of a
/// family is that member.
fn handed_body<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    body: &BodyRead<Formula>,
    at: Option<(RecipeNodeId, OperandSlot)>,
) -> Result<Option<BodyRead<Formula>>, SpliceFault> {
    if let Operand::Var(var) = body.read
        && let Some(op) = doc.operation_of(var).filter(|op| dead.contains_key(op))
        && doc.source(var).is_none()
        && let Some(now) = live(doc, dead, var)?.filter(Continued::is_member)
    {
        if body.is_indexed() {
            return Err(SpliceFault::MemberOfAMember { node: op });
        }
        return Ok(Some(BodyRead {
            read: Operand::Var(now.read),
            at: now.at,
        }));
    }
    Ok(handed(doc, dead, &body.read, at)?.map(|read| BodyRead {
        read,
        at: body.at.clone(),
    }))
}

/// **Whether `var` reaches a deleted operation other than through a
/// source**, the sources it reaches collected into `sources`: an output
/// of one directly, or a selection's body, a pose's reads or a pick's
/// copy that does.
fn reaches_directly<P>(doc: &Doc<P>, dead: &Dead, var: VarId, sources: &mut Vec<VarId>) -> bool {
    match doc.var(var).map(crate::Var::def) {
        Some(VarDef::Output { node, .. }) => dead.contains_key(node),
        Some(VarDef::Source(_)) => {
            sources.push(var);
            false
        }
        Some(VarDef::Select(select)) => reaches_directly(doc, dead, select.body.read, sources),
        Some(VarDef::Pick(pick)) => reaches_directly(doc, dead, pick.placement, sources),
        Some(VarDef::Pose(def)) => {
            let mut direct = false;
            for (_, &read, _, _) in def.reads() {
                direct |= reaches_directly(doc, dead, read, sources);
            }
            direct
        }
        Some(VarDef::Free(_) | VarDef::Defined(_) | VarDef::Pose2(_) | VarDef::Index(_)) | None => {
            false
        }
    }
}

/// **Whether the source `var` still reads a body once `dead` is
/// deleted**: what its holder reads stands for a live body ([`live`]).
/// `member` where its reader reads one member of it.
///
/// # Errors
///
/// [`live`]'s, and [`SpliceFault::MemberOfAMember`] where a member read
/// would be handed a member.
fn source_survives<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    var: VarId,
    member: bool,
) -> Result<bool, SpliceFault> {
    let Some(body) = doc.source_holder(var) else {
        return Ok(false);
    };
    match live(doc, dead, body.read)? {
        None => Ok(false),
        Some(now) if (member || body.is_indexed()) && now.is_member() => {
            Err(SpliceFault::MemberOfAMember {
                node: doc.operation_of(body.read).unwrap_or(RecipeNodeId::WORLD),
            })
        }
        Some(_) => Ok(true),
    }
}

/// **The source `var` a delete hands over** (DM6: a definition is a
/// reader), where its definition reads a body a deleted operation
/// defines: redefined as a read of what that body stands for ([`live`]),
/// a member where it continues one. A source whose body continues to
/// nothing is left reading it, unresolved (VR7), its readers gone with
/// the walk.
fn source_handover<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    var: VarId,
    body: &BodyRead<VarId>,
) -> Result<Option<DocEdit<P>>, SpliceFault> {
    if doc.source(body.read).is_some()
        || !doc
            .operation_of(body.read)
            .is_some_and(|op| dead.contains_key(&op))
    {
        return Ok(None);
    }
    let Some(now) = live(doc, dead, body.read)? else {
        return Ok(None);
    };
    let at = match (body.is_indexed(), now.is_member()) {
        (true, true) => {
            return Err(SpliceFault::MemberOfAMember {
                node: doc.operation_of(body.read).unwrap_or(RecipeNodeId::WORLD),
            });
        }
        (true, false) => doc.written_body(body, Operand::Var(now.read)).at,
        (false, _) => now.at,
    };
    Ok(Some(DocEdit::DefineVar {
        var: var.into(),
        def: crate::VarDecl::Source(BodyRead {
            read: Operand::Var(now.read),
            at,
        }),
        fresh: Vec::new(),
    }))
}

/// **One seat handed over**: its new read, and, for a body read, the
/// indices of the member it now reads where the hand-over makes it one
/// (`None` keeps the seat's own).
struct Seat {
    read: Operand,
    at: Option<Vec<Formula>>,
}

impl Seat {
    /// The read written at the seat, which `held` was read at: through
    /// the role `held` is, and at its indices unless it is made a member.
    fn over(self, held: Option<SeatRead>) -> SeatRead {
        match (self.at, held) {
            (Some(at), _) => BodyRead::indexed(self.read, at).into(),
            (None, Some(held)) => held.over(self.read),
            (None, None) => self.read.into(),
        }
    }
}

/// **How a surviving reader is handed over**: each seat it reads a
/// deleted operation through, rewritten.
struct Handed {
    /// The seats rewritten.
    seats: Vec<(OperandSlot, Seat)>,
    /// The seats that read something continuing to nothing.
    lost: BTreeSet<OperandSlot>,
    /// Whether the node depends on a deleted operation other than
    /// through its operand seats (a space it stands in, a measured
    /// value its expressions read).
    otherwise: bool,
}

/// [`Handed`] for `n`, which reads some deleted operation. A body seat
/// is handed what its read stands for ([`live`]): a member of a deleted
/// family-valued node is the same member of what it continues, and a
/// whole read of a node that continues a member is that member, refused
/// where the seat reads a family whole ([`SpliceFault::MemberAtSeat`]).
fn hand<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    dead: &Dead,
    n: RecipeNodeId,
    node: &Node<P>,
) -> Result<Handed, SpliceFault> {
    let mut seats = Vec::new();
    let mut lost = BTreeSet::new();
    let mut reached = BTreeSet::new();
    for (seat, var) in node.operand_rows() {
        let at: Vec<RecipeNodeId> = doc
            .read_ports(var)
            .into_iter()
            .map(|(at, _)| at)
            .filter(|at| dead.contains_key(at))
            .collect();
        if at.is_empty() || crate::mate::solve::own_copy_side(doc, n, seat, var) {
            continue;
        }
        reached.extend(at);
        // A seat reaching a deleted operation only through sources — a
        // placement's source, a mate's side selecting the source — keeps
        // its read: the source's definition is the reader handed over
        // ([`source_handover`]), and the names in it are rebound after.
        let mut sources = Vec::new();
        if !reaches_directly(doc, dead, var, &mut sources) {
            let member = node.body_read(seat).is_some_and(BodyRead::is_indexed);
            for source in sources {
                if !source_survives(doc, dead, source, member)? {
                    lost.insert(seat);
                }
            }
            continue;
        }
        let rewritten = match node.body_read(seat) {
            Some(read) => match live(doc, dead, read.read)? {
                None => None,
                Some(now) => {
                    if read.is_indexed() && now.is_member() {
                        return Err(SpliceFault::MemberOfAMember {
                            node: doc.operation_of(read.read).unwrap_or(n),
                        });
                    }
                    if now.is_member() && node.family_read(seat).is_some() {
                        return Err(SpliceFault::MemberAtSeat { reader: n, seat });
                    }
                    Some(Seat {
                        read: Operand::Var(now.read),
                        at: now.is_member().then_some(now.at),
                    })
                }
            },
            None => handed(doc, dead, &doc.written_operand(var), Some((n, seat)))?
                .map(|read| Seat { read, at: None }),
        };
        match rewritten {
            Some(read) => seats.push((seat, read)),
            None => {
                lost.insert(seat);
            }
        }
    }
    let otherwise = doc
        .spaces_read(node)
        .iter()
        .any(|(_, at)| dead.contains_key(at))
        || doc
            .upstream(n)
            .into_iter()
            .any(|at| dead.contains_key(&at) && !reached.contains(&at));
    Ok(Handed {
        seats,
        lost,
        otherwise,
    })
}

/// **What the delete does with one reader `n`** of a deleted node.
enum Fate<P: crate::program::ProfilePayload> {
    /// It stays, these edits handing it over.
    Stays(Vec<DocEdit<P>>),
    /// It goes, continuing this (or nothing).
    Goes(Option<Continued>),
}

/// The [`Fate`] of `n`, under `dead` as the walk has it so far.
fn fate<P: crate::program::ProfilePayload + Clone>(
    doc: &Doc<P>,
    dead: &Dead,
    n: RecipeNodeId,
    node: &Node<P>,
) -> Result<Fate<P>, SpliceFault> {
    let Handed {
        seats,
        lost,
        otherwise,
    } = hand(doc, dead, n, node)?;
    if otherwise {
        return Ok(Fate::Goes(None));
    }
    let rewritten = |seat: OperandSlot| seats.iter().find(|(s, _)| *s == seat).map(|(_, r)| r);
    // A subtract keeping its `from` and some of its spelled tools keeps
    // cutting by those; one losing every tool continues as its `from`,
    // below.
    let list = spelled(doc, n);
    let list = if matches!(node, Node::Subtract { .. }) {
        list.filter(|tools| {
            !lost.contains(&OperandSlot::From)
                && (0..tools.len()).any(|i| !lost.contains(&OperandSlot::Cut(i)))
        })
        .map(|tools| (tools, crate::operand::Seats::CUTS, false))
    } else {
        list.map(|members| (members, crate::operand::Seats::MEMBERS, true))
    };
    // An operator left one whole operand continues it; a subtract left
    // one tool still cuts.
    if let Some((members, list_seats, collapses)) = list {
        let seat_of = |i: usize| list_seats.of(OperandSlot::Member(i));
        let stood = members.len();
        let listed = |seat: OperandSlot| (0..stood).any(|i| seat_of(i) == seat);
        if lost.iter().any(|&seat| !listed(seat)) {
            return Ok(Fate::Goes(None));
        }
        let kept: Vec<Kept> = members
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !lost.contains(&seat_of(*i)))
            .map(|(i, entry)| (i, entry.reads, entry.kept))
            .map(|(i, stored, written)| match rewritten(seat_of(i)) {
                Some(Seat {
                    read: Operand::Var(var),
                    at,
                }) => {
                    let read = BodyRead {
                        read: Operand::Var(*var),
                        at: at.clone().unwrap_or(written.read().at.clone()),
                    };
                    Kept {
                        read: *var,
                        member: written.is_splice() || read.is_indexed(),
                        handed: true,
                        entry: written.reading(read),
                    }
                }
                _ => Kept {
                    read: stored.read().read,
                    member: stored.is_splice() || stored.read().is_indexed(),
                    handed: false,
                    entry: written,
                },
            })
            .collect();
        let count = kept.len();
        // The list is written where a seat of it is handed or lost, and
        // each other seat by itself.
        let list_moves = count < stood || kept.iter().any(|kept| kept.handed);
        let kept = rejoin(doc, kept);
        // A `⊔` left with one whole family goes only where it is younger
        // than each node deleted, so was written for one: an older one is
        // a person's own, and keeps its name.
        let written_for_it = || {
            node.operand_rows()
                .iter()
                .filter_map(|&(_, var)| doc.operation_of(var))
                .filter(|at| dead.contains_key(at))
                .all(|at| at < n)
        };
        if kept.len() < count
            && matches!(node, Node::Assemble { .. })
            && let [Kept { read, entry, .. }] = kept.as_slice()
            && entry.is_splice()
            && !entry.read().is_indexed()
            && entry.left_out().is_empty()
            && read_by_the_product_alone(doc, n)
            && written_for_it()
        {
            return Ok(Fate::Goes(Some(Continued::whole(*read))));
        }
        let census: Vec<(VarId, bool)> = kept.iter().map(|kept| (kept.read, kept.member)).collect();
        if kept.is_empty() {
            return Ok(Fate::Goes(None));
        }
        if !lost.is_empty()
            && collapses
            && let Some(one) = sole_whole(&census)
        {
            return Ok(Fate::Goes(Some(Continued::whole(one))));
        }
        let list = list_moves.then(|| DocEdit::SetMembers {
            node: n,
            members: Bodies::Spelled(kept.into_iter().map(|kept| kept.entry).collect()),
        });
        let beside = seats
            .into_iter()
            .filter(|&(seat, _)| !listed(seat))
            .map(|(seat, now)| hand_seat(n, node, seat, now));
        return Ok(Fate::Stays(beside.chain(list).collect()));
    }
    if let Node::Subtract { .. } = node
        && !lost.is_empty()
        && lost
            .iter()
            .all(|seat| matches!(seat, OperandSlot::Cut(_) | OperandSlot::Cuts))
    {
        // As written, so a literal index is minted afresh for its new
        // reader rather than shared unnamed.
        let Node::Subtract { from: written, .. } = node.written(doc) else {
            unreachable!("a cut re-authors as a cut")
        };
        let Node::Subtract { from, .. } = node else {
            unreachable!("matched above")
        };
        let target = match rewritten(OperandSlot::From) {
            Some(Seat {
                read: Operand::Var(var),
                at,
            }) => Continued {
                read: *var,
                at: at.clone().unwrap_or(written.at),
            },
            _ => Continued {
                read: from.read,
                at: written.at,
            },
        };
        return Ok(Fate::Goes(Some(target)));
    }
    if !lost.is_empty() {
        return Ok(Fate::Goes(None));
    }
    // A placement's source first: a mate's own side is admitted where it
    // selects in the body that the placement copies.
    let (source, others): (Vec<_>, Vec<_>) = seats
        .into_iter()
        .partition(|&(seat, _)| seat == OperandSlot::Source);
    Ok(Fate::Stays(
        source
            .into_iter()
            .chain(others)
            .map(|(seat, now)| hand_seat(n, node, seat, now))
            .collect(),
    ))
}

/// The edit that writes `now` at the `seat` of `node`, `n`, which is no entry
/// of a list: through the role that the seat is read through.
fn hand_seat<P: crate::program::ProfilePayload>(
    n: RecipeNodeId,
    node: &Node<P>,
    seat: OperandSlot,
    now: Seat,
) -> DocEdit<P> {
    DocEdit::SetParam {
        node: n,
        slot: SlotId::Operand(seat),
        value: now.over(node.seat_read(seat)).into(),
        fresh: Vec::new(),
    }
}

/// Whether the product slot reads `node`'s body, and nothing else does.
fn read_by_the_product_alone<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
) -> bool {
    let sites: Vec<crate::doc::ReadSite> = doc
        .read_sites()
        .filter(|site| doc.operation_of(site.read()) == Some(node))
        .collect();
    matches!(sites.as_slice(), [crate::doc::ReadSite::Product { .. }])
}

/// **The delete of `id` by continuation, planned over `doc`** (module
/// docs): `None` for an id `doc` does not hold.
///
/// Walking the recipe in evaluation order (`edit::walk_readers`), each
/// node reading a deleted operation is decided once:
/// - every seat it reads one through is handed to a live body: it stays,
///   those seats rewritten (a list operand through `SetMembers`, any
///   other seat through `SetParam`, and both where both are);
/// - an operator whose lost seats are list operands drops them, and
///   with one operand left read whole it continues that operand and
///   goes, with one member left it keeps it, with none it goes;
/// - a cut whose tool is lost continues its target, a member where its
///   target is one, and goes;
/// - anything else goes, continuing nothing.
///
/// The product slot reading a deleted operation is handed the same way,
/// and so is every source reading one ([`source_handover`]). Then every
/// name that a selection further on holds of what a deleted node carried is
/// rebound to what it returns to ([`rebinds`]).
///
/// # Errors
///
/// [`SpliceFault`]: a member that would land where no edit writes one.
pub fn splice<P: crate::program::ProfilePayload + Clone>(
    doc: &Doc<P>,
    id: RecipeNodeId,
) -> Result<Option<Splice<P>>, SpliceFault> {
    if doc.node(id).is_none() {
        return Ok(None);
    }
    let mut dead: Dead = BTreeMap::from([(id, continues(doc, id))]);
    let mut edits: Vec<DocEdit<P>> = Vec::new();
    let mut fault = None;
    let deleted = crate::edit::walk_readers(doc, id, |n, node| {
        if fault.is_some() {
            return true;
        }
        match fate(doc, &dead, n, node) {
            Ok(Fate::Goes(continued)) => {
                dead.insert(n, continued);
                true
            }
            Ok(Fate::Stays(written)) => {
                edits.extend(written);
                false
            }
            Err(error) => {
                fault = Some(error);
                true
            }
        }
    });
    if let Some(fault) = fault {
        return Err(fault);
    }
    let mut product = None;
    let mut redefined = Vec::new();
    for site in doc.read_sites() {
        match site {
            // Every node reading a deleted operation is decided by the
            // walk above: a node's fate turns on its inputs' fates, so it
            // is decided in evaluation order, not one read at a time.
            crate::doc::ReadSite::Node { .. } => {}
            // A source's definition is its reader, handed over in place
            // ([`source_handover`]); any other definition goes with the
            // seat reading it.
            crate::doc::ReadSite::Definition { var, read } => {
                if let Some(body) = doc.source(var).filter(|body| body.read == read)
                    && let Some(edit) = source_handover(doc, &dead, var, body)?
                {
                    redefined.push(edit);
                }
            }
            crate::doc::ReadSite::Product { read } => {
                let written = doc.written_operand(read);
                if let Some(read) = handed(doc, &dead, &written, None)?
                    && read != written
                {
                    product = Some(DocEdit::SetProduct {
                        product: Some(read),
                    });
                }
            }
        }
    }
    edits.extend(product);
    edits.extend(redefined);
    edits.extend(rebinds(doc, &dead));
    Ok(Some(Splice { deleted, edits }))
}

/// **The rebinds that a delete owes the selections further on**: each name
/// that a selection holds, back to what it returns to ([`returned`]). A
/// selection in a deleted node's own body is written whole with its seat
/// ([`handed`]). A name whose node is gone already has nothing to return to
/// that the door would write.
fn rebinds<P: crate::program::ProfilePayload>(doc: &Doc<P>, dead: &Dead) -> Vec<DocEdit<P>> {
    let mut seen: BTreeSet<(VarId, &StableName)> = BTreeSet::new();
    let mut out = Vec::new();
    for held in doc.vars().values() {
        let VarDef::Select(select) = held.def() else {
            continue;
        };
        let body = select.body.read;
        if of_dead(doc, dead, body) {
            continue;
        }
        let read = doc.read_in(body);
        let member = match select.body.is_indexed() {
            true => None,
            false => read_alone(doc, dead, body),
        };
        for name in &select.names {
            let to = of_member(member, returned(doc, dead, read, name));
            if to != *name
                && (doc.node(to.node).is_some() || read.brings_in(&to))
                && seen.insert((body, name))
            {
                out.push(DocEdit::Rebind {
                    body: Some(body),
                    from: name.clone(),
                    to,
                });
            }
        }
    }
    out
}
