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
    Bodies, BodyRead, Doc, DocEdit, EditError, Formula, KeptMember, KeyCount, Node, Operand,
    ProfileProgram, RecipeNodeId, Recording, Spell, VarId,
};

use crate::world::{Covers, MemberAt, Named, ReadBody};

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
    /// The keys that [`Self::leaving_out`] has it leave out besides, which
    /// `written` has and `reads` cannot say.
    but: Vec<Vec<i64>>,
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
    /// `None` for some members of a family, one, a row, or all but some,
    /// which only a list reads.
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
fn less(mut entry: Written, keys: &[Vec<KeyCount<Formula>>]) -> Written {
    if let Spell::All { less, .. } = &mut entry {
        less.extend(keys.iter().cloned());
    }
    entry
}

/// The members at the index values `keys`, as a list writes them.
fn keys_written(keys: &[Vec<i64>]) -> Vec<Vec<KeyCount<Formula>>> {
    let written = |&value: &i64| Formula::count(value).into();
    let key = |key: &Vec<i64>| key.iter().map(written).collect();
    keys.iter().map(key).collect()
}

/// **`key`, of what `from` reads, as a key of a family keyed alike**: each
/// count of the index at its place there. One that names no member of its
/// own family names none of another, and stays of the indices it is of.
fn on_another(
    doc: &Doc<ProfileProgram>,
    from: VarId,
    key: &[KeyCount<Formula>],
) -> Vec<KeyCount<Formula>> {
    let over = doc.family_indices(from).unwrap_or_default();
    let fits = pncad::document::is_key_of(key.iter().map(KeyCount::index), &over, true);
    let at = |at: &KeyCount<Formula>| KeyCount {
        of: at.of.filter(|_| !fits),
        count: at.count.clone(),
    };
    key.iter().map(at).collect()
}

/// [`on_another`] of a key as the document holds it, for what `to` reads.
fn held_on(
    doc: &Doc<ProfileProgram>,
    (from, to): (VarId, VarId),
    key: &[KeyCount<VarId>],
) -> Vec<KeyCount<VarId>> {
    let over = doc.family_indices(to).unwrap_or_default();
    if key.len() > over.len() || !doc.key_fits(from, key, true) {
        return key.to_vec();
    }
    let at = |(at, of): (&KeyCount<VarId>, VarId)| KeyCount {
        of,
        count: at.count,
    };
    key.iter().zip(over).map(at).collect()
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
            but: Vec::new(),
        }
    }

    /// This entry, a family spliced in, without the member at `key` too.
    pub(crate) fn leaving_out(mut self, key: Vec<i64>) -> Self {
        self.written = self.written.leaving_out(std::slice::from_ref(&key));
        self.but.push(key);
        self
    }

    /// Whether it lists some of a family by what it says: a member, a row, or
    /// all but some.
    pub(crate) fn is_of_some(&self) -> bool {
        self.reads.read().is_indexed() || !self.reads.left_out().is_empty() || !self.but.is_empty()
    }

    /// **What it shows**, as an entry of `list` ([`shows`]).
    pub(crate) fn shown(&self, doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Option<ReadBody> {
        let shown = shows(doc, list, &self.reads)?;
        let covers = |key: &Vec<i64>, member: &Vec<i64>| {
            pncad::document::key_covers(key, member, |a, b| a == b)
        };
        let keys = crate::world::members_of(doc, shown.node).filter(|_| !self.but.is_empty());
        let out: BTreeSet<u32> = (0u32..)
            .zip(keys.into_iter().flatten())
            .filter(|(_, member)| self.but.iter().any(|key| covers(key, member)))
            .flat_map(|(at, _)| bodies_of_member(doc, shown.node, at))
            .collect();
        let covers = shown.covers.without(&out);
        Some(ReadBody { covers, ..shown })
    }

    /// This entry, a family, reading the members of it that `other` reads of
    /// its own: the same row, less the same members, or the same one member.
    /// For one that takes `other`'s place, of a family keyed alike.
    pub fn of_the_members_of(mut self, doc: &Doc<ProfileProgram>, other: &Entry) -> Self {
        if !self.reads.is_splice() {
            return self;
        }
        // A member's key is a row's of a family with an index more, a pattern
        // of the one that `other` reads.
        let rank = |var| {
            let node = doc.operation_of(doc.through_sources(var).read);
            node.and_then(|node| doc.node_reach(node).chain().map(<[VarId]>::len))
        };
        let (from, to) = (other.var(), self.var());
        let row = on_another(doc, from, &other.written.afresh.read().at);
        let held = held_on(doc, (from, to), &other.reads.read().at);
        if other.is_member() && rank(self.var()) == rank(other.var()) {
            let as_member = |entry: &Written| {
                let read = entry.read().read.clone();
                Spell::One(BodyRead::keyed(read, row.clone()))
            };
            self.reads = Spell::One(BodyRead::keyed(to, held));
            self.written = Rewritten {
                kept: as_member(&self.written.kept),
                afresh: as_member(&self.written.afresh),
            };
            return self;
        }
        if let Spell::All { family, less } = &mut self.reads {
            family.at = held;
            let out = other.reads.left_out().iter();
            less.extend(out.map(|key| held_on(doc, (from, to), key)));
        }
        self.but.clone_from(&other.but);
        let keys: Vec<_> = (other.written.afresh.left_out().iter())
            .map(|key| on_another(doc, from, key))
            .collect();
        let as_other = |mut entry: Written| {
            entry.read_mut().at.clone_from(&row);
            less(entry, &keys)
        };
        self.written = Rewritten {
            kept: as_other(self.written.kept),
            afresh: as_other(self.written.afresh),
        };
        self
    }

    /// Whether it reads one member of a family by its index.
    pub fn is_member(&self) -> bool {
        !self.reads.is_splice() && self.reads.read().is_indexed()
    }

    /// Whether it splices in what one key of a family covers: a row, the
    /// members under a key shorter than theirs ([`Spell`]); by a member's own
    /// key, which a file may hold and no press writes, that member.
    pub fn is_row(&self) -> bool {
        self.reads.is_splice() && self.reads.read().is_indexed()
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
                but: Vec::new(),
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
    // A splice's index is a row's, which is one member's to no reader: the
    // members of it are those that the entry lists, below.
    let at = if entry.is_splice() { &[][..] } else { &read.at };
    let shown = crate::world::shown_by(doc, list, read.read, at)?;
    if !entry.is_splice() || !read.is_indexed() && entry.left_out().is_empty() {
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
            // A key that names no member is taken to be of no body.
            let value = |key: &[KeyCount<VarId>]| {
                if !doc.key_fits(read.read, key, true) {
                    return None;
                }
                let values = key.iter().map(|at| doc.count_at(at.count, reader));
                values.collect()
            };
            entry.lists(&member.at, value) != Some(false)
        })
    };
    let out: BTreeSet<u32> = (0u32..)
        .zip(doc.members(shown.node).into_iter().flatten())
        .filter(|(_, member)| !lists(member))
        .flat_map(|(at, _)| bodies_of_member(doc, shown.node, at))
        .collect();
    let covers = shown.covers.without(&out);
    Some(ReadBody { covers, ..shown })
}

