//! **A list of bodies**: what each entry of one shows, which entries an
//! operation takes the place of, and the list written back with every
//! other entry as it was.
//!
//! There are two kinds of list, a `⊔`'s operands and the product
//! ([`entries`], [`product`]), and an entry is more than a variable: a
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

use std::collections::BTreeSet;

use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, EditError, Formula, Node, Operand, ProfileProgram,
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
pub fn product(doc: &Doc<ProfileProgram>) -> Vec<Entry> {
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
    let keys = entry.left_out();
    if keys.is_empty() {
        return Some(shown);
    }
    let out: BTreeSet<u32> = keys
        .iter()
        .filter_map(|key| crate::world::members_read(doc, list, shown.node, key))
        .flatten()
        .collect();
    Some(match &shown.covers {
        Covers::AllBut(but) => ReadBody {
            covers: Covers::AllBut(&out | but),
            ..shown
        },
        // A half of each member but those.
        Covers::Only(_) => ReadBody {
            of_half: crate::world::members_of(doc, shown.node)
                .map(|members| (0u32..).take(members.len()).collect::<BTreeSet<_>>())
                .map(|members| &members - &out),
            ..shown
        },
    })
}

/// **The members of the family `var` reads that `entries`, those of
/// `list`, show**, and how many it has; `is_it` says which reads are of
/// it. `None` where `var` reads no family whole.
pub fn members_shown(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, &[Entry]),
    var: VarId,
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<(u32, BTreeSet<u32>)> {
    let family = crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[])?;
    if family.covers != Covers::all() || family.piece.is_some() {
        return None;
    }
    let count = u32::try_from(crate::world::members_of(doc, family.node)?.len()).ok()?;
    let shown = entries
        .iter()
        .filter(|entry| is_it(entry.var()))
        .filter_map(|entry| Some((entry.is_member(), shows(doc, list, &entry.reads)?.covers)))
        // A member read past the family's end shows nothing.
        .filter(|(member, covers)| !member || matches!(covers, Covers::Only(_)))
        .flat_map(|(_, covers)| (0..count).filter(move |&at| covers.covers(at)))
        .collect();
    Some((count, shown))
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
            Some(at) => shown.contains(&at),
            None => !shown.is_empty(),
        })
}

