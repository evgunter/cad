//! **A list of bodies**: what each entry of one shows, which entries an
//! operation takes the place of, and the list written back with every
//! other entry as it was.
//!
//! There are two kinds of list, a `⊔`'s operands and the product
//! ([`entries`], [`of_the_product`]), and an entry is more than a variable: a
//! member read, a family spliced in, less members or not, a piece of a
//! copy, a source.
//! So whoever rewrites a list keeps the [`Entry`]s it does not change,
//! and never builds one again from the variables it reads. What an entry
//! shows is [`shows`], for the picture, the takeovers and the product's
//! door alike, and what is left of one when some of it is taken is
//! [`left`]: a new kind of entry is a new arm in each. [`crate::group`]
//! still walks the variables of a `⊔`'s reads by itself
//! (`work/doors/the-groups-walk-a-lists-variables-and-not-what-its-entries-show.md`).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, EditError, Formula, KeptMember, Node, Operand, ProfileProgram,
    RecipeNodeId, Recording, Spell, VarId,
};

use crate::world::{Covers, ReadBody};

/// An entry as the document holds it.
pub type Stored = Spell<VarId>;

/// An entry as the edit doors take it.
pub type Written = Spell<Formula>;

/// **One entry of a list of bodies**, as it reads and as it is written.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// What it reads.
    pub reads: Stored,
    /// How it is written back.
    pub written: Rewritten,
}

/// **An entry as a list takes it back**, by which list that is.
#[derive(Debug, Clone, PartialEq)]
pub struct Rewritten {
    /// In the list that holds it: each variable it reads by itself, an
    /// anonymous one too.
    pub kept: Written,
    /// In another list, or on its own: what it reads through an anonymous
    /// variable written out, since such a variable has one reader.
    pub afresh: Written,
}

impl Rewritten {
    /// An entry no list holds yet, reading `read`: spliced in where that
    /// is a family (D10 `[repetition]`).
    pub fn new(doc: &Doc<ProfileProgram>, read: Operand) -> Self {
        listing(doc, read).into()
    }

    /// The read by which the product slot itself reads this alone, or
    /// `None` for some members of a family, one or all but some, which
    /// only a list reads.
    fn slot_read(&self, doc: &Doc<ProfileProgram>) -> Option<Operand> {
        let read = self.afresh.read();
        let member = read.is_indexed()
            || !self.afresh.left_out().is_empty()
            || match &read.read {
                Operand::Source(body) => body.is_indexed(),
                other => crate::world::read_var(doc, other)
                    .is_some_and(|var| doc.through_sources(var).is_indexed()),
            };
        (!member).then(|| read.read.clone())
    }
}

/// An entry an action made, held by no list yet.
impl From<Written> for Rewritten {
    fn from(entry: Written) -> Self {
        Self {
            kept: entry.clone(),
            afresh: entry,
        }
    }
}

/// `entry` leaving out the members at `keys` too, where it splices a
/// family in: the ones it leaves out already as they were written.
fn less(mut entry: Written, keys: &[Vec<Formula>]) -> Written {
    if let Spell::All { less, .. } = &mut entry {
        less.extend(keys.iter().cloned());
    }
    entry
}

/// The members at the index values `keys`, as a list writes them.
fn keys_written(keys: &[Vec<i64>]) -> Vec<Vec<Formula>> {
    let key = |key: &Vec<i64>| key.iter().map(|&value| Formula::count(value)).collect();
    keys.iter().map(key).collect()
}

impl Rewritten {
    /// This entry leaving out the members at `keys` too, where it splices
    /// a family in.
    pub fn leaving_out(self, keys: &[Vec<i64>]) -> Self {
        let keys = keys_written(keys);
        Self {
            kept: less(self.kept, &keys),
            afresh: less(self.afresh, &keys),
        }
    }
}

impl Entry {
    /// **The entry reading `var`**, in no list yet.
    pub fn of(doc: &Doc<ProfileProgram>, var: VarId) -> Self {
        Self {
            reads: doc.spell(var, BodyRead::plain(var)),
            written: doc
                .spell(var, BodyRead::plain(written_out(doc, var)))
                .into(),
        }
    }

    /// This entry leaving out the members `other` does, where both splice
    /// a family in: for one that takes `other`'s place, of a family keyed
    /// alike.
    pub fn leaving_out_as(mut self, other: &Entry) -> Self {
        if let Spell::All { less, .. } = &mut self.reads {
            less.extend(other.reads.left_out().iter().cloned());
        }
        let keys = other.written.afresh.left_out();
        self.written = Rewritten {
            kept: less(self.written.kept, keys),
            afresh: less(self.written.afresh, keys),
        };
        self
    }

    /// Whether it reads one member of a family by its index.
    pub fn is_member(&self) -> bool {
        self.reads.read().is_indexed()
    }

    /// Whether, in the product's list, it shows the body at `body` of its
    /// family and no other.
    pub fn shows_only(&self, doc: &Doc<ProfileProgram>, body: u32) -> bool {
        shows(doc, RecipeNodeId::WORLD, &self.reads)
            .is_some_and(|shown| shown.covers == Covers::Only(BTreeSet::from([body])))
    }

    /// The variable read: for a member read, its family.
    pub fn var(&self) -> VarId {
        self.reads.read().read
    }

    /// Whether it reads `var` itself, or its family less some members,
    /// and no one member of it.
    pub fn is_whole(&self, var: VarId) -> bool {
        self.var() == var && !self.is_member()
    }
}

/// The entry that lists `read`: spliced in where that is a family (D10
/// `[repetition]`).
pub fn listing(doc: &Doc<ProfileProgram>, read: Operand) -> Written {
    let var = crate::world::read_var(doc, &read);
    let read = BodyRead::plain(read);
    match var {
        Some(var) => doc.spell(var, read),
        None => Spell::One(read),
    }
}