/// The bodies that member `member` of the family `node` is in its value:
/// itself, or for a split of each member its two halves.
pub(crate) fn bodies_of_member(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    member: u32,
) -> Vec<u32> {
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
    let member = crate::world::member_of_body(doc, family.node, body);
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
        let bodies = family.bodies_of(doc, MemberAt(*member));
        bodies
            .into_iter()
            .any(|body| shown.iter().any(|covers| covers.covers(body)))
    };
    Some((count, (0..count).filter(shows).collect()))
}

/// How many members the family has that `var` reads; `None` where it reads
/// none.
pub fn member_count(doc: &Doc<ProfileProgram>, var: VarId) -> Option<u32> {
    family_read(doc, var).map(|(_, count)| count)
}

/// Whether `var` reads a family, whole or a half of each member.
pub fn is_a_family(doc: &Doc<ProfileProgram>, var: VarId) -> bool {
    family_read(doc, var).is_some()
}

/// **The member of the family `var` that the placement `placement` copies**,
/// by its place in the family; `None` for one that copies something else, the
/// whole family, or a member for each of its own.
pub fn member_copied(
    doc: &Doc<ProfileProgram>,
    var: VarId,
    placement: RecipeNodeId,
) -> Option<u32> {
    let (family, _) = family_read(doc, var)?;
    let Some(Node::Place { source, .. }) = doc.node(placement) else {
        return None;
    };
    let copied = crate::world::shown_by(doc, placement, source.read, &source.at)?;
    if copied.node != family.node || copied.piece.is_some() {
        return None;
    }
    match &copied.covers {
        Covers::Only(bodies) => match Vec::from_iter(bodies)[..] {
            [&body] if family.covers.covers(body) => member_at(doc, var, body),
            _ => None,
        },
        Covers::AllBut(_) => None,
    }
}

/// What the index key `key` of `family` names where `list` reads it; nothing
/// said for a list in a binder, which reads it once for each of its own
/// members.
fn named_by(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    family: RecipeNodeId,
    key: &[KeyCount<VarId>],
) -> Named {
    if doc
        .node_reach(list)
        .chain()
        .is_some_and(<[VarId]>::is_empty)
    {
        crate::world::named_by(doc, None, family, key)
    } else {
        Named::Unsaid
    }
}

/// The operation that makes the family `var` reads.
fn family_of(doc: &Doc<ProfileProgram>, var: VarId) -> Option<RecipeNodeId> {
    doc.operation_of(doc.through_sources(var).read)
}

/// Whether one of `entries`, those of `list`, reads a member or a row that the
/// family `var` does not have any more: that entry fails the list. `is_it` says
/// which reads are of the family.
pub fn names_a_member_gone(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, &[Entry]),
    var: VarId,
    is_it: &dyn Fn(VarId) -> bool,
) -> bool {
    family_of(doc, var).is_some_and(|family| {
        let mut its = entries.iter().filter(|entry| is_it(entry.var()));
        its.any(|entry| {
            let read = &entry.reads.read().at;
            !read.is_empty()
                && matches!(
                    named_by(doc, list, family, read),
                    Named::Gone | Named::Unfit
                )
        })
    })
}

/// `entry` with those of its left-out keys that `stays` answers to.
fn keeping(mut entry: Rewritten, stays: &[bool]) -> Rewritten {
    for entry in [&mut entry.kept, &mut entry.afresh] {
        if let Spell::All { less, .. } = entry {
            let mut stays = stays.iter();
            less.retain(|_| stays.next().copied().unwrap_or(true));
        }
    }
    entry
}