/// **`entries`, the product's, with the members `at` of the family `var`
/// back in**: the entry that leaves one out leaves it out no more, and one
/// that no entry leaves out is an entry of its own after the rest.
pub fn with_members(
    doc: &Doc<ProfileProgram>,
    entries: Vec<Entry>,
    var: VarId,
    at: &BTreeSet<u32>,
) -> Vec<Rewritten> {
    let node = doc.operation_of(doc.through_sources(var).read);
    let mut absent = at.clone();
    let mut out: Vec<Rewritten> = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut written = entry.written;
        if crate::world::same_body(doc, entry.reads.read().read, var) {
            let stays: Vec<bool> = entry
                .reads
                .left_out()
                .iter()
                .map(|key| {
                    let member = node
                        .and_then(|node| {
                            crate::world::members_read(doc, RecipeNodeId::WORLD, node, key)
                        })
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
/// splices the family in leaves it out, or goes where it then shows
/// nothing. `None` where no entry shows it.
pub fn without_member(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    at: u32,
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<Vec<Rewritten>> {
    let mut found = false;
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let shown = shows(doc, list, &entry.reads)
            .filter(|shown| is_it(entry.var()) && shown.piece.is_none())
            .filter(|shown| shown.covers.covers(at));
        let Some(shown) = shown else {
            out.push(entry.written);
            continue;
        };
        if !entry.reads.is_splice() {
            // A read that names several, one in each of its reader's own
            // members, is no one member's to drop.
            if shown.covers == Covers::Only(BTreeSet::from([at])) {
                found = true;
            } else {
                out.push(entry.written);
            }
            continue;
        }
        let members = crate::world::members_of(doc, shown.node)?;
        found = true;
        let others = (0u32..)
            .take(members.len())
            .any(|other| other != at && shown.covers.covers(other));
        if others {
            let key = members.into_iter().nth(usize::try_from(at).ok()?)?;
            out.push(entry.written.leaving_out(&[key]));
        }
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
/// one body, and the other operands' entries go. An operation on each
/// member of that operand puts each result in the place of the member it
/// changed.
///
/// A `⊔` that is itself an operand cannot list the result. A union or a
/// cut takes the other operands out of it, at any depth, which changes
/// nothing the result is made of; an intersection leaves it as it is.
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

/// **A list that shows an operand and that another is made from**: written,
/// it would read itself, or change what the operand is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The operand it shows.
    pub read: VarId,
    /// The `⊔`.
    pub list: RecipeNodeId,
    /// The operand built from it; `None` where the `⊔` is a tool that holds
    /// the body it would cut.
    pub built: Option<RecipeNodeId>,
}

/// One body: a node, its place in the node's value, and for a half of a
/// split of each member of a family, the member.
type Body = (RecipeNodeId, u32, Option<u32>);

/// An entry of a list, and what is [`left`] of it, `None` where it stays.
type Read = (Entry, Option<Vec<Written>>);

/// The bodies that `read` reads. One of a node whose count is unknown or
/// zero answers its first, which stands for the node.
fn bodies(doc: &Doc<ProfileProgram>, read: &ReadBody) -> Vec<Body> {
    let node = read.node;
    let every: Vec<u32> = match &read.covers {
        Covers::Only(bodies) => bodies.iter().copied().collect(),
        Covers::AllBut(but) => (0..crate::world::body_count(doc, node).unwrap_or(0))
            .filter(|body| !but.contains(body))
            .collect(),
    };
    let first = every.is_empty().then_some(0);
    let members = match &read.of_half {
        Some(members) => members.iter().copied().map(Some).collect(),
        None if matches!(doc.node(node), Some(Node::Split { .. })) => {
            let count = crate::world::members_of(doc, node).map(|members| members.len());
            count.map_or_else(
                || vec![None],
                |count| (0u32..).take(count).map(Some).collect(),
            )
        }
        None => vec![None],
    };
    every
        .into_iter()
        .chain(first)
        .flat_map(|at| members.iter().map(move |&member| (node, at, member)))
        .collect()
}

/// Whether the reads `taken` hold all that `shown` shows.
fn hold(doc: &Doc<ProfileProgram>, taken: &[ReadBody], shown: &ReadBody) -> bool {
    let of_it = || taken.iter().filter(|taken| taken.node == shown.node);
    if shown.piece.is_some() && of_it().any(|taken| taken.piece == shown.piece) {
        return true;
    }
    // A half of some members holds no other member's.
    if let Some(members) = &shown.of_half {
        let of_member = |member| {
            of_it().any(|taken| {
                taken.piece.is_none()
                    && matches!((&taken.covers, &shown.covers), (Covers::Only(held), Covers::Only(half))
                        if half.is_subset(held))
                    && taken.of_half.as_ref().is_none_or(|held| held.contains(member))
            })
        };
        return !members.is_empty() && members.iter().all(of_member);
    }
    let whole: Vec<&Covers> = of_it()
        .filter(|taken| taken.piece.is_none() && taken.of_half.is_none())
        .map(|taken| &taken.covers)
        .collect();
    let held = |body: u32| whole.iter().any(|covers| covers.covers(body));
    !whole.is_empty()
        && match &shown.covers {
            Covers::Only(bodies) => bodies.iter().all(|&body| held(body)),
            Covers::AllBut(_) if whole.contains(&&Covers::all()) => true,
            Covers::AllBut(but) => crate::world::body_count(doc, shown.node)
                .is_some_and(|count| (0..count).all(|body| but.contains(&body) || held(body))),
        }
}

/// **What is left of `entry` once the bodies in `taken` have gone from
/// it**: nothing, where it shows no more than they are, or, of a family,
/// the entry less them. `None` for an entry that stays as it is: it shows
/// none of them, or no entry spells the rest of it (a body two reads
/// share), and what was not read is never dropped. The writing half of
/// [`shows`].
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
    if hold(doc, taken, &shown) {
        return Some(Vec::new());
    }
    if !entry.reads.is_splice() || shown.piece.is_some() {
        return None;
    }
    let member = |at: u32| {
        let at = BTreeSet::from([at]);
        if matches!(doc.node(shown.node), Some(Node::Split { .. })) {
            let shows = shown.of_half.as_ref().is_none_or(|of| at.is_subset(of));
            shows.then(|| ReadBody {
                of_half: Some(at),
                ..shown.clone()
            })
        } else {
            let shows = at.iter().all(|&at| shown.covers.covers(at));
            shows.then(|| ReadBody {
                covers: Covers::Only(at),
                ..shown.clone()
            })
        }
    };
    let gone: Vec<Vec<i64>> = (0u32..)
        .zip(crate::world::members_of(doc, shown.node)?)
        .filter(|&(at, _)| member(at).is_some_and(|member| hold(doc, taken, &member)))
        .map(|(_, values)| values)
        .collect();
    (!gone.is_empty()).then(|| vec![less(entry.written.kept.clone(), &keys_written(&gone))])
}

/// The `⊔`s that `node` is, or lists at any depth, each as itself and not
/// as a copy.
fn nest(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    let mut found = BTreeSet::new();
    let mut next = vec![node];
    while let Some(at) = next.pop() {
        if let Some(Node::Assemble { members }) = doc.node(at)
            && found.insert(at)
        {
            let entries = members.entries();
            let shown = entries.iter().filter_map(|entry| shows(doc, at, entry));
            next.extend(
                shown
                    .filter(|read| read.piece.is_none())
                    .map(|read| read.node),
            );
        }
    }
    found
}

/// The `⊔`s whose entries the product shows: its own, and each that one of
/// them lists or a copy of which it shows.
fn in_the_product(doc: &Doc<ProfileProgram>) -> BTreeSet<RecipeNodeId> {
    let mut found = BTreeSet::new();
    let slot = doc.product().and_then(|var| doc.operation_of(var));
    let mut next: Vec<RecipeNodeId> = slot.into_iter().collect();
    let mut seen = BTreeSet::new();
    while let Some(at) = next.pop() {
        if !seen.insert(at) {
            continue;
        }
        if let Some(Node::Assemble { members }) = doc.node(at) {
            found.insert(at);
            let entries = members.entries();
            let shown = entries.iter().filter_map(|entry| shows(doc, at, entry));
            next.extend(shown.map(|read| read.node));
        } else if let Some(read) = doc.copied_read(at) {
            next.extend(doc.operation_of(doc.through_sources(read).read));
        }
    }
    found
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
        let reads: Vec<Option<ReadBody>> = reads.into_iter().map(|r| read_by(doc, r)).collect();
        let first: Vec<ReadBody> = reads.first().cloned().flatten().into_iter().collect();
        let taken: Vec<ReadBody> = reads.into_iter().flatten().collect();
        let cuts = matches!(makes, Makes::Cut | Makes::EachMember);
        let nests: Vec<(RecipeNodeId, BTreeSet<RecipeNodeId>)> = taken
            .iter()
            .filter(|read| read.piece.is_none())
            .map(|read| (read.node, nest(doc, read.node)))
            .collect();
        let nested = |list| nests.iter().any(|(_, nest)| nest.contains(&list));

        // Each list with an entry taken, and which entries go.
        let mut changes: Vec<(RecipeNodeId, Vec<Read>)> = Vec::new();
        for list in doc.ids() {
            let of_list: Vec<Read> = entries(doc, list)
                .into_iter()
                .map(|entry| {
                    let left = left(doc, list, &entry, &taken);
                    (entry, left)
                })
                .collect();
            let Some((read, _)) = of_list.iter().find(|(_, left)| left.is_some()) else {
                continue;
            };
            // What is not a `⊔` of the list is made from it another way.
            let built = nests
                .iter()
                .map(|&(node, _)| node)
                .find(|node| !nested(*node) && doc.readers(list, false).contains(node));
            let tool_holds = cuts
                && nests.iter().skip(1).any(|(_, nest)| nest.contains(&list))
                && of_list
                    .iter()
                    .any(|(entry, _)| left(doc, list, entry, &first).is_some());
            if built.is_some() || tool_holds {
                return Self {
                    held: Some(Held {
                        read: read.var(),
                        list,
                        built,
                    }),
                    ..Self::default()
                };
            }
            // What two operands share is not theirs without what one lists.
            if !(nested(list) && makes == Makes::Shared) {
                changes.push((list, of_list));
            }
        }
        let slot = doc
            .product()
            .map(|var| Entry::of(doc, var))
            .and_then(|entry| {
                let left = left(doc, RecipeNodeId::WORLD, &entry, &taken)?;
                Some((entry, left))
            });

        // The one body the result stands in for.
        let shown_by_entry = |list, entry: &Entry| {
            shows(doc, list, &entry.reads)
                .map(|read| bodies(doc, &read))
                .unwrap_or_default()
        };
        let product = in_the_product(doc);
        let shown = |body: &Body, only_product: bool| {
            slot.as_ref()
                .is_some_and(|(entry, _)| shown_by_entry(RecipeNodeId::WORLD, entry).contains(body))
                || changes.iter().any(|(list, entries)| {
                    !nested(*list)
                        && (!only_product || product.contains(list))
                        && entries.iter().any(|(entry, left)| {
                            left.is_some() && shown_by_entry(*list, entry).contains(body)
                        })
                })
        };
        let every: Vec<Body> = taken.iter().flat_map(|read| bodies(doc, read)).collect();
        let stands = [true, false]
            .into_iter()
            .find_map(|only| every.iter().find(|body| shown(body, only)).copied());
        let by_member = makes == Makes::EachMember
            && stands
                .is_some_and(|body| first.iter().any(|read| bodies(doc, read).contains(&body)));

        let becomes = |list, entry: &Entry, given: &mut bool| -> Vec<Piece> {
            if nested(list) {
                return Vec::new();
            }
            if by_member && left(doc, list, entry, &first).is_some() {
                let of_family = || Piece::Family(entry.written.afresh.left_out().to_vec());
                return vec![member_of(doc, list, entry).map_or_else(of_family, Piece::Member)];
            }
            let here = stands.is_some_and(|body| shown_by_entry(list, entry).contains(&body));
            if here && !core::mem::replace(given, true) {
                vec![Piece::Result]
            } else {
                Vec::new()
            }
        };
        let lists = changes
            .iter()
            .map(|(list, entries)| {
                let mut given = false;
                let mut pieces = Vec::new();
                for (entry, left) in entries {
                    match left {
                        None => pieces.push(Piece::Kept(entry.written.kept.clone())),
                        Some(left) => {
                            pieces.extend(left.iter().cloned().map(Piece::Kept));
                            pieces.extend(becomes(*list, entry, &mut given));
                        }
                    }
                }
                let changed = entries.iter().filter(|(_, left)| left.is_some());
                Rewrite {
                    list: *list,
                    pieces,
                    changed: changed.map(|(entry, _)| entry.var()).collect(),
                }
            })
            .collect();
        Self {
            lists,
            slot: slot.map(|(entry, left)| {
                let left = left.into_iter().map(Piece::Kept);
                let becomes = becomes(RecipeNodeId::WORLD, &entry, &mut false);
                left.chain(becomes).collect()
            }),
            held: None,
        }
    }

    /// Whether the product slot comes to read the result alone.
    pub fn slot_is_the_result(&self) -> bool {
        matches!(self.slot.as_deref(), Some([Piece::Result]))
    }
}

/// The index at which `entry` reads its one member of a family, itself or
/// through a source; `None` for a read of the family.
fn member_of(doc: &Doc<ProfileProgram>, list: RecipeNodeId, entry: &Entry) -> Option<Vec<Formula>> {
    if entry.is_member() {
        return Some(entry.written.afresh.read().at.clone());
    }
    let read = shows(doc, list, &entry.reads)?;
    let at = match (&read.of_half, &read.covers) {
        (Some(members), _) => members.first()?,
        (None, Covers::Only(bodies)) => bodies.first()?,
        (None, Covers::AllBut(_)) => return None,
    };
    let at = usize::try_from(*at).ok()?;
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
    let var = crate::world::read_var(doc, &read.read)?;
    let shown = crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[])?;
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
        return Some(shown);
    };
    let members = crate::world::members_of(doc, shown.node)?;
    let at = members.iter().position(|member| *member == values)?;
    let at = BTreeSet::from([u32::try_from(at).ok()?]);
    Some(
        if matches!(doc.node(shown.node), Some(Node::Split { .. })) {
            ReadBody {
                of_half: Some(at),
                ..shown
            }
        } else {
            ReadBody {
                covers: Covers::Only(at),
                ..shown
            }
        },
    )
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
