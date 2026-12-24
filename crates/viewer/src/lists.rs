//! **A list of bodies**: what each entry of one shows, which entries an
//! operation takes the place of, and the list written back with every
//! other entry as it was.
//!
//! There are two kinds of list, a `⊔`'s operands and the product
//! ([`entries`], [`product`]), and an entry is more than a variable: a
//! member read, a family spliced in whole, a piece of a copy, a source.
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
    Bodies, BodyRead, Doc, DocEdit, EditError, Formula, Node, Operand, ProfileProgram,
    RecipeNodeId, Recording, Spell, VarId,
};

use crate::world::{Covers, ReadBody};

/// An entry as the document holds it.
pub type Stored = Spell<BodyRead<VarId>>;

/// An entry as the edit doors take it.
pub type Written = Spell<BodyRead<Formula>>;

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
    /// `None` for a member of a family, which only a list reads.
    fn slot_read(&self, doc: &Doc<ProfileProgram>) -> Option<Operand> {
        let read = self.afresh.read();
        let member = read.is_indexed()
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

    /// Whether it reads `var` whole.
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
    match entry {
        Spell::One(read) | Spell::All(read) => {
            crate::world::shown_by(doc, list, read.read, &read.at)
        }
    }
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
/// one body, and the other operands' entries go. The product shows a body
/// where it holds all of it ([`kept`]). A list that shapes the product, as a
/// cut's tool does ([`shaping`]), gives no body up without the result in its
/// place ([`Why::ReadBy`]).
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
    let every: Vec<u32> = match &read.covers {
        Covers::Only(bodies) => bodies.iter().copied().collect(),
        Covers::AllBut(but) => (0..crate::world::body_count(doc, read.node).unwrap_or(0))
            .filter(|body| !but.contains(body))
            .collect(),
    };
    if every.is_empty() {
        return vec![(read.node, None)];
    }
    every.into_iter().map(|at| (read.node, Some(at))).collect()
}

/// An entry of a list, and what is [`left`] of it.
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
            Covers::AllBut(but) => crate::world::body_count(doc, shown.node)
                .is_some_and(|count| (0..count).all(|body| but.contains(&body) || held(body))),
        }
}

/// **What is left of `entry` once the bodies in `taken` have gone from
/// it**: nothing, where it shows no more than they are, or the entry less
/// them, as entries. `None` for an entry that stays as it is: it shows
/// none of them, or no entry spells the rest of it, and what was not read
/// is never dropped. The writing half of [`shows`].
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
    hold(doc, taken, &shown).then(Vec::new)
}