/// **`entries`, those of `list`, with member `at` of the family `var` back
/// in**, `is_it` saying which reads are of it: the entry that leaves it out
/// leaves it out no more, and one that no entry leaves out by its own key is an
/// entry of its own after the rest: a row left out stays out beside it. What
/// names a member or a row that the family does not have any more goes with
/// it, a key or an entry; a key of other indices than the family's stays as
/// it was written, since nothing says what it named. `None` where no entry spells the
/// member.
pub fn with_member(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    (var, at): (VarId, u32),
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<Vec<Rewritten>> {
    let family = family_of(doc, var)?;
    let mut absent = true;
    let mut out: Vec<Rewritten> = Vec::with_capacity(entries.len() + 1);
    for entry in entries {
        if !is_it(entry.var()) {
            out.push(entry.written);
            continue;
        }
        let read = &entry.reads.read().at;
        if !read.is_empty() && named_by(doc, list, family, read) == Named::Gone {
            continue;
        }
        let rank = doc.node_reach(family).chain().map_or(0, <[VarId]>::len);
        let stays = |key: &Vec<KeyCount<VarId>>| match named_by(doc, list, family, key) {
            Named::Members(members) if key.len() == rank && members == [at] => {
                absent = false;
                false
            }
            Named::Members(_) | Named::Unsaid | Named::Unfit => true,
            Named::Gone => false,
        };
        let stays: Vec<bool> = entry.reads.left_out().iter().map(stays).collect();
        out.push(keeping(entry.written, &stays));
    }
    if absent {
        out.push(member_alone(doc, var, at)?);
    }
    Some(out)
}

/// **`entries`, those of `list`, with the family `var` as one entry less the
/// members `less`**, `is_it` saying which reads are of it: so the list
/// follows the family's count. It stands where the first entry of the family
/// did, and the entries of the members and of the rows go into it, with any that
/// names one the family does not have any more. An entry that reads a member for
/// each of the list's own stays as it is, and so does a key of other indices
/// than the family's. `None` where a member has no key.
pub fn with_the_family(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    (var, less): (VarId, &BTreeSet<u32>),
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<Vec<Rewritten>> {
    let family = family_of(doc, var)?;
    let goes_in = |entry: &Entry| {
        is_it(entry.var())
            && !(entry.reads.read().is_indexed()
                && matches!(
                    named_by(doc, list, family, &entry.reads.read().at),
                    Named::Unsaid | Named::Unfit
                ))
    };
    // The family's own entry keeps the keys of the members still left out as
    // they were written, and those that say nothing here. A row's is no entry
    // of the family.
    let own = entries
        .iter()
        .find(|entry| goes_in(entry) && entry.reads.is_splice() && !entry.is_row());
    let mut left = less.clone();
    let written = match own {
        Some(entry) => {
            let stays = |key: &Vec<KeyCount<VarId>>| match named_by(doc, list, family, key) {
                // A key stays while all that it covers is left out.
                Named::Members(members) => {
                    let out = members.iter().all(|member| left.contains(member));
                    if out {
                        left.retain(|member| !members.contains(member));
                    }
                    out
                }
                Named::Unsaid | Named::Unfit => true,
                Named::Gone => false,
            };
            let stays: Vec<bool> = entry.reads.left_out().iter().map(stays).collect();
            keeping(entry.written.clone(), &stays)
        }
        None => Entry::of(doc, var).written,
    };
    let members = crate::world::members_of(doc, family)?;
    let keys: Vec<Vec<i64>> = left
        .into_iter()
        .map(|at| members.get(usize::try_from(at).ok()?).cloned())
        .collect::<Option<_>>()?;
    let mut written = Some(written.leaving_out(&keys));
    let mut out: Vec<Rewritten> = Vec::with_capacity(entries.len() + 1);
    for entry in entries {
        if goes_in(&entry) {
            out.extend(written.take());
        } else {
            out.push(entry.written);
        }
    }
    out.extend(written);
    Some(out)
}

/// The entry that reads member `at` of the family `var` and no other; `None`
/// where the family has no such member.
pub fn member_alone(doc: &Doc<ProfileProgram>, var: VarId, at: u32) -> Option<Rewritten> {
    let key = crate::world::members_of(doc, family_of(doc, var)?)?
        .into_iter()
        .nth(usize::try_from(at).ok()?)?;
    let index = key.into_iter().map(Formula::count).collect();
    Some(Spell::One(BodyRead::indexed(written_out(doc, var), index)).into())
}

/// **`entries`, those of `list`, without member `at` of the family that
/// `is_it` answers to**: an entry reading it alone goes, and one that
/// splices the family in leaves it out. One that then shows nothing goes
/// too, unless a feature still reads a member of the family (`used`), whose
/// result stands for it. `None` where no entry is the member's to leave.
pub fn without_member(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, Vec<Entry>),
    (at, used): (u32, bool),
    is_it: &dyn Fn(VarId) -> bool,
) -> Option<Vec<Rewritten>> {
    let mut taken = false;
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let shown = shows(doc, list, &entry.reads)
            .filter(|shown| is_it(entry.var()) && shown.piece.is_none());
        let Some(shown) = shown else {
            out.push(entry.written);
            continue;
        };
        let count = crate::world::body_count(doc, shown.node).unwrap_or(0);
        let own = bodies_of_member(doc, shown.node, at);
        let (its, others): (Vec<u32>, Vec<u32>) =
            (shown.covers.within(count).into_iter()).partition(|body| own.contains(body));
        // A read that names several, one in each of its reader's own
        // members, is no one member's to drop.
        if its.is_empty() || (!entry.reads.is_splice() && !others.is_empty()) {
            out.push(entry.written);
            continue;
        }
        taken = true;
        if entry.reads.is_splice() && (used || !others.is_empty()) {
            let members = crate::world::members_of(doc, shown.node)?;
            let key = members.into_iter().nth(usize::try_from(at).ok()?)?;
            out.push(entry.written.leaving_out(&[key]));
        }
    }
    taken.then_some(out)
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
    /// The copies of each member of the read, a family: a pattern of it.
    Copies,
}

impl Makes {
    /// Whether it makes a result of each member of a family, which goes
    /// where that member was.
    fn by_member(self) -> bool {
        matches!(self, Self::EachMember | Self::Copies)
    }
}

/// **What an operation made**, as the lists take it.
#[derive(Debug, Clone)]
pub enum Results {
    /// The entries that list its one result, several for a split.
    One(Vec<Written>),
    /// Families, each a result per member of the family it changed
    /// ([`Makes::EachMember`]).
    EachMember(Vec<Operand>),
    /// A family of copies of a family ([`Makes::Copies`]), keyed by its keys
    /// and then by the copy, the first standing where the member does: the
    /// copies of one member are a row of it.
    Copies(Operand),
}