/// `var` as a reader of its own writes it: [`Doc::written_operand`], and
/// an anonymous pick as the pick it is, which that answers by its id.
fn written_out(doc: &Doc<ProfileProgram>, var: VarId) -> Operand {
    match doc.pick(var) {
        Some(pick) if doc.var_name(var).is_none() => {
            Operand::pick(Operand::Var(pick.placement), pick.of.clone())
        }
        _ => doc.written_operand(var),
    }
}

/// **The entries of the `⊔` `list`**, in order; none for any other node
/// ([`editor_core::continuation::entries`]).
pub fn entries(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<Entry> {
    if !matches!(doc.node(list), Some(Node::Assemble { .. })) {
        return Vec::new();
    }
    editor_core::continuation::entries(doc, list)
        .unwrap_or_default()
        .into_iter()
        .map(|mut entry| {
            let read = entry.afresh.read_mut();
            if let Operand::Var(var) = read.read {
                read.read = written_out(doc, var);
            }
            Entry {
                reads: entry.reads,
                written: Rewritten {
                    kept: entry.kept,
                    afresh: entry.afresh,
                },
            }
        })
        .collect()
}

/// **The product's entries** (D10 `[operations]`): those of the `⊔` its
/// slot reads, or its one read; empty where it reads nothing or a body
/// that is gone. One `⊔` deep: [`crate::world::Picture::product`] is
/// every `⊔` as its pieces.
pub fn of_the_product(doc: &Doc<ProfileProgram>) -> Vec<Entry> {
    let Some(var) = doc.product() else {
        return Vec::new();
    };
    match doc.operation_of(var) {
        None => Vec::new(),
        // A piece of a copy, or a source, is no `⊔`'s own output.
        Some(at) if doc.defined_by(var).is_some() => match doc.node(at) {
            None => Vec::new(),
            Some(Node::Assemble { .. }) => entries(doc, at),
            Some(_) => vec![Entry::of(doc, var)],
        },
        Some(_) => vec![Entry::of(doc, var)],
    }
}

/// **What the entry `entry` of `list` shows** ([`ReadBody`]), `list` the
/// world for the product's; `None` for a read of no body.
pub fn shows(doc: &Doc<ProfileProgram>, list: RecipeNodeId, entry: &Stored) -> Option<ReadBody> {
    let read = entry.read();
    let shown = crate::world::shown_by(doc, list, read.read, &read.at)?;
    if entry.left_out().is_empty() {
        return Some(shown);
    }
    // A list inside a binder lists for each of its own members: what any of
    // them does.
    let alone = doc
        .node_reach(list)
        .chain()
        .is_none_or(|indices| indices.is_empty());
    let readers: Vec<Option<&KeptMember>> = match doc.members(list) {
        Some(members) if !alone => members.iter().map(Some).collect(),
        _ => vec![None],
    };
    let lists = |member: &KeptMember| {
        readers.iter().any(|&reader| {
            let value = |key: &[VarId]| key.iter().map(|&at| doc.count_at(at, reader)).collect();
            entry.lists(&member.at, value) != Some(false)
        })
    };
    let out: BTreeSet<u32> = (0u32..)
        .zip(doc.members(shown.node).into_iter().flatten())
        .filter(|(_, member)| !lists(member))
        .flat_map(|(at, _)| bodies_of_member(doc, shown.node, at))
        .collect();
    let covers = match &shown.covers {
        Covers::AllBut(but) => Covers::AllBut(&out | but),
        Covers::Only(bodies) => Covers::Only(bodies - &out),
    };
    Some(ReadBody { covers, ..shown })
}

/// The bodies that member `member` of the family `node` is in its value:
/// itself, or for a split of each member its two halves.
fn bodies_of_member(doc: &Doc<ProfileProgram>, node: RecipeNodeId, member: u32) -> Vec<u32> {
    if matches!(doc.node(node), Some(Node::Split { .. })) {
        [0, 1]
            .map(|port| crate::world::half_body(member, port))
            .to_vec()
    } else {
        vec![member]
    }
}

/// The family that `var` reads whole, or a half of each member of, and how
/// many members it has; `None` where it reads one body.
fn family_read(doc: &Doc<ProfileProgram>, var: VarId) -> Option<(ReadBody, u32)> {
    let source = doc.through_sources(var);
    let family = crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[])?;
    if source.is_indexed() || family.piece.is_some() {
        return None;
    }
    let count = crate::world::members_of(doc, family.node)?.len();
    Some((family, u32::try_from(count).ok()?))
}

/// **The member that body `body` of what `var` reads is of**, by its place
/// in the family: itself, or of a split of each member the one it is a half
/// of. `None` where `var` reads no family, or it has no such member.
pub fn member_at(doc: &Doc<ProfileProgram>, var: VarId, body: u32) -> Option<u32> {
    let (family, count) = family_read(doc, var)?;
    let split = matches!(doc.node(family.node), Some(Node::Split { .. }));
    let member = if split {
        crate::world::half_at(body).0
    } else {
        body
    };
    (member < count).then_some(member)
}