/// The nodes that `from` and what it is made of come to
/// ([`crate::world::made_of`]), going on from each that `through` admits. A
/// piece of a copy is that piece, so nothing of what the copy copies is
/// reached by it.
fn down(
    doc: &Doc<ProfileProgram>,
    from: RecipeNodeId,
    through: impl Fn(RecipeNodeId) -> bool,
) -> BTreeSet<RecipeNodeId> {
    let mut found = BTreeSet::new();
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        if doc.node(at).is_some() && through(at) && found.insert(at) {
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
    down(doc, node, |at| {
        matches!(doc.node(at), Some(Node::Assemble { .. }))
    })
}

/// What the product's slot reads, unless it is a piece of a copy.
fn slot_read(doc: &Doc<ProfileProgram>) -> Option<RecipeNodeId> {
    let slot = Entry::of(doc, doc.product()?);
    shows(doc, RecipeNodeId::WORLD, &slot.reads)
        .filter(|read| read.piece.is_none())
        .map(|read| read.node)
}

/// Whether the value of what `reads` read holds `body`.
fn holds(doc: &Doc<ProfileProgram>, reads: Vec<ReadBody>, body: &Body) -> bool {
    let mut seen = BTreeSet::new();
    let mut next = reads;
    while let Some(read) = next.pop() {
        if bodies(doc, &read).contains(body) {
            return true;
        }
        if read.piece.is_none() && seen.insert(read.node) {
            next.extend(crate::world::made_of(doc, read.node));
        }
    }
    false
}

/// **The nodes through which the product holds all of `body`**, or of what
/// takes its place: down its lists, their copies, and what a feature made of
/// one. An intersection holds only what it shares, and a cut whose tool
/// holds the body too takes it away again.
fn kept(doc: &Doc<ProfileProgram>, body: &Body) -> BTreeSet<RecipeNodeId> {
    let keeps = |id| {
        !matches!(doc.node(id), Some(Node::Intersect { .. }))
            && !holds(doc, crate::world::cut_by(doc, id), body)
    };
    slot_read(doc)
        .map(|node| down(doc, node, keeps))
        .unwrap_or_default()
}

/// **The nodes that shape what the product holds**, each with the cut or the
/// intersection that it does so by: what a cut's tool or an operand of an
/// intersection reads, at any depth. A body that goes from one changes the
/// product in another way than by going from it.
fn shaping(doc: &Doc<ProfileProgram>) -> BTreeMap<RecipeNodeId, RecipeNodeId> {
    let mut found = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut next: Vec<(RecipeNodeId, Option<RecipeNodeId>)> = slot_read(doc)
        .into_iter()
        .map(|node| (node, None))
        .collect();
    while let Some((at, by)) = next.pop() {
        if !seen.insert((at, by.is_some())) {
            continue;
        }
        if let Some(by) = by {
            found.insert(at, by);
        }
        let shares = matches!(doc.node(at), Some(Node::Intersect { .. }));
        let of = |reads: Vec<ReadBody>, by| {
            let whole = reads.into_iter().filter(|read| read.piece.is_none());
            whole.map(move |read| (read.node, by))
        };
        next.extend(of(
            crate::world::made_of(doc, at),
            by.or(shares.then_some(at)),
        ));
        next.extend(of(crate::world::cut_by(doc, at), by.or(Some(at))));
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
        let slot = slot.map(|entry| self.shown(RecipeNodeId::WORLD, entry));
        let shown = |body: &Body, in_product: Option<&BTreeSet<RecipeNodeId>>| {
            slot.as_ref().is_some_and(|slot| slot.contains(body))
                || changes.iter().any(|(&list, entries)| {
                    !self.nested.contains(&list)
                        && in_product.is_none_or(|kept| kept.contains(&list))
                        && entries.iter().any(|(entry, left)| {
                            left.is_some() && self.shown(list, entry).contains(body)
                        })
                })
        };
        let every: Vec<Body> = (self.taken.iter())
            .flat_map(|read| bodies(self.doc, read))
            .collect();
        let kept = |body: &&Body| shown(body, Some(&kept(self.doc, body)));
        let any = || every.iter().find(|body| shown(body, None));
        every.iter().find(kept).or_else(any).copied()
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
                return vec![member_of(doc, list, entry).map_or(Piece::Result, Piece::Member)];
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
        let shaping = shaping(doc);
        let mut lists: Vec<Rewrite> = Vec::new();
        for (&list, entries) in &changes {
            let (pieces, given) = pieces(list, entries);
            // A body that goes with no result in its place.
            let lost = !self.nested.contains(&list) && !given && self.makes != Makes::EachMember;
            if let Some(reader) = shaping.get(&list).filter(|_| lost) {
                return Err(self.held(&changes, list, Why::ReadBy(*reader)));
            }
            let gone = entries.iter().filter(|(_, left)| left.is_some());
            lists.push(Rewrite {
                list,
                pieces,
                changed: gone.map(|(entry, _)| entry.var()).collect(),
            });
        }
        Ok(Plan {
            slot: slot.map(|entry| becomes(RecipeNodeId::WORLD, &entry, &mut false)),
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
            (Piece::Result | Piece::Member(_), Results::One(entries)) => entries.clone(),
            (Piece::Result, Results::EachMember(families)) => families
                .iter()
                .map(|family| Spell::All(BodyRead::plain(family.clone())))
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