/// **What the lists that show an operation's reads become**: the one rule
/// of a takeover (`crates/viewer/README.md`, *Where a new body lands*).
///
/// The result takes the place of one operand, in every list that shows that
/// body, and the other operands' entries go. [`Planning::rank`] says which:
/// the body cut, wherever the product holds it, and for a union or an
/// intersection an operand that the product lists itself before one that it
/// shows otherwise; [`Planning::written`] says which of several, and the
/// order of the picks does not. A list holds only bodies of its own space, so
/// the result stands in the space of the body whose place it takes: the
/// space is no choice beside this one ([`Planning::home`]). The product shows a body where it holds all of it
/// ([`holding`]). A list outside the product that shows the body cut takes
/// the result in its place too.
///
/// **A list that shapes the product** ([`shaping`]), as a cut's tool does,
/// gives no body up without the result in its place ([`Why::Shapes`]). It
/// takes no result where it shapes another operand, which would shape
/// itself ([`Why::ShapesItself`]). It keeps a body that is only the tool of
/// the press: the body goes on cutting there, and can be the tool of
/// another press.
///
/// **An operation on each member** puts each result in the place of the
/// member it changed. A list that shows none of the members it leaves
/// alone, the tool's entry included.
///
/// **A pattern of a family** brings into a list the copies of what the list
/// held, and no others, whatever its count becomes: of the whole family,
/// all; of a member, its own, a row of the copies; and of a family less some, none of those left
/// out, but where another body stands for one ([`LeftOut`]), which its first
/// copy alone would stand on.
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
    /// The body whose place the result takes, or, where no list can be
    /// written, the one that this is said of. `None` where no list shows an
    /// operand.
    pub stands: Option<(RecipeNodeId, Option<u32>)>,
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
    Member(Vec<KeyCount<Formula>>),
    /// The result of each member of a family but those left out, or of a
    /// row of it.
    Family {
        /// The row's key, none for all of the family.
        row: Vec<KeyCount<Formula>>,
        /// The members left out.
        less: Vec<LeftOut>,
    },
}

/// A member that an entry leaves out.
#[derive(Debug, Clone)]
pub struct LeftOut {
    /// Its indices.
    pub key: Vec<KeyCount<Formula>>,
    /// Whether the list shows another body where it stood, made of it.
    pub stood_for: bool,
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
    /// The list shapes this cut or intersection, which the operand going out
    /// of it would change.
    Shapes(RecipeNodeId),
    /// The result would stand in the list, and so shape this cut or
    /// intersection of the operand, which it is made of.
    ShapesItself(RecipeNodeId),
    /// The product reads the list too.
    ReadByTheProduct,
    /// The list is an operand, and every body it lists is another.
    Emptied,
    /// Every body of the list to be cut is a tool.
    CutAway,
}

/// How the lists show an operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// The product lists it itself, in a `⊔` at any depth.
    Itself,
    /// The product holds it in a copy, a piece, or what a feature made.
    Within,
    /// Only a list outside the product shows it.
    Outside,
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

/// Whether the reads `taken` read all that `shown` shows.
fn read_all(doc: &Doc<ProfileProgram>, taken: &[ReadBody], shown: &ReadBody) -> bool {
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
    // A list in a binder that reads a member or a row at its own index reads
    // another in each, so no one result stands for it.
    if entry.reads.read().is_indexed()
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
                            && read_all(doc, core::slice::from_ref(read), &shown)
                    }
                }
        })
    };
    if whole {
        return read_all(doc, taken, &shown).then(Vec::new);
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
        let covers = Covers::Only(shown.bodies_of(doc, MemberAt(member)));
        covers != Covers::Only(BTreeSet::new())
            && read_all(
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
    if holds_a_body(doc, shown) && read_all(doc, met, shown) {
        return Unmet::Nothing;
    }
    let family = written.is_splice() && shown.piece.is_none();
    match family.then(|| less_met(doc, shown, written, met)).flatten() {
        Some(rest) => Unmet::Some(rest),
        None => Unmet::All,
    }
}

/// How a body takes what it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By {
    /// Its material is in the body.
    Holding,
    /// What it shares with the other operands is.
    Sharing,
    /// It is cut away.
    Cutting,
}

/// **What `read` leads to, one step down**, and how each is taken: the one
/// step of every walk here. A read of one piece of a copy leads to that
/// piece, and to nothing else of what the copy copies.
fn leads_to(doc: &Doc<ProfileProgram>, read: &ReadBody) -> Vec<(ReadBody, By)> {
    if let Some(pick) = &read.piece {
        let piece = pick.of.last().into_iter();
        return piece
            .filter_map(|&var| crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[]))
            .map(|piece| (piece, By::Holding))
            .collect();
    }
    let by = match doc.node(read.node) {
        Some(Node::Intersect { .. }) => By::Sharing,
        _ => By::Holding,
    };
    let made = crate::world::made_of(doc, read.node).into_iter();
    let cut = crate::world::cut_by(doc, read.node).into_iter();
    made.map(|read| (read, by))
        .chain(cut.map(|read| (read, By::Cutting)))
        // A family less all its members shows none of what they are made of.
        .filter(|(read, _)| holds_a_body(doc, read))
        .collect()
}

/// The nodes whose values `from` and what they lead to read whole, going on
/// from each read by the steps that `through` admits.
fn down(
    doc: &Doc<ProfileProgram>,
    from: Vec<ReadBody>,
    through: impl Fn(&ReadBody, By) -> bool,
) -> BTreeSet<RecipeNodeId> {
    let mut found = BTreeSet::new();
    let mut seen: Vec<ReadBody> = Vec::new();
    let mut next = from;
    while let Some(read) = next.pop() {
        if seen.contains(&read) {
            continue;
        }
        if read.piece.is_none() {
            found.insert(read.node);
        }
        let steps = leads_to(doc, &read).into_iter();
        next.extend(
            steps
                .filter(|(_, by)| through(&read, *by))
                .map(|(read, _)| read),
        );
        seen.push(read);
    }
    found
}

/// The `⊔`s that `node` is, or lists at any depth, each as itself and not
/// as a copy.
fn nest(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    let list = |node| matches!(doc.node(node), Some(Node::Assemble { .. }));
    let mut found = down(doc, vec![ReadBody::whole(node)], |read, _| {
        read.piece.is_none() && list(read.node)
    });
    found.retain(|&node| list(node));
    found
}