/// **The members of the family `var` reads that `entries`, those of
/// `list`, show**, and how many it has; `is_it` says which reads are of
/// it. `None` where `var` reads no family.
pub fn members_shown(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, &[Entry]),
    var: VarId,
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<(u32, BTreeSet<u32>)> {
    let (family, count) = family_read(doc, var)?;
    let shown: Vec<Covers> = entries
        .iter()
        .filter(|entry| is_it(entry.var()))
        .filter_map(|entry| Some((entry.is_member(), shows(doc, list, &entry.reads)?.covers)))
        // A member read past the family's end shows nothing.
        .filter(|(member, covers)| !member || matches!(covers, Covers::Only(_)))
        .map(|(_, covers)| covers)
        .collect();
    let shows = |member: &u32| {
        let bodies = bodies_of_member(doc, family.node, *member);
        bodies
            .into_iter()
            .filter(|&body| family.covers.covers(body))
            .any(|body| shown.iter().any(|covers| covers.covers(body)))
    };
    Some((count, (0..count).filter(shows).collect()))
}

/// **Whether `entries`, those of `list`, show the body asked of**: body
/// `body` of what `var` reads, for a family its member there, or any
/// member where it is asked of whole.
pub fn holds(
    doc: &Doc<ProfileProgram>,
    of: (RecipeNodeId, &[Entry]),
    (var, body): (VarId, Option<u32>),
    is_it: &dyn Fn(VarId) -> bool,
) -> bool {
    of.1.iter().any(|entry| is_it(entry.var()))
        && members_shown(doc, of, var, is_it).is_none_or(|(_, shown)| match body {
            Some(body) => member_at(doc, var, body).is_some_and(|at| shown.contains(&at)),
            None => !shown.is_empty(),
        })
}

/// **`entries`, those of `list`, with the members `at` of the family `var`
/// back in**, `is_it` saying which reads are of it: the entry that leaves
/// one out leaves it out no more, and one that no entry leaves out is an
/// entry of its own after the rest.
pub fn with_members(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    (var, at): (VarId, &BTreeSet<u32>),
    is_it: &dyn Fn(VarId) -> bool,
) -> Vec<Rewritten> {
    let node = doc.operation_of(doc.through_sources(var).read);
    let mut absent = at.clone();
    let mut out: Vec<Rewritten> = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut written = entry.written;
        if is_it(entry.reads.read().read) {
            let stays: Vec<bool> = entry
                .reads
                .left_out()
                .iter()
                .map(|key| {
                    let member = node
                        .and_then(|node| crate::world::members_read(doc, list, node, key))
                        .and_then(|members| members.first().copied());
                    !member.is_some_and(|member| absent.remove(&member))
                })
                .collect();
            for entry in [&mut written.kept, &mut written.afresh] {
                if let Spell::All { less, .. } = entry {
                    let mut stays = stays.iter();
                    less.retain(|_| stays.next().copied().unwrap_or(true));
                }
            }
        }
        out.push(written);
    }
    let values = node.and_then(|node| crate::world::members_of(doc, node));
    for (_, key) in (0u32..)
        .zip(values.unwrap_or_default())
        .filter(|(at, _)| absent.contains(at))
    {
        let index = key.into_iter().map(Formula::count).collect();
        out.push(Spell::One(BodyRead::indexed(written_out(doc, var), index)).into());
    }
    out
}

/// **`entries`, those of `list`, without member `at` of the family that
/// `is_it` answers to**: an entry reading it alone goes, and one that
/// splices the family in leaves it out, and stays though it then shows
/// nothing, as [`left`] keeps one that is used up. Empty where the list
/// would show no body at all, and `None` where no entry shows the member.
pub fn without_member(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    at: u32,
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<Vec<Rewritten>> {
    let mut found = false;
    let mut shows_a_body = false;
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let shown = shows(doc, list, &entry.reads);
        let bodied = shown.as_ref().is_none_or(|shown| holds_a_body(doc, shown));
        let shown = shown
            .filter(|shown| is_it(entry.var()) && shown.piece.is_none())
            .filter(|shown| {
                let bodies = bodies_of_member(doc, shown.node, at).into_iter();
                bodies.into_iter().any(|body| shown.covers.covers(body))
            });
        let Some(shown) = shown else {
            shows_a_body |= bodied;
            out.push(entry.written);
            continue;
        };
        if !entry.reads.is_splice() {
            // A read that names several, one in each of its reader's own
            // members, is no one member's to drop.
            let own = BTreeSet::from_iter(bodies_of_member(doc, shown.node, at));
            if matches!(&shown.covers, Covers::Only(bodies) if bodies.is_subset(&own)) {
                found = true;
            } else {
                shows_a_body = true;
                out.push(entry.written);
            }
            continue;
        }
        let members = crate::world::members_of(doc, shown.node)?;
        found = true;
        shows_a_body |= (0u32..)
            .take(members.len())
            .filter(|&other| other != at)
            .flat_map(|other| bodies_of_member(doc, shown.node, other))
            .any(|body| shown.covers.covers(body));
        let key = members.into_iter().nth(usize::try_from(at).ok()?)?;
        out.push(entry.written.leaving_out(&[key]));
    }
    if !shows_a_body {
        out.clear();
    }
    found.then_some(out)
}

/// **How an operation makes its result of what it reads**, which says
/// which one of the bodies the result stands in for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Makes {
    /// One result that holds the material of every read: a union, or a
    /// feature on its one body.
    Joined,
    /// One result that holds what the reads share.
    Shared,
    /// The first read, cut by the others.
    Cut,
    /// Each member of the first read, a family, changed by itself, by the
    /// others where there are any.
    EachMember,
}

/// **What an operation made**, as the lists take it.
#[derive(Debug, Clone)]
pub enum Results {
    /// The entries that list its one result, several for a split.
    One(Vec<Written>),
    /// Families, each a result per member of the family it changed
    /// ([`Makes::EachMember`]).
    EachMember(Vec<Operand>),
}