/// **What the product shows**: what its slot reads, or, where it reads
/// nothing, each body that nothing else reads.
fn product_shows(doc: &Doc<ProfileProgram>) -> Vec<ReadBody> {
    if let Some(var) = doc.product() {
        let slot = Entry::of(doc, var);
        return shows(doc, RecipeNodeId::WORLD, &slot.reads)
            .into_iter()
            .collect();
    }
    let ids = doc.ids().into_iter();
    let read: BTreeSet<RecipeNodeId> = (ids.clone())
        .flat_map(|id| crate::world::takes(doc, id))
        .map(|(node, _)| node)
        .collect();
    ids.filter(|id| !read.contains(id))
        .filter(|&id| doc.node(id).is_some_and(crate::world::builds_a_body))
        .map(ReadBody::whole)
        .collect()
}

/// The `⊔`s that the product lists itself, at any depth, and not as a copy.
fn listed_itself(doc: &Doc<ProfileProgram>) -> BTreeSet<RecipeNodeId> {
    let whole = product_shows(doc).into_iter();
    whole
        .filter(|read| read.piece.is_none())
        .flat_map(|read| nest(doc, read.node))
        .collect()
}

/// Whether the material of `body` is in what `reads` read.
fn material_in(doc: &Doc<ProfileProgram>, reads: Vec<ReadBody>, body: &Body) -> bool {
    let mut seen: Vec<ReadBody> = Vec::new();
    let mut next = reads;
    while let Some(read) = next.pop() {
        if bodies(doc, &read).contains(body) {
            return true;
        }
        if !seen.contains(&read) {
            let steps = leads_to(doc, &read).into_iter();
            next.extend(
                steps
                    .filter(|(_, by)| *by != By::Cutting)
                    .map(|(read, _)| read),
            );
            seen.push(read);
        }
    }
    false
}

/// Whether one of `reads` is made of `body` and stands where it does: not
/// a copy of it placed elsewhere, but for a pattern's first, which stands
/// where the body does.
fn stands_there(doc: &Doc<ProfileProgram>, reads: Vec<ReadBody>, body: &Body) -> bool {
    let mut seen: Vec<ReadBody> = Vec::new();
    let mut next = reads;
    while let Some(read) = next.pop() {
        if bodies(doc, &read).contains(body) {
            return true;
        }
        let copy = doc.node(read.node).is_some_and(Node::makes_a_copy);
        let first = crate::world::repeats(doc, read.node) && read.covers.covers(0);
        if read.piece.is_none() && (!copy || first) && !seen.contains(&read) {
            let steps = leads_to(doc, &read).into_iter();
            let made_of = steps.filter(|(_, by)| *by != By::Cutting);
            next.extend(made_of.map(|(read, _)| read));
            seen.push(read);
        }
    }
    false
}

/// **The nodes through which the product holds all of `body`**, or of what
/// takes its place: down its lists, their copies and pieces, and what a
/// feature made of one. An intersection holds only what it shares, and a cut
/// whose tool holds the body too takes it away again.
fn holding(doc: &Doc<ProfileProgram>, body: &Body) -> BTreeSet<RecipeNodeId> {
    down(doc, product_shows(doc), |read, by| {
        by == By::Holding
            && (read.piece.is_some()
                || !material_in(doc, crate::world::cut_by(doc, read.node), body))
    })
}

/// The cuts and the intersections that a node shapes.
#[derive(Debug, Clone)]
struct Shaped {
    /// The outermost on a path to the node, which the product shows changed.
    outermost: RecipeNodeId,
    /// Every one, on every path.
    every: BTreeSet<RecipeNodeId>,
}

/// **The nodes that shape what the product holds**: what a cut's tool or an
/// operand of an intersection reads, at any depth, each with what it
/// [`Shaped`]. A body that goes from one changes the product in another way
/// than by going from it.
fn shaping(doc: &Doc<ProfileProgram>) -> BTreeMap<RecipeNodeId, Shaped> {
    let mut found: BTreeMap<RecipeNodeId, Shaped> = BTreeMap::new();
    // Each read with all that it was found to shape, gone on from again only
    // where that grows.
    let mut seen: Vec<(ReadBody, BTreeSet<RecipeNodeId>)> = Vec::new();
    let mut next: Vec<(ReadBody, Option<Shaped>)> = (product_shows(doc).into_iter())
        .map(|read| (read, None))
        .collect();
    while let Some((read, shaped)) = next.pop() {
        let every = shaped.as_ref().map(|shaped| shaped.every.clone());
        let every = every.unwrap_or_default();
        match seen.iter_mut().find(|(at, _)| *at == read) {
            Some((_, had)) if every.is_subset(had) => continue,
            Some((_, had)) => had.extend(every),
            None => seen.push((read.clone(), every)),
        }
        if let Some(shaped) = shaped.as_ref().filter(|_| read.piece.is_none()) {
            let held = found.entry(read.node).or_insert_with(|| shaped.clone());
            held.every.extend(&shaped.every);
        }
        next.extend(leads_to(doc, &read).into_iter().map(|(to, by)| {
            if by == By::Holding {
                return (to, shaped.clone());
            }
            let mut shaped = shaped.clone().unwrap_or(Shaped {
                outermost: read.node,
                every: BTreeSet::new(),
            });
            shaped.every.insert(read.node);
            (to, Some(shaped))
        }));
    }
    found
}

/// The nodes that read `node` themselves.
fn readers(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<RecipeNodeId> {
    let mut ids = doc.ids().to_vec();
    ids.retain(|&id| doc.upstream(id).contains(&node));
    ids
}

/// What an operation reads, and what is in the lists it touches.
struct Planning<'d> {
    doc: &'d Doc<ProfileProgram>,
    makes: Makes,
    /// The space that a union or an intersection stands in, where its
    /// operands stand in several: only a body of that space gives its place.
    home: Option<VarId>,
    /// The first read: the body cut, or the family changed.
    first: Vec<ReadBody>,
    /// Every read.
    taken: Vec<ReadBody>,
    /// The lists that shape the product, each with what they shape.
    shaping: BTreeMap<RecipeNodeId, Shaped>,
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
        let cuts = makes == Makes::Cut || makes.by_member();
        Self {
            doc,
            makes,
            home: None,
            shaping: shaping(doc),
            first: reads.first().cloned().flatten().into_iter().collect(),
            nested: nests(&reads),
            tools: nests(reads.get(1..).filter(|_| cuts).unwrap_or_default()),
            taken: reads.into_iter().flatten().collect(),
        }
    }

    /// Each entry of `list` with what is left of it. Of a list that a tool
    /// is or lists, the body cut stays, since it is cut away there. Of one
    /// that shapes the product, the tools stay.
    fn read(&self, list: RecipeNodeId) -> Vec<Read> {
        let (first, others) = (self.taken).split_at(self.first.len().min(self.taken.len()));
        let cuts = self.makes == Makes::Cut || self.makes.by_member();
        let taken = if self.tools.contains(&list) {
            others
        } else if cuts && !self.nested.contains(&list) && self.shaping.contains_key(&list) {
            first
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

    /// The members that `entry` of `list` leaves out.
    fn left_out(&self, list: RecipeNodeId, entry: &Entry) -> Vec<LeftOut> {
        let doc = self.doc;
        let shown = shows(doc, list, &entry.reads);
        let others: Vec<ReadBody> = entries(doc, list)
            .iter()
            .filter(|other| other.reads != entry.reads)
            .filter_map(|other| shows(doc, list, &other.reads))
            .collect();
        let stood_for = |key: &[KeyCount<VarId>]| {
            let family = shown.as_ref()?.node;
            let member = *crate::world::members_read(doc, list, family, key)?.first()?;
            let of_it = bodies_of_member(doc, family, member).into_iter();
            let mut of_it = of_it.map(|body| (family, Some(body)));
            Some(of_it.any(|body| stands_there(doc, others.clone(), &body)))
        };
        let keys = entry.reads.left_out().iter();
        keys.zip(entry.written.afresh.left_out())
            .map(|(read, key)| LeftOut {
                key: on_another(doc, entry.var(), key),
                stood_for: stood_for(read).unwrap_or(false),
            })
            .collect()
    }

    /// Whether `entry` is of the family that each member's result changes.
    fn of_the_family(&self, list: RecipeNodeId, entry: &Entry) -> bool {
        self.makes.by_member() && left(self.doc, list, entry, &self.first).is_some()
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
            let whole = |first: &ReadBody| read_all(self.doc, &shown, first);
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
    /// body it is (a member out of the family's range) takes nothing. The
    /// operands of a union or an intersection come together in `home`, where
    /// they stand in several spaces.
    pub fn of<'r>(
        doc: &Doc<ProfileProgram>,
        reads: impl IntoIterator<Item = &'r BodyRead<Formula>>,
        makes: Makes,
        home: Option<VarId>,
    ) -> Self {
        let reads = reads.into_iter().map(|read| read_by(doc, read)).collect();
        let on = Planning {
            home,
            ..Planning::of(doc, reads, makes)
        };
        on.written().unwrap_or_else(|(held, stands)| Self {
            held: Some(held),
            stands,
            ..Self::default()
        })
    }

    /// The lists that get anything of the family's copies, the product's slot
    /// as the world.
    pub fn of_the_family(&self) -> Vec<RecipeNodeId> {
        let some = |pieces: &[Piece]| {
            let of_it = |piece: &Piece| matches!(piece, Piece::Member(_) | Piece::Family { .. });
            pieces.iter().any(of_it)
        };
        let slot = self.slot.iter().filter(|slot| some(slot));
        let lists = self.lists.iter().filter(|list| some(&list.pieces));
        slot.map(|_| RecipeNodeId::WORLD)
            .chain(lists.map(|list| list.list))
            .collect()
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
                !self.makes.by_member()
                    || entries
                        .iter()
                        .any(|(entry, _)| self.of_the_family(*list, entry))
            })
            .collect()
    }

    /// **The bodies whose place the result may take**, those of the best
    /// [`Self::rank`], the one made first in the document first, each with the
    /// lists of the product that show it. Of what is cut it is the first read.
    fn places(
        &self,
        changes: &BTreeMap<RecipeNodeId, Vec<Read>>,
        slot: Option<&Entry>,
    ) -> Vec<(Body, BTreeSet<RecipeNodeId>)> {
        let slot = slot.map(|entry| self.shown(RecipeNodeId::WORLD, entry));
        // The lists that show `body`, the slot as the world.
        let shown = |body: &Body| -> BTreeSet<RecipeNodeId> {
            let in_slot = slot.as_ref().is_some_and(|slot| slot.contains(body));
            let lists = changes.iter().filter(|(list, entries)| {
                !self.nested.contains(list)
                    && entries.iter().any(|(entry, left)| {
                        left.is_some() && self.shown(**list, entry).contains(body)
                    })
            });
            lists
                .map(|(&list, _)| list)
                .chain(in_slot.then_some(RecipeNodeId::WORLD))
                .collect()
        };
        let itself = listed_itself(self.doc);
        let of_product = |lists: &BTreeSet<RecipeNodeId>, within: &BTreeSet<RecipeNodeId>| {
            let held =
                |list: &&RecipeNodeId| **list == RecipeNodeId::WORLD || within.contains(list);
            lists.iter().filter(held).copied().collect::<BTreeSet<_>>()
        };
        let seen = |body: &Body| {
            let shown = shown(body);
            let own = of_product(&shown, &itself);
            let held = of_product(&shown, &(&holding(self.doc, body) | &itself));
            if !own.is_empty() {
                Some((Seen::Itself, held))
            } else if !held.is_empty() {
                Some((Seen::Within, held))
            } else {
                (!shown.is_empty()).then_some((Seen::Outside, shown))
            }
        };
        let mut places: Vec<(u8, Body, BTreeSet<RecipeNodeId>)> = Vec::new();
        for read in &self.taken {
            // Of the members that one read takes and the same lists show,
            // those outside the product too, the first answers for all.
            let mut met: BTreeSet<BTreeSet<RecipeNodeId>> = BTreeSet::new();
            for body in bodies(self.doc, read) {
                let Some((seen, lists)) = seen(&body) else {
                    continue;
                };
                if met.insert(shown(&body)) {
                    places.push((self.rank(seen), body, lists));
                }
            }
        }
        let best = places.iter().map(|(rank, ..)| *rank).min();
        places.retain(|(rank, ..)| Some(*rank) == best);
        let mut places: Vec<_> = (places.into_iter())
            .map(|(_, body, lists)| (body, lists))
            .collect();
        match self.makes {
            Makes::Joined | Makes::Shared => {
                let there = |(node, _): &Body| self.doc.node_space(*node) == self.home;
                if self.home.is_some() && places.iter().any(|(body, _)| there(body)) {
                    places.retain(|(body, _)| there(body));
                }
                places.sort_by_key(|(body, _)| *body);
            }
            Makes::Cut | Makes::EachMember | Makes::Copies => places.truncate(1),
        }
        places
    }

    /// **Which operand's place the result takes**, the least first. A union or
    /// an intersection has no first operand, so one that the product lists
    /// itself gives its place; what is cut is the body cut, however the
    /// product shows it. [`Self::written`] says which of those alike does.
    fn rank(&self, seen: Seen) -> u8 {
        match (self.makes, seen) {
            (Makes::Joined | Makes::Shared, Seen::Itself) => 0,
            (_, Seen::Itself | Seen::Within) => 1,
            (_, Seen::Outside) => 2,
        }
    }

    /// A cut or an intersection that `list` shapes, and an operand that is
    /// material of it, other than `placed`, the bodies whose place the result
    /// takes in `list`: the result would shape what it is made of.
    fn shapes_an_operand(
        &self,
        list: RecipeNodeId,
        placed: &[Body],
    ) -> Option<(RecipeNodeId, Body)> {
        let doc = self.doc;
        // Each member's result is made of that member and the tools.
        let made_of = if self.makes.by_member() {
            &self.taken[self.first.len()..]
        } else {
            &self.taken[..]
        };
        let mut others: Vec<Body> = (made_of.iter())
            .flat_map(|read| bodies(doc, read))
            .filter(|body| !placed.contains(body))
            .collect();
        if matches!(self.makes, Makes::Joined | Makes::Shared) {
            others.sort();
        }
        self.shaping.get(&list)?.every.iter().find_map(|&cut| {
            let mut made = crate::world::made_of(doc, cut);
            // An intersection's operand that reads the list is what shapes it.
            if matches!(doc.node(cut), Some(Node::Intersect { .. })) {
                made.retain(|read| !down(doc, vec![read.clone()], |_, _| true).contains(&list));
            }
            let cut_there = |body: &&Body| material_in(doc, made.clone(), body);
            others.iter().find(cut_there).map(|body| (cut, *body))
        })
    }

    /// **What the lists become, and whose place the result takes in them**,
    /// which the order of the picks does not say. Of the operands of the best
    /// [`Self::rank`], one whose place can be written; of those, one that no
    /// other stands in every list of, and in more; and then the one made first
    /// in the document. Where none can be written, what holds the one made
    /// first back, and that body.
    ///
    /// Two bodies of two spaces stand in no list together, so the choice over
    /// every space is the first made of the choices in each
    /// (`DocSession::homes`).
    fn written(&self) -> Result<Plan, (Held, Option<Body>)> {
        let doc = self.doc;
        if let Some(held) = self.cuts_away() {
            return Err((held, None));
        }
        let changes = self.changes();
        let slot = doc
            .product()
            .map(|var| Entry::of(doc, var))
            .filter(|entry| left(doc, RecipeNodeId::WORLD, entry, &self.taken).is_some())
            .filter(|entry| {
                !self.makes.by_member() || self.of_the_family(RecipeNodeId::WORLD, entry)
            });
        for (&list, entries) in &changes {
            let held = |why| self.held(&changes, list, why);
            let built = self.taken.iter().filter(|read| {
                read.piece.is_none()
                    && !self.nested.contains(&read.node)
                    && doc.readers(list, false).contains(&read.node)
            });
            let built = built.min_by_key(|read| read.node);
            if let Some(built) = built {
                return Err((held(Why::Built(built.node)), None));
            }
            if self.nested.contains(&list) {
                if let Some(why) = self.read_elsewhere(list, &changes, slot.as_ref()) {
                    return Err((held(why), None));
                }
                if entries
                    .iter()
                    .all(|(_, left)| left.as_ref().is_some_and(Vec::is_empty))
                {
                    let cut = self.makes == Makes::Cut || self.makes.by_member();
                    let why = if cut && !self.tools.contains(&list) {
                        Why::CutAway
                    } else {
                        Why::Emptied
                    };
                    return Err((held(why), None));
                }
            }
        }

        let places = self.places(&changes, slot.as_ref());
        let mut refused = None;
        let mut plans: Vec<(&BTreeSet<RecipeNodeId>, Plan)> = Vec::new();
        for (body, lists) in &places {
            match self.placed(changes.clone(), slot.as_ref(), Some(*body)) {
                Ok(plan) => plans.push((lists, plan)),
                Err(held) => refused = refused.or(Some((held, Some(*body)))),
            }
        }
        let widest = plans.iter().position(|(lists, _)| {
            let wider = |other: &BTreeSet<_>| other.is_superset(lists) && other != *lists;
            !plans.iter().any(|(other, _)| wider(other))
        });
        match (widest, refused) {
            (Some(at), _) => Ok(plans.swap_remove(at).1),
            (None, Some(held)) => Err(held),
            // No list shows an operand.
            (None, None) => {
                (self.placed(changes, slot.as_ref(), None)).map_err(|held| (held, None))
            }
        }
    }

    /// What the lists become where the result takes the place of `stands`.
    fn placed(
        &self,
        mut changes: BTreeMap<RecipeNodeId, Vec<Read>>,
        slot: Option<&Entry>,
        stands: Option<Body>,
    ) -> Result<Plan, Held> {
        let doc = self.doc;
        let becomes = |list, entry: &Entry, given: &mut bool| -> Vec<Piece> {
            if self.nested.contains(&list) {
                return Vec::new();
            }
            if self.of_the_family(list, entry) {
                let family = entry.var();
                // The key of the row read, none for all of the family.
                let read = |entry: &Written| match entry {
                    Spell::All { family: row, .. } => on_another(doc, family, &row.at),
                    Spell::One(_) => Vec::new(),
                };
                let of_family = || Piece::Family {
                    row: read(&entry.written.afresh),
                    less: self.left_out(list, entry),
                };
                return vec![member_of(doc, list, entry).map_or_else(of_family, Piece::Member)];
            }
            let shown = self.shown(list, entry);
            // The body cut gives way to the result in every list, those
            // outside the product too.
            let is_cut = || {
                let mut cut = self.first.iter().flat_map(|read| bodies(doc, read));
                self.makes == Makes::Cut && cut.any(|body| shown.contains(&body))
            };
            let here = !self.makes.by_member()
                && (stands.is_some_and(|body| shown.contains(&body)) || is_cut());
            if here && !core::mem::replace(given, true) {
                vec![Piece::Result]
            } else {
                Vec::new()
            }
        };
        // The bodies that a result stands for by itself.
        let replaced = |body: &Body| {
            let mut first = self.first.iter().flat_map(|read| bodies(doc, read));
            match self.makes {
                Makes::Joined | Makes::Shared => stands == Some(*body),
                Makes::Cut | Makes::EachMember | Makes::Copies => first.any(|first| first == *body),
            }
        };
        // What a list becomes, and the bodies in it that give way to a result.
        let pieces = |list, entries: &[Read]| -> (Vec<Piece>, Vec<Body>) {
            let mut given = false;
            let mut placed = Vec::new();
            let mut pieces = Vec::new();
            for (entry, left) in entries {
                match left {
                    None => pieces.push(Piece::Kept(entry.written.kept.clone())),
                    Some(left) => {
                        pieces.extend(left.iter().cloned().map(Piece::Kept));
                        let results = becomes(list, entry, &mut given);
                        if !results.is_empty() {
                            // The body that the result stands for, and no
                            // other that went by the same entry.
                            let gives = self.shown(list, entry).into_iter();
                            placed.extend(gives.filter(replaced));
                        }
                        pieces.extend(results);
                    }
                }
            }
            (pieces, placed)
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
            let (pieces, placed) = pieces(list, entries);
            if placed.is_empty() {
                // A body that goes with no result in its place.
                let shaped = self.shaping.get(&list);
                if let Some(shaped) = shaped.filter(|_| !self.nested.contains(&list)) {
                    return Err(self.held(&changes, list, Why::Shapes(shaped.outermost)));
                }
            } else if let Some((cut, (operand, _))) = self.shapes_an_operand(list, &placed) {
                return Err(Held {
                    read: doc.output(operand, 0).unwrap_or(VarId::WORLD),
                    list,
                    why: Why::ShapesItself(cut),
                });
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
                let left = left(doc, RecipeNodeId::WORLD, entry, &self.taken);
                let left = left.into_iter().flatten().map(Piece::Kept);
                let becomes = becomes(RecipeNodeId::WORLD, entry, &mut false);
                left.chain(becomes).collect()
            }),
            lists,
            held: None,
            stands,
        })
    }
}