/// **What the lists that show an operation's reads become**: the one rule
/// of a takeover (`crates/viewer/README.md`, *Where a new body lands*).
///
/// The result takes the place of the first operand that the product shows,
/// the body cut counted first; where the product shows none, of the first
/// operand that any list shows. It does so in every list that shows that
/// one body, and the other operands' entries go. The product shows what its
/// value holds, down its lists, copies and features ([`in_the_product`]).
///
/// **An operation on each member** puts each result in the place of the
/// member it changed. A list that shows none of the members it leaves
/// alone, the tool's entry included.
///
/// **A `⊔` that is an operand**, or that one lists, cannot list the result.
/// A union or a cut takes the other operands out of it instead, which
/// changes nothing the result is made of; so nothing else may read it
/// ([`Why::ReadBy`]). An intersection leaves it as it is.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// Each `⊔` that changes.
    pub lists: Vec<Rewrite>,
    /// What the product slot's own read becomes, where it changes.
    pub slot: Option<Vec<Piece>>,
    /// Why no list can be written.
    pub held: Option<Held>,
}

/// One `⊔` to be written.
#[derive(Debug, Clone)]
pub struct Rewrite {
    /// The `⊔`.
    pub list: RecipeNodeId,
    /// What it lists from now on.
    pub pieces: Vec<Piece>,
    /// What the entries that change read.
    pub changed: Vec<VarId>,
}

/// One entry of a list to be written.
#[derive(Debug, Clone)]
pub enum Piece {
    /// An entry as it was.
    Kept(Written),
    /// The result.
    Result,
    /// The result of one member, read at these indices.
    Member(Vec<Formula>),
    /// The result of each member of a family but those at these indices.
    Family(Vec<Vec<Formula>>),
}

/// **A list that shows an operand and cannot give it up.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The operand it shows.
    pub read: VarId,
    /// The `⊔`.
    pub list: RecipeNodeId,
    /// Why.
    pub why: Why,
}

/// **Why a list cannot give an operand up** ([`Held`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// This operand is built from the list, which would list what is made
    /// of itself.
    Built(RecipeNodeId),
    /// The list is a tool that holds the whole body it would cut.
    Cuts,
    /// This node reads the list too, and would lose the operand by it.
    ReadBy(RecipeNodeId),
    /// The product reads the list too.
    ReadByTheProduct,
    /// The list is an operand, and every body it lists is another.
    Emptied,
    /// Every body of the list to be cut is a tool.
    CutAway,
}

/// One body: a node, and its place in the node's value. `None` for the
/// value of a node that has no body, or whose count does not evaluate.
type Body = (RecipeNodeId, Option<u32>);

/// The bodies that `read` reads.
fn bodies(doc: &Doc<ProfileProgram>, read: &ReadBody) -> Vec<Body> {
    let every = match &read.covers {
        Covers::Only(bodies) => bodies.clone(),
        covers => covers.within(crate::world::body_count(doc, read.node).unwrap_or(0)),
    };
    if every.is_empty() {
        return vec![(read.node, None)];
    }
    every.into_iter().map(|at| (read.node, Some(at))).collect()
}

/// An entry of a list, and what is [`left`] of it, `None` where it stays.
type Read = (Entry, Option<Vec<Written>>);

/// Whether the reads `taken` hold all that `shown` shows.
fn hold(doc: &Doc<ProfileProgram>, taken: &[ReadBody], shown: &ReadBody) -> bool {
    let of_it = || taken.iter().filter(|taken| taken.node == shown.node);
    if shown.piece.is_some() && of_it().any(|taken| taken.piece == shown.piece) {
        return true;
    }
    let whole: Vec<&Covers> = of_it()
        .filter(|taken| taken.piece.is_none())
        .map(|taken| &taken.covers)
        .collect();
    let held = |body: u32| whole.iter().any(|covers| covers.covers(body));
    !whole.is_empty()
        && match &shown.covers {
            Covers::Only(bodies) => bodies.iter().all(|&body| held(body)),
            Covers::AllBut(_) if whole.contains(&&Covers::all()) => true,
            covers => crate::world::body_count(doc, shown.node)
                .is_some_and(|count| covers.within(count).into_iter().all(held)),
        }
}

/// **What is left of `entry` once the bodies in `taken` have gone from
/// it**: nothing, where it reads one body that they are, or a family that
/// one of them reads whole; and of a family of which they are members, the
/// entry less those, even where none is left: the members that a larger
/// count adds are in the list still (DESIGN `[repetition]`). `None` for an
/// entry that stays as it is: it shows none of them, or no entry spells the
/// rest of it (a body two reads share), and what was not read is never
/// dropped. The writing half of [`shows`].
fn left(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    entry: &Entry,
    taken: &[ReadBody],
) -> Option<Vec<Written>> {
    // A list in a binder that reads a member at its own index reads
    // another in each, so no one result stands for it.
    if entry.is_member()
        && doc
            .node_reach(list)
            .chain()
            .is_none_or(|indices| !indices.is_empty())
    {
        return None;
    }
    let shown = shows(doc, list, &entry.reads)?;
    let whole = !entry.reads.is_splice() || shown.piece.is_some() || {
        let count = crate::world::members_of(doc, shown.node).map_or(0, |members| members.len());
        taken.iter().any(|read| {
            read.node == shown.node
                && read.piece.is_none()
                && match &read.covers {
                    covers @ Covers::AllBut(_) => *covers == Covers::all(),
                    // A half of each member; of a family of one, its member's.
                    Covers::Only(read_of) => {
                        let mut each = (0u32..).zip(0..count);
                        count > 1
                            && each.all(|(member, _)| {
                                let of_it = bodies_of_member(doc, shown.node, member);
                                of_it.iter().any(|body| read_of.contains(body))
                            })
                            && hold(doc, core::slice::from_ref(read), &shown)
                    }
                }
        })
    };
    if whole {
        return hold(doc, taken, &shown).then(Vec::new);
    }
    less_met(doc, &shown, &entry.written.kept, taken).map(|rest| vec![rest])
}

/// `written`, a family's entry that shows `shown`, leaving out the members
/// of which `met` holds all that it shows; `None` where there are none.
fn less_met(
    doc: &Doc<ProfileProgram>,
    shown: &ReadBody,
    written: &Written,
    met: &[ReadBody],
) -> Option<Written> {
    let went = |member: u32| {
        let of_it = bodies_of_member(doc, shown.node, member).into_iter();
        let bodies: BTreeSet<u32> = of_it.filter(|&body| shown.covers.covers(body)).collect();
        let covers = Covers::Only(bodies);
        covers != Covers::Only(BTreeSet::new())
            && hold(
                doc,
                met,
                &ReadBody {
                    covers,
                    ..shown.clone()
                },
            )
    };
    let gone: Vec<Vec<i64>> = (0u32..)
        .zip(crate::world::members_of(doc, shown.node)?)
        .filter(|&(member, _)| went(member))
        .map(|(_, values)| values)
        .collect();
    (!gone.is_empty()).then(|| less(written.clone(), &keys_written(&gone)))
}

/// Whether `shown` is any body, and not a family less all its members.
pub fn holds_a_body(doc: &Doc<ProfileProgram>, shown: &ReadBody) -> bool {
    match &shown.covers {
        Covers::Only(bodies) => !bodies.is_empty(),
        covers => crate::world::body_count(doc, shown.node)
            .is_none_or(|count| !covers.within(count).is_empty()),
    }
}

/// **How much of what an entry shows is new**, beside the bodies met
/// ([`unmet`]).
pub enum Unmet {
    /// All of it: the entry stands as it is written.
    All,
    /// Some members of the family it reads: the entry less those met.
    Some(Written),
    /// None.
    Nothing,
}

/// **What `written`, an entry that shows `shown`, adds to the bodies in
/// `met`**, so that a list holds each body once: a member at a time, since
/// two entries may each show some of one family.
pub fn unmet(
    doc: &Doc<ProfileProgram>,
    shown: &ReadBody,
    written: &Written,
    met: &[ReadBody],
) -> Unmet {
    if holds_a_body(doc, shown) && hold(doc, met, shown) {
        return Unmet::Nothing;
    }
    let family = written.is_splice() && shown.piece.is_none();
    match family.then(|| less_met(doc, shown, written, met)).flatten() {
        Some(rest) => Unmet::Some(rest),
        None => Unmet::All,
    }
}

/// The nodes that `from` and what it is made of come to
/// ([`crate::world::made_of`]), going on from each that `through` admits. A
/// piece of a copy is that piece, so nothing of what the copy copies is
/// reached by it.
fn down(
    doc: &Doc<ProfileProgram>,
    from: RecipeNodeId,
    through: impl Fn(&Node<ProfileProgram>) -> bool,
) -> BTreeSet<RecipeNodeId> {
    let mut found = BTreeSet::new();
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        if doc.node(at).is_some_and(&through) && found.insert(at) {
            let held = crate::world::made_of(doc, at).into_iter();
            next.extend(
                held.filter(|read| read.piece.is_none())
                    .map(|read| read.node),
            );
        }
    }
    found
}

/// The `⊔`s that `node` is, or lists at any depth, each as itself and not
/// as a copy.
fn nest(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    down(doc, node, |node| matches!(node, Node::Assemble { .. }))
}

/// The nodes that the product's value holds, through its lists, their
/// copies, and what a feature made of one.
fn in_the_product(doc: &Doc<ProfileProgram>) -> BTreeSet<RecipeNodeId> {
    let slot = doc.product().map(|var| Entry::of(doc, var));
    slot.and_then(|slot| shows(doc, RecipeNodeId::WORLD, &slot.reads))
        .filter(|read| read.piece.is_none())
        .map(|read| down(doc, read.node, |_| true))
        .unwrap_or_default()
}