/// The index at which `entry` reads its one member of a family, itself or
/// through a source; `None` for a read of the family.
fn member_of(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    entry: &Entry,
) -> Option<Vec<KeyCount<Formula>>> {
    if entry.is_member() {
        let key = &entry.written.afresh.read().at;
        return Some(on_another(doc, entry.var(), key));
    }
    // One of which one is left is a family still, and follows its count.
    if entry.reads.is_splice() {
        return None;
    }
    let read = shows(doc, list, &entry.reads)?;
    let Covers::Only(bodies) = &read.covers else {
        return None;
    };
    let at = crate::world::member_of_body(doc, read.node, *bodies.first()?);
    if bodies.len() != 1 {
        return None;
    }
    let at = usize::try_from(at).ok()?;
    let values = crate::world::members_of(doc, read.node)?
        .into_iter()
        .nth(at)?;
    let written = |value| Formula::count(value).into();
    Some(values.into_iter().map(written).collect())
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
            (Piece::Family { row, less }, Results::EachMember(families)) => families
                .iter()
                .map(|family| {
                    let keys = less.iter().map(|left| left.key.clone()).collect();
                    Spell::All {
                        family: BodyRead::keyed(family.clone(), row.clone()),
                        less: keys,
                    }
                })
                .collect(),
            (Piece::Result, Results::Copies(family)) => {
                vec![Spell::all(BodyRead::plain(family.clone()))]
            }
            // The copies of a member that is out are out, but where another
            // body stands for it: the first copy alone would stand on that.
            (Piece::Family { row, less }, Results::Copies(family)) => {
                let keys = less.into_iter().map(|left| {
                    let first = left.stood_for.then(|| Formula::count(0).into());
                    left.key.into_iter().chain(first).collect()
                });
                vec![Spell::All {
                    family: BodyRead::keyed(family.clone(), row),
                    less: keys.collect(),
                }]
            }
            (Piece::Member(at), Results::Copies(family)) => {
                vec![Spell::all(BodyRead::keyed(family.clone(), at))]
            }
            (Piece::Member(at), Results::EachMember(families)) => families
                .iter()
                .map(|family| Spell::One(BodyRead::keyed(family.clone(), at.clone())))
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
        if !doc.key_fits(var, &read.at, false) {
            return None;
        }
        let values = read.at.iter().map(|at| {
            let index = doc.resolve(&at.count).ok()?;
            pncad::document::eval_count(&index, doc.nominal_env()).ok()
        });
        values.collect::<Option<_>>()?
    } else if source.is_indexed() {
        // A source of a member is that member or nothing.
        if !doc.key_fits(source.read, &source.at, false) {
            return None;
        }
        let values = source.at.iter().map(|at| doc.count_at(at.count, None));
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