/// The nodes that read `node` themselves.
fn readers(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<RecipeNodeId> {
    let mut ids = doc.ids().to_vec();
    ids.retain(|&id| doc.upstream(id).contains(&node));
    ids
}

/// The node that `list` is a tool of, or an operand of an intersection of,
/// itself or in a list, a union or a copy: one that a body going out of the list
/// would change in another way than by losing it.
fn shapes(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Option<RecipeNodeId> {
    let mut seen = BTreeSet::new();
    let mut next = vec![list];
    while let Some(at) = next.pop() {
        if !seen.insert(at) {
            continue;
        }
        for reader in readers(doc, at) {
            let held = crate::world::made_of(doc, reader);
            match doc.node(reader) {
                Some(Node::Intersect { .. }) => return Some(reader),
                Some(Node::Subtract { .. }) if held.iter().all(|read| read.node != at) => {
                    return Some(reader);
                }
                Some(node)
                    if matches!(node, Node::Assemble { .. } | Node::Union { .. })
                        || node.makes_a_copy() =>
                {
                    next.push(reader);
                }
                _ => {}
            }
        }
    }
    None
}

/// What an operation reads, and what is in the lists it touches.
struct Planning<'d> {
    doc: &'d Doc<ProfileProgram>,
    makes: Makes,
    /// The first read: the body cut, or the family changed.
    first: Vec<ReadBody>,
    /// Every read.
    taken: Vec<ReadBody>,
    /// The `⊔`s that are operands or are listed by one.
    nested: BTreeSet<RecipeNodeId>,
    /// Those that are tools, or are listed by one.
    tools: BTreeSet<RecipeNodeId>,
}

impl<'d> Planning<'d> {
    fn of(doc: &'d Doc<ProfileProgram>, reads: Vec<Option<ReadBody>>, makes: Makes) -> Self {
        let nests = |reads: &[Option<ReadBody>]| -> BTreeSet<RecipeNodeId> {
            let whole = reads.iter().flatten().filter(|read| read.piece.is_none());
            whole.flat_map(|read| nest(doc, read.node)).collect()
        };
        let cuts = matches!(makes, Makes::Cut | Makes::EachMember);
        Self {
            doc,
            makes,
            first: reads.first().cloned().flatten().into_iter().collect(),
            nested: nests(&reads),
            tools: nests(reads.get(1..).filter(|_| cuts).unwrap_or_default()),
            taken: reads.into_iter().flatten().collect(),
        }
    }

    /// Each entry of `list` with what is left of it: of a list that a tool
    /// is or lists, the body cut stays, since it is cut away there.
    fn read(&self, list: RecipeNodeId) -> Vec<Read> {
        let others = &self.taken[self.first.len().min(self.taken.len())..];
        let taken = if self.tools.contains(&list) {
            others
        } else {
            &self.taken[..]
        };
        entries(self.doc, list)
            .into_iter()
            .map(|entry| {
                let left = left(self.doc, list, &entry, taken);
                (entry, left)
            })
            .collect()
    }

    fn shown(&self, list: RecipeNodeId, entry: &Entry) -> Vec<Body> {
        shows(self.doc, list, &entry.reads)
            .map(|read| bodies(self.doc, &read))
            .unwrap_or_default()
    }

    /// Whether `entry` is of the family that each member's result changes.
    fn of_the_family(&self, list: RecipeNodeId, entry: &Entry) -> bool {
        self.makes == Makes::EachMember && left(self.doc, list, entry, &self.first).is_some()
    }

    /// `list` cannot give up the first body that it would, for `why`.
    fn held(
        &self,
        changes: &BTreeMap<RecipeNodeId, Vec<Read>>,
        list: RecipeNodeId,
        why: Why,
    ) -> Held {
        let entries = changes.get(&list).into_iter().flatten();
        let gone = entries
            .filter(|(_, left)| left.is_some())
            .map(|(entry, _)| entry.var());
        let read = gone.chain(self.doc.output(list, 0)).next();
        Held {
            read: read.unwrap_or(VarId::WORLD),
            list,
            why,
        }
    }

    /// Why the tool `list` cannot cut: it holds the whole body cut.
    fn cuts_away(&self) -> Option<Held> {
        self.tools.iter().find_map(|&list| {
            let entries = entries(self.doc, list);
            let shown: Vec<ReadBody> = entries
                .iter()
                .filter_map(|entry| shows(self.doc, list, &entry.reads))
                .collect();
            let whole = |first: &ReadBody| hold(self.doc, &shown, first);
            let entry = entries.iter().find(|entry| {
                shows(self.doc, list, &entry.reads)
                    .is_some_and(|read| self.first.iter().any(|first| first.node == read.node))
            });
            entry
                .filter(|_| !self.first.is_empty() && self.first.iter().all(whole))
                .map(|entry| Held {
                    read: entry.var(),
                    list,
                    why: Why::Cuts,
                })
        })
    }

    /// Why the operand `list` cannot give up its entries in `changes`: what
    /// else reads it, or a list that lists it, would lose them too. A list
    /// that gives its own entry of it up in this press does not.
    fn read_elsewhere(
        &self,
        list: RecipeNodeId,
        changes: &BTreeMap<RecipeNodeId, Vec<Read>>,
        slot: Option<&Entry>,
    ) -> Option<Why> {
        let doc = self.doc;
        let gives_up = |reader: RecipeNodeId, at: RecipeNodeId| {
            changes.get(&reader).is_some_and(|entries| {
                entries
                    .iter()
                    .filter(|(entry, _)| self.shown(reader, entry).contains(&(at, Some(0))))
                    .all(|(_, left)| left.is_some())
            })
        };
        let mut seen = BTreeSet::new();
        let mut next = vec![list];
        while let Some(at) = next.pop() {
            if !seen.insert(at) {
                continue;
            }
            for reader in readers(doc, at) {
                if self.nested.contains(&reader) {
                    next.push(reader);
                } else if !gives_up(reader, at) {
                    return Some(Why::ReadBy(reader));
                }
            }
            let product = doc.product().and_then(|var| doc.operation_of(var));
            if product == Some(at) && slot.is_none() {
                return Some(Why::ReadByTheProduct);
            }
        }
        None
    }
}

impl Plan {
    /// What the lists of `doc` become once an operation that `makes` its
    /// result has read `reads`, in order. A read that does not say which
    /// body it is (a member out of the family's range) takes nothing.
    pub fn of<'r>(
        doc: &Doc<ProfileProgram>,
        reads: impl IntoIterator<Item = &'r BodyRead<Formula>>,
        makes: Makes,
    ) -> Self {
        let reads = reads.into_iter().map(|read| read_by(doc, read)).collect();
        let on = Planning::of(doc, reads, makes);
        on.written().unwrap_or_else(|held| Self {
            held: Some(held),
            ..Self::default()
        })
    }

    /// Whether the product slot comes to read the result alone.
    pub fn slot_is_the_result(&self) -> bool {
        matches!(self.slot.as_deref(), Some([Piece::Result]))
    }
}

impl Planning<'_> {
    /// Each list with an entry taken.
    fn changes(&self) -> BTreeMap<RecipeNodeId, Vec<Read>> {
        let lists = self.doc.ids().into_iter();
        lists
            // What two operands share is not theirs without what one lists.
            .filter(|list| !(self.makes == Makes::Shared && self.nested.contains(list)))
            .map(|list| (list, self.read(list)))
            .filter(|(_, entries)| entries.iter().any(|(_, left)| left.is_some()))
            .filter(|(list, entries)| {
                self.makes != Makes::EachMember
                    || entries
                        .iter()
                        .any(|(entry, _)| self.of_the_family(*list, entry))
            })
            .collect()
    }

    /// The body whose place the result takes.
    fn stands(
        &self,
        changes: &BTreeMap<RecipeNodeId, Vec<Read>>,
        slot: Option<&Entry>,
    ) -> Option<Body> {
        let product = in_the_product(self.doc);
        let slot = slot.map(|entry| self.shown(RecipeNodeId::WORLD, entry));
        let shown = |body: &Body, only_product: bool| {
            slot.as_ref().is_some_and(|slot| slot.contains(body))
                || changes.iter().any(|(&list, entries)| {
                    !self.nested.contains(&list)
                        && (!only_product || product.contains(&list))
                        && entries.iter().any(|(entry, left)| {
                            left.is_some() && self.shown(list, entry).contains(body)
                        })
                })
        };
        let every: Vec<Body> = (self.taken.iter())
            .flat_map(|read| bodies(self.doc, read))
            .collect();
        [true, false]
            .into_iter()
            .find_map(|only| every.iter().find(|body| shown(body, only)).copied())
    }

    fn written(&self) -> Result<Plan, Held> {
        let doc = self.doc;
        if let Some(held) = self.cuts_away() {
            return Err(held);
        }
        let mut changes = self.changes();
        let slot = doc
            .product()
            .map(|var| Entry::of(doc, var))
            .filter(|entry| left(doc, RecipeNodeId::WORLD, entry, &self.taken).is_some())
            .filter(|entry| {
                self.makes != Makes::EachMember || self.of_the_family(RecipeNodeId::WORLD, entry)
            });
        for (&list, entries) in &changes {
            let held = |why| self.held(&changes, list, why);
            let built = self.taken.iter().find(|read| {
                read.piece.is_none()
                    && !self.nested.contains(&read.node)
                    && doc.readers(list, false).contains(&read.node)
            });
            if let Some(built) = built {
                return Err(held(Why::Built(built.node)));
            }
            if self.nested.contains(&list) {
                if let Some(why) = self.read_elsewhere(list, &changes, slot.as_ref()) {
                    return Err(held(why));
                }
                if entries
                    .iter()
                    .all(|(_, left)| left.as_ref().is_some_and(Vec::is_empty))
                {
                    let cut = matches!(self.makes, Makes::Cut | Makes::EachMember);
                    let why = if cut && !self.tools.contains(&list) {
                        Why::CutAway
                    } else {
                        Why::Emptied
                    };
                    return Err(held(why));
                }
            }
        }

        let stands = self.stands(&changes, slot.as_ref());
        let becomes = |list, entry: &Entry, given: &mut bool| -> Vec<Piece> {
            if self.nested.contains(&list) {
                return Vec::new();
            }
            if self.of_the_family(list, entry) {
                let of_family = || Piece::Family(entry.written.afresh.left_out().to_vec());
                return vec![member_of(doc, list, entry).map_or_else(of_family, Piece::Member)];
            }
            let here = self.makes != Makes::EachMember
                && stands.is_some_and(|body| self.shown(list, entry).contains(&body));
            if here && !core::mem::replace(given, true) {
                vec![Piece::Result]
            } else {
                Vec::new()
            }
        };
        let pieces = |list, entries: &[Read]| -> (Vec<Piece>, bool) {
            let mut given = false;
            let mut pieces = Vec::new();
            for (entry, left) in entries {
                match left {
                    None => pieces.push(Piece::Kept(entry.written.kept.clone())),
                    Some(left) => {
                        pieces.extend(left.iter().cloned().map(Piece::Kept));
                        pieces.extend(becomes(list, entry, &mut given));
                    }
                }
            }
            (pieces, given)
        };
        // A list left with nothing goes out of each that lists it, which
        // may leave that one with nothing.
        let mut emptied = BTreeSet::new();
        while let Some(list) = changes.iter().find_map(|(&list, entries)| {
            (!emptied.contains(&list) && pieces(list, entries).0.is_empty()).then_some(list)
        }) {
            emptied.insert(list);
            for reader in readers(doc, list) {
                match doc.node(reader) {
                    Some(Node::Assemble { .. }) => {}
                    Some(node) if node.makes_a_copy() => continue,
                    _ => return Err(self.held(&changes, list, Why::ReadBy(reader))),
                }
                let of_reader = changes.entry(reader).or_insert_with(|| self.read(reader));
                for (entry, left) in of_reader {
                    if self.shown(reader, entry).contains(&(list, Some(0))) {
                        *left = Some(Vec::new());
                    }
                }
            }
        }
        let mut lists: Vec<Rewrite> = Vec::new();
        for (&list, entries) in &changes {
            let (pieces, given) = pieces(list, entries);
            // A body that goes with no result in its place.
            let lost = !self.nested.contains(&list) && !given && self.makes != Makes::EachMember;
            if let Some(reader) = lost.then(|| shapes(doc, list)).flatten() {
                return Err(self.held(&changes, list, Why::ReadBy(reader)));
            }
            let gone = entries.iter().filter(|(_, left)| left.is_some());
            lists.push(Rewrite {
                list,
                pieces,
                changed: gone.map(|(entry, _)| entry.var()).collect(),
            });
        }
        Ok(Plan {
            slot: slot.map(|entry| {
                let left = left(doc, RecipeNodeId::WORLD, &entry, &self.taken);
                let left = left.into_iter().flatten().map(Piece::Kept);
                let becomes = becomes(RecipeNodeId::WORLD, &entry, &mut false);
                left.chain(becomes).collect()
            }),
            lists,
            held: None,
        })
    }
}

/// The index at which `entry` reads its one member of a family, itself or
/// through a source; `None` for a read of the family.
fn member_of(doc: &Doc<ProfileProgram>, list: RecipeNodeId, entry: &Entry) -> Option<Vec<Formula>> {
    if entry.is_member() {
        return Some(entry.written.afresh.read().at.clone());
    }
    let read = shows(doc, list, &entry.reads)?;
    let Covers::Only(bodies) = &read.covers else {
        return None;
    };
    let split = matches!(doc.node(read.node), Some(Node::Split { .. }));
    let at = *bodies.first()?;
    let at = if split {
        crate::world::half_at(at).0
    } else {
        at
    };
    if bodies.len() != 1 {
        return None;
    }
    let at = usize::try_from(at).ok()?;
    let values = crate::world::members_of(doc, read.node)?
        .into_iter()
        .nth(at)?;
    Some(values.into_iter().map(Formula::count).collect())
}

/// `pieces` as a list writes them, the results being `results`.
pub fn written(pieces: Vec<Piece>, results: &Results) -> Vec<Written> {
    pieces
        .into_iter()
        .flat_map(|piece| match (piece, results) {
            (Piece::Kept(entry), _) => vec![entry],
            (_, Results::One(entries)) => entries.clone(),
            (Piece::Result, Results::EachMember(families)) => families
                .iter()
                .map(|family| Spell::all(BodyRead::plain(family.clone())))
                .collect(),
            (Piece::Family(less), Results::EachMember(families)) => families
                .iter()
                .map(|family| Spell::less(BodyRead::plain(family.clone()), less.clone()))
                .collect(),
            (Piece::Member(at), Results::EachMember(families)) => families
                .iter()
                .map(|family| Spell::One(BodyRead::indexed(family.clone(), at.clone())))
                .collect(),
        })
        .collect()
}

/// What the one read `read` of an operation shows, its indices evaluated
/// in the document's own environment.
fn read_by(doc: &Doc<ProfileProgram>, read: &BodyRead<Formula>) -> Option<ReadBody> {
    match &read.read {
        // Written in place, each is what it reads.
        Operand::Source(body) if !read.is_indexed() => return read_by(doc, body),
        Operand::Pick { placement, of } => {
            let placement = crate::world::read_var(doc, placement)?;
            let shown = crate::world::shown_by(doc, RecipeNodeId::WORLD, placement, &[])?;
            let of = of.clone();
            return Some(ReadBody {
                piece: Some(pncad::document::Pick { placement, of }),
                ..shown
            });
        }
        _ => {}
    }
    let var = crate::world::read_var(doc, &read.read)?;
    let shown = crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[])?;
    let split = matches!(doc.node(shown.node), Some(Node::Split { .. }));
    let source = doc.through_sources(var);
    let values: Vec<i64> = if read.is_indexed() {
        let values = read.at.iter().map(|index| {
            let index = doc.resolve(index).ok()?;
            pncad::document::eval_count(&index, doc.nominal_env()).ok()
        });
        values.collect::<Option<_>>()?
    } else if source.is_indexed() {
        // A source of a member is that member or nothing.
        let values = source.at.iter().map(|&index| doc.count_at(index, None));
        values.collect::<Option<_>>()?
    } else {
        // A half whose members do not evaluate does not say which it is.
        let unsaid = split && matches!(shown.covers, Covers::AllBut(_));
        return (!unsaid).then_some(shown);
    };
    let members = crate::world::members_of(doc, shown.node)?;
    let at = members.iter().position(|member| *member == values)?;
    let at = u32::try_from(at).ok()?;
    let at = match doc.defined_by(source.read) {
        Some((_, port)) if split => crate::world::half_body(at, port),
        _ => at,
    };
    Some(ReadBody {
        covers: Covers::Only(BTreeSet::from([at])),
        ..shown
    })
}

/// **The product's list written as `list`** in `run`: read by the slot
/// itself where it is one body or one family, and else a `⊔`, the
/// product's own where it has one ([`crate::world::products_own_list`]),
/// which is deleted where the slot no longer reads it.
///
/// # Errors
///
/// The first door that refuses.
pub fn write_product(
    run: &mut Recording<'_, ProfileProgram>,
    list: Vec<Rewritten>,
) -> Result<(), EditError> {
    let own = crate::world::products_own_list(run.doc());
    let alone = match &list[..] {
        [one] => one.slot_read(run.doc()),
        _ => None,
    };
    let product = match (alone, own) {
        (Some(read), _) => Some(read),
        (None, _) if list.is_empty() => None,
        (None, Some(node)) => {
            let members = list.into_iter().map(|entry| entry.kept).collect();
            return set_list(run, node, members);
        }
        (None, None) => {
            let members = list.into_iter().map(|entry| entry.afresh).collect();
            Some(Operand::Node(run.insert(Node::Assemble {
                members: Bodies::Spelled(members),
            })?))
        }
    };
    run.apply(DocEdit::SetProduct { product })?;
    match own {
        Some(id) => run.apply(DocEdit::DeleteNode { id }).map(drop),
        None => Ok(()),
    }
}

/// The `⊔` `node` written to list `members`.
///
/// # Errors
///
/// The door's own.
pub fn set_list(
    run: &mut Recording<'_, ProfileProgram>,
    node: RecipeNodeId,
    members: Vec<Written>,
) -> Result<(), EditError> {
    run.apply(DocEdit::SetMembers {
        node,
        members: Bodies::Spelled(members),
    })
    .map(drop)
}
