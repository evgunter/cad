//! **A name in words** — what a person reads to tell one entity from
//! another (`work/recipe/names-render-a-faces-leaf-role-in-words.md`,
//! ruled on #3571 and #3906).
//!
//! The path as a structure is the machine channel; a person reads it
//! as one sentence, `<role> of <feature>[, <join>…]`:
//!
//! - **The role** is the leaf's: the entity the author made, reached by
//!   looking through every segment that carries an operand's entity on
//!   ([`origin`]'s `Carried`). A carry that changed the entity — a
//!   fragment qualifier, a split's half, a pattern's copy, a band's cut
//!   — is said around it: "the part of the end cap of Extrude e548
//!   bordering …", "instance 2's copy of …".
//! - **The feature** is the node that made the leaf, said right after
//!   the leaf's own words, so a name a role cites keeps its feature:
//!   "the blend face over the end rim edge over loop 0 step 2 of
//!   Extrude e548 of Fillet 92b0".
//! - **A join** is a carry through a read the body joins ([`RoleSeg::From`]),
//!   said with its node, outermost first: a subtract's tool as "…, cut
//!   in at Subtract 1669", a union's or an intersect's member as "…,
//!   joined at Union d1aa from Place 3218", "…, intersected at
//!   Intersect 77c1 from Extrude e548". By tag, or where the document does not
//!   hold the node, whether it joins is the document's to say, so the
//!   carry says only the read it came through: "…, through read
//!   478a00dd4941 at node a02b7dac9af0". Two names of one table first differ at a
//!   node where one went through a read another did not, which a join
//!   says.
//! - **Wraps and joins are said in the order the path takes them.** A
//!   join beneath a wrap is said inside it, in brackets: "instance 1's
//!   copy of (the start cap of Extrude e548, cut in at Subtract 1669)"
//!   is a copy of the cut-in cap, where "instance 1's copy of the start
//!   cap of Extrude e548, cut in at Subtract 1669" is a cut-in copy.
//! - **An instance's copy is a wrap too**: a part's entity is said by
//!   the part's own document, as the copy of the instance it came in
//!   through: "pin 1's copy of the end cap of Extrude 1", and a part
//!   inside a part "asm 1's copy of pin 2's copy of …" ([`LeafRole`]).
//! - **A cited name whose words run on past its node** — a qualifier's
//!   list, a join — is said in brackets: "the part of the start cap of
//!   Extrude e548 bordering (the part of the side wall over loop 0 step
//!   2 of Extrude e548 bordering 2 faces) and the side wall over loop 0
//!   step 3 of Extrude e548". Every other cited name ends at its node,
//!   so no "and" or join the citing sentence says after a citation reads
//!   as more of it.
//!
//! **The full form says two names alike only where they differ in a
//! node it never says** (a split's, a copy's, a band cut's or a part's
//! carry, which the wrap's words leave unsaid). Every other difference
//! between two names is in their words.
//!
//! **Which node's output holds the entity is not the name's to say**:
//! two copies of one body hold names alike, and the sentence that says
//! a name says the node it is held at where that is not already fixed
//! (a pick hit's node, a flush query's two nodes).
//!
//! **How much of a cited name is said is the speaker's [`Detail`].**
//! The full form says every cited name and every list member in full,
//! however deep. A speaker holding the name table the name was read
//! from ([`Speaker::within`]) says the detail that table gives it, so
//! no two of its names read alike ([`table_details`]); one holding none
//! says the full form. Past the detail's depth a cited name is said by
//! its kind ("a face"), and past its width a list says how many more.
//!
//! **Every number is counted from zero**, as the profile pane numbers
//! a loop and its steps: `loop 0 step 2`, `instance 0's copy`, `part 1
//! of 3`. A profile piece is a "piece" (`piece 1 of loop 0 step 0`); a
//! cut of a face, edge or body is a "part". A leg is its step's only
//! piece, so the step alone says it (`the side wall over loop 0 step
//! 2`).
//!
//! A profile step is said as the pane numbers it wherever the speaker's
//! document holds it, and with its profile unless the feature reads
//! that profile alone; by its tag (`the profile step <tag>`) where no
//! document is at hand.
//!
//! The sentence is built from an explicit stack, never the call stack,
//! so a name nested past every thread's stack renders.

pub(crate) mod beside;

use crate::{Sentence, sentence};
use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use crate::names::NameTable;
use crate::names::attribute::{CarriedAs, SegOrigin, origin};
use crate::names::role::{
    CapEnd, EntityKind, LoftFacing, LoftRim, MeridianEnd, NameRef, PartEnd, PieceRun,
    ProfileEdgeRef, ProfileVertexRef, Qualifier, RegionRef, RimSupport, RoleSeg, SectionCircle,
    Sense, StableName, fragment_tail_start,
};
use crate::node::{RecipeNodeId, SectionId, StepId};
use crate::spoken::Carry;
use crate::spoken::{Entered, Say, SiteSpeaker, Speaker};
use profile::PieceRole;

/// **A name in words** ([module docs](self)): `the end cap of Extrude
/// e548`, `the part above the split of the side wall over loop 0 step 2
/// of Extrude e548`. Article-led, so a
/// sentence takes it as a noun phrase.
///
/// Its `Display` says each node and profile step by its tag, in full;
/// said by a [`Speaker`] ([`crate::Said`]), as that speaker's document holds
/// them, at that speaker's detail. The name's own `Display` is this.
///
/// **What an instance marked is the part's** ([`RoleSeg::OfPart`]), and is
/// said as that instance's copy, in the words of the part's own document
/// where the speaker has it at hand ([`crate::NameTables::part`]): `pin 1's
/// copy of the end cap of Extrude 1`; and by its kind where it does not:
/// `pin 1's copy of a face`.
#[derive(Clone, Copy)]
pub struct LeafRole<'a>(pub &'a StableName);

/// **`name` in words** ([`LeafRole`]).
#[must_use]
pub fn leaf_role(name: &StableName) -> LeafRole<'_> {
    LeafRole(name)
}

/// The name as read where the enclosing sentence is ([`Speaker::here`]).
impl Say for LeafRole<'_> {
    fn say(&self, f: &mut crate::Sentence, by: Speaker<'_>) -> fmt::Result {
        f.append(said_at(self.0, by.here()));
        Ok(())
    }
}

/// `name`'s words, as `by` says it where it was read, at the detail its
/// table gives it.
pub(crate) fn said_at(name: &StableName, by: SiteSpeaker<'_>) -> Sentence {
    words(name, by, &by.detail_of(name))
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for LeafRole<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl LeafRole<'_> {
    /// **The nodes these words say the entity is at**, as `by` says
    /// them: the feature that made it ([`Self::feature`]), then each
    /// node a join says it was carried in at, outermost first. All are
    /// the speaker's own document's: what a part's name says past the
    /// instance is the part's. A carry
    /// `by` says nothing of (a target's survivor, a subtract's `from`)
    /// names no node, and neither does a wrap: the full form never says
    /// a split's, a copy's or a cut's node ([module docs](self)). A
    /// sentence that says which node holds the entity says it only
    /// where it is not one of these.
    #[must_use]
    pub fn nodes(&self, by: SiteSpeaker<'_>) -> Vec<RecipeNodeId> {
        let walk = walk(self.0, by);
        let feature = walk.feature().into_iter();
        feature
            .chain(walk.here().iter().filter_map(|step| match step {
                Step::Join(join, _) => Some(join.at),
                Step::Wrap(_) => None,
            }))
            .collect()
    }

    /// **The feature of the speaker's document the entity is of**: the
    /// node that made it ([`role_leaf`]'s), or, for a part's entity, the
    /// instance it came in through; `None` where nothing says whose it is.
    #[must_use]
    pub fn feature(&self, by: SiteSpeaker<'_>) -> Option<RecipeNodeId> {
        walk(self.0, by).feature()
    }
}

/// **The name whose role a [`LeafRole`] says**: `name` with every
/// carrying segment looked through ([`origin`]) and every fragment
/// qualifier dropped. Its node is the feature the sentence says, the
/// one that minted the entity ([`super::attribute`](fn@super::attribute)'s answer, where
/// that walk finds one). It asks the name alone, so for a part's name it
/// is a node of the part's ([`LeafRole::feature`] asks where it is read).
#[must_use]
pub fn role_leaf(name: &StableName) -> &StableName {
    walk(name, Speaker::TAG.unread()).leaf
}

/// Where a cited name sits in a sentence: the index of each citation on
/// the way down from the name said, the name itself at `[]`. Numbered by
/// the name's structure, so one position means the same citation at
/// every detail.
pub(crate) type Pos = Vec<u16>;

/// **How much of the names a name cites is said.** The name's own role,
/// feature and joins are said at every detail; a cited name is said in
/// full where the detail opens its position, and by its kind ("a face")
/// where it does not. A list of cited names says those it opens and how
/// many more, or how many of what kind where it opens none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Detail {
    /// Every citation opened, its run-on citations bracketed: the form
    /// two distinct names share only where they differ in a carry's
    /// node it never says ([module docs](self)).
    Full,
    /// These citations opened, and no others.
    Open(BTreeSet<Pos>),
}

impl Detail {
    fn opens(&self, pos: &[u16]) -> bool {
        pos.is_empty()
            || match self {
                Self::Full => true,
                Self::Open(open) => open.contains(pos),
            }
    }
}

/// `name` in words at `detail`, each node and step said by `by`.
pub(crate) fn words(name: &StableName, by: SiteSpeaker<'_>, detail: &Detail) -> Sentence {
    let mut out = Sentence::new();
    say(name, by, detail, |text| out.append(text), |_| ());
    out
}

/// **The detail each name of `table` is said at within it**: what
/// [`Speaker::within`] says, so that no two names of the table read
/// alike as each is said.
///
/// A name no other reads alike with at no citation opened is said so.
/// Each other name is searched greedily against the names it reads
/// alike with there: one citation at a time is opened — the one that
/// leaves the fewest of them reading alike, the nearest among equals —
/// until none does, then each opening it can is shut again while that
/// still holds. Where opening every citation still leaves one alike,
/// the full form.
///
/// Then every name is said at its own detail, and each group of names
/// whose words are alike — each at the detail it chose, which no search
/// above compared — is said in full, until no two read alike or every
/// name still alike is said in full. A detail is unique in the table,
/// not the fewest openings.
///
/// **Where the loop ends with names alike**: two names of the table
/// that differ only in a carry's node the full form never says
/// ([`Detail::Full`]) — two merged faces, say, each citing the end cap
/// carried through the A of a different Subtract. A table of one
/// node's output first differs at a node a join says (module docs), so
/// no evaluation is known to mint such a pair; a debug build asserts
/// none does.
///
/// **Cost.** Each name of a group alike at no citation is said once per
/// detail some search of the group asks of it ([`Alike`]), and the
/// searches share those sayings: a detail one search tries is mostly
/// one every search of the group tries, since the group's names cite
/// alike. What grows with the group is comparing each name's words with
/// its rivals', quadratic in the group's size by string comparison.
///
/// Worked out by tag: a speaker holding a document says each node and
/// step it names in a spelling of its own for each, so names that read
/// apart by tag read apart said by it.
pub(crate) fn table_details(table: &NameTable) -> BTreeMap<NameRef, Detail> {
    let by = Speaker::TAG.unread();
    let names: Vec<&NameRef> = table.iter_refs().map(|(name, _)| name).collect();
    let bare = Detail::Open(BTreeSet::new());
    let mut alike: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        alike
            .entry(words(name, by, &bare).key())
            .or_default()
            .push(i);
    }
    let mut details = vec![bare; names.len()];
    for group in alike.values().filter(|group| group.len() > 1) {
        let mut said = Alike::new(group.iter().map(|&i| &**names[i]).collect());
        for (k, &i) in group.iter().enumerate() {
            details[i] = said.apart(k);
        }
    }
    let mut said: Vec<String> = names
        .iter()
        .zip(&details)
        .map(|(name, detail)| words(name, by, detail).key())
        .collect();
    loop {
        let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, words) in said.iter().enumerate() {
            groups.entry(words).or_default().push(i);
        }
        let opened: Vec<usize> = groups
            .values()
            .filter(|group| group.len() > 1)
            .flatten()
            .copied()
            .filter(|&i| details[i] != Detail::Full)
            .collect();
        if opened.is_empty() {
            debug_assert!(
                groups.values().all(|group| group.len() < 2),
                "names of one table alike in full, differing only in a carry's node the full \
                 form never says: {:?}",
                groups.iter().find(|(_, group)| group.len() > 1)
            );
            break;
        }
        for i in opened {
            details[i] = Detail::Full;
            said[i] = words(names[i], by, &Detail::Full).key();
        }
    }
    names.into_iter().cloned().zip(details).collect()
}

/// **One group of names alike at no citation, and each said at every
/// detail a search asked of it**, so that the group's searches
/// ([`Alike::apart`]) say each name at each detail once between them.
struct Alike<'n> {
    names: Vec<&'n StableName>,
    /// Each name's words, by the openings said and the name's place in
    /// the group.
    said: BTreeMap<BTreeSet<Pos>, Vec<Option<String>>>,
}

impl<'n> Alike<'n> {
    fn new(names: Vec<&'n StableName>) -> Self {
        Self {
            names,
            said: BTreeMap::new(),
        }
    }

    /// The words of the group's `i`th name with `open` opened.
    fn words(&mut self, open: &BTreeSet<Pos>, i: usize) -> &str {
        let len = self.names.len();
        let row = self
            .said
            .entry(open.clone())
            .or_insert_with(|| vec![None; len]);
        let name = self.names[i];
        row[i].get_or_insert_with(|| {
            words(name, Speaker::TAG.unread(), &Detail::Open(open.clone())).key()
        })
    }

    /// How many of `among` read alike with the `i`th name at `open`.
    fn count(&mut self, open: &BTreeSet<Pos>, i: usize, among: &[usize]) -> usize {
        let mine = self.words(open, i).to_owned();
        among
            .iter()
            .filter(|&&j| self.words(open, j) == mine)
            .count()
    }

    /// A detail at which the group's `i`th name reads apart from each
    /// other name of the group, each said at that same detail, found
    /// greedily ([`table_details`]).
    fn apart(&mut self, i: usize) -> Detail {
        let rivals: Vec<usize> = (0..self.names.len()).filter(|&j| j != i).collect();
        let mut open = BTreeSet::new();
        let mut left = rivals.clone();
        let mut shut = cited_positions(self.names[i], Speaker::TAG.unread());
        loop {
            let mine = self.words(&open, i).to_owned();
            left.retain(|&j| self.words(&open, j) == mine);
            if left.is_empty() {
                // An opening can make alike a rival an earlier detail
                // told apart ("2 faces" and "2 entities" both open to
                // "the side wall … and 1 more"), so every rival is asked
                // again.
                left = rivals
                    .iter()
                    .copied()
                    .filter(|&j| self.words(&open, j) == mine)
                    .collect();
                if left.is_empty() {
                    break;
                }
            }
            // The citations said now: those whose citing name is open.
            let detail = Detail::Open(open.clone());
            let sayable: Vec<usize> = (0..shut.len())
                .filter(|&k| detail.opens(&shut[k][..shut[k].len() - 1]))
                .collect();
            let Some(pick) = sayable.iter().copied().min_by_key(|&k| {
                let mut tried = open.clone();
                tried.insert(shut[k].clone());
                self.count(&tried, i, &left)
            }) else {
                return Detail::Full;
            };
            open.insert(shut.remove(pick));
        }
        // An opening a later one made needless is shut again, with every
        // opening beneath it, while the name still reads apart; in
        // reverse order, so an opening is tried before the one it sits
        // beneath.
        for pos in open.clone().iter().rev() {
            let mut fewer = open.clone();
            fewer.retain(|kept| !kept.starts_with(pos));
            if self.count(&fewer, i, &rivals) == 0 {
                open = fewer;
            }
        }
        Detail::Open(open)
    }
}

/// Every citation of `name`'s full form, nearest first.
fn cited_positions(name: &StableName, by: SiteSpeaker<'_>) -> Vec<Pos> {
    let mut all = Vec::new();
    say(
        name,
        by,
        &Detail::Full,
        |_| (),
        |pos| {
            if !pos.is_empty() {
                all.push(pos.to_vec());
            }
        },
    );
    all.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    all
}

/// The sentence, from an explicit stack: each piece of text to `text`,
/// each name it says to `at` by position.
fn say(
    name: &StableName,
    by: SiteSpeaker<'_>,
    detail: &Detail,
    mut text: impl FnMut(Sentence),
    mut at: impl FnMut(&[u16]),
) {
    let mut stack = vec![Item::Name(name, Pos::new(), by)];
    while let Some(item) = stack.pop() {
        match item {
            Item::Text(words) => text(words),
            Item::Name(name, pos, by) => {
                at(&pos);
                stack.extend(expand(name, &pos, by, detail).into_iter().rev());
            }
        }
    }
}

/// One piece of a sentence under construction: words, or a name to say
/// at its position, by a speaker at the node it is read at.
enum Item<'n, 's> {
    Text(Sentence),
    Name(&'n StableName, Pos, SiteSpeaker<'s>),
}

fn text<'n, 's>(s: impl Into<Sentence>) -> Item<'n, 's> {
    Item::Text(s.into())
}

/// A name said by its kind alone: `a face`.
fn kind_np(kind: EntityKind) -> String {
    format!("{} {}", kind.article(), kind.noun())
}

/// The names one level of a sentence cites, numbered in the order it
/// cites them.
struct Cites<'p, 'd, 's> {
    pos: &'p [u16],
    next: u16,
    detail: &'d Detail,
    /// Who says the names cited, at the node that cites them.
    by: SiteSpeaker<'s>,
}

impl<'s> Cites<'_, '_, 's> {
    /// Whether `leaf`'s words end in its node already: a conventional
    /// vertex cites its closed edge, of the same node, opened in full,
    /// so saying the node again after it would say it twice.
    fn said_whole_within(&self, leaf: &StableName) -> bool {
        let [RoleSeg::ConventionalVertex(edge)] = leaf.path.as_slice() else {
            return false;
        };
        let mut pos = self.pos.to_vec();
        pos.push(self.next);
        edge.node == leaf.node && self.detail.opens(&pos)
    }

    fn at(&mut self) -> Pos {
        let mut pos = self.pos.to_vec();
        pos.push(self.next);
        self.next = self.next.saturating_add(1);
        pos
    }

    /// One cited name.
    fn one<'n>(&mut self, name: &'n StableName) -> Item<'n, 's> {
        Item::Name(name, self.at(), self.by)
    }

    /// A list of cited names: those opened in full, then how many more;
    /// where none is opened, how many of what kind.
    fn list<'n>(&mut self, names: &'n [StableName]) -> Vec<Item<'n, 's>> {
        let Some(first) = names.first() else {
            return vec![text("nothing")];
        };
        let at: Vec<Pos> = names.iter().map(|_| self.at()).collect();
        let opened: Vec<(&'n StableName, Pos)> = names
            .iter()
            .zip(at)
            .filter(|(_, pos)| self.detail.opens(pos))
            .collect();
        if opened.is_empty() {
            if let [one] = names {
                return vec![text(kind_np(one.kind))];
            }
            let plural = if names.iter().all(|n| n.kind == first.kind) {
                plural(first.kind)
            } else {
                "entities"
            };
            return vec![text(format!("{} {plural}", names.len()))];
        }
        let rest = names.len() - opened.len();
        let said = opened.len();
        let mut items = Vec::new();
        for (i, (name, pos)) in opened.into_iter().enumerate() {
            if i > 0 {
                items.push(text(if i + 1 == said && rest == 0 {
                    " and "
                } else {
                    ", "
                }));
            }
            items.push(Item::Name(name, pos, self.by));
        }
        if rest > 0 {
            items.push(text(format!(" and {rest} more")));
        }
        items
    }
}

/// A carry the walk looked through that changed the entity, said around
/// the leaf.
enum Wrap<'n, 's> {
    /// A fragment, its qualifier said where the name is read.
    Part(&'n Qualifier, SiteSpeaker<'s>),
    /// A part's entity, as this instance's copy of it, the instance said
    /// by the document that holds it.
    Instance(RecipeNodeId, SiteSpeaker<'s>),
    Split,
    ToolCopy,
    Member(&'n super::role::MemberAt),
    Cut,
}

/// A carry through a secondary operand, at the node that carried it.
#[derive(Clone, Copy)]
struct Join {
    /// The node that carried the entity in.
    at: RecipeNodeId,
    /// The read it came through.
    read: crate::VarId,
}

/// A carry the walk looked through and says: around the leaf, or as a
/// join, by the document whose ids it is in.
enum Step<'n, 's> {
    Wrap(Wrap<'n, 's>),
    Join(Join, SiteSpeaker<'s>),
}

/// A name, its carrying segments and qualifiers looked through.
struct Walk<'n, 's> {
    /// The carries said, outermost first.
    steps: Vec<Step<'n, 's>>,
    /// The name the walk stopped at.
    leaf: &'n StableName,
    /// The document whose ids the leaf is in: `None` for a part's that
    /// is not at hand and for a name nothing places, whose leaf is said by
    /// its kind.
    by: Option<SiteSpeaker<'s>>,
}

impl<'n, 's> Walk<'n, 's> {
    /// The steps in the ids of the document the name was read in: those
    /// outside the first instance.
    fn here(&self) -> &[Step<'n, 's>] {
        let instance = |step: &Step<'n, 's>| matches!(step, Step::Wrap(Wrap::Instance(..)));
        let end = self.steps.iter().position(instance);
        &self.steps[..end.unwrap_or(self.steps.len())]
    }

    /// The words for the node that made the leaf, which nothing says where
    /// its document is not at hand.
    fn made_by(&self) -> Sentence {
        self.by
            .map_or_else(Sentence::new, |by| sentence!(by.node(self.leaf.node)))
    }

    /// The node of the document the name was read in that the entity is
    /// of ([`LeafRole::feature`]).
    fn feature(&self) -> Option<RecipeNodeId> {
        match self.steps.get(self.here().len()) {
            Some(Step::Wrap(Wrap::Instance(instance, _))) => Some(*instance),
            _ => self.by.map(|_| self.leaf.node),
        }
    }
}

/// `name`'s walk as `by` says it: a join `by` says nothing of is no
/// step, so it neither brackets nor runs a cited name on. Under an
/// instance's mark the walk goes on in the part's document, past the gather
/// of its product ([`SiteSpeaker::entered`]), which the part's own drawing
/// never says.
fn walk<'n, 's>(name: &'n StableName, mut by: SiteSpeaker<'s>) -> Walk<'n, 's> {
    let mut steps = Vec::new();
    let mut at = name;
    let mut gather = None;
    loop {
        let unsaid = |steps| Walk {
            steps,
            leaf: at,
            by: None,
        };
        if !by.minted(at.node) {
            return unsaid(steps);
        }
        let tail = fragment_tail_start(&at.path);
        // `[parent, Fragment(q1), Fragment(q2)]` is the q2 part of the
        // q1 part: the last qualifier is the outermost. An operation that
        // continues a body puts one on a name from below it, so what one
        // cites is read where the name is, and not at the name's node.
        steps.extend(at.path[tail..].iter().rev().filter_map(|seg| match seg {
            RoleSeg::Fragment(q) => Some(Step::Wrap(Wrap::Part(q, by))),
            _ => None,
        }));
        let stop = |steps| Walk {
            steps,
            leaf: at,
            by: Some(by.at(at.node)),
        };
        let [seg] = &at.path[..tail] else {
            return stop(steps);
        };
        let SegOrigin::Carried(of, carry) = origin(seg) else {
            return stop(steps);
        };
        let level = by;
        by = by.at(at.node);
        steps.extend(match carry {
            CarriedAs::From(read) => {
                by = level.through(read);
                let join = Join { at: at.node, read };
                (gather != Some(at.node) && !join_words(join, *by).is_empty())
                    .then_some(Step::Join(join, by))
            }
            CarriedAs::Split => Some(Step::Wrap(Wrap::Split)),
            CarriedAs::ToolCopy => Some(Step::Wrap(Wrap::ToolCopy)),
            CarriedAs::Member(at) => Some(Step::Wrap(Wrap::Member(at))),
            CarriedAs::Cut => Some(Step::Wrap(Wrap::Cut)),
            CarriedAs::OfPart => {
                match level.entered(at.node) {
                    Entered::Part(part, gathers) => {
                        by = part;
                        gather = gathers;
                    }
                    Entered::ByTag => {}
                    Entered::NotAtHand => {
                        steps.push(Step::Wrap(Wrap::Instance(at.node, level)));
                        return Walk {
                            steps,
                            leaf: of,
                            by: None,
                        };
                    }
                }
                Some(Step::Wrap(Wrap::Instance(at.node, level)))
            }
        });
        at = of;
    }
}

/// A walk's steps in levels, outermost first: each level's joins, said
/// after its words, and its wraps, said around the next level —
/// bracketed — or, at the last level, around the leaf.
type Level<'w, 'n, 's> = (&'w [Step<'n, 's>], &'w [Step<'n, 's>]);

fn levels<'w, 'n, 's>(steps: &'w [Step<'n, 's>]) -> Vec<Level<'w, 'n, 's>> {
    let mut levels = Vec::new();
    let mut rest = steps;
    loop {
        let joins = rest
            .iter()
            .take_while(|step| matches!(step, Step::Join(..)))
            .count();
        let (joins, after) = rest.split_at(joins);
        let wraps = after
            .iter()
            .take_while(|step| matches!(step, Step::Wrap(_)))
            .count();
        let (wraps, inner) = after.split_at(wraps);
        levels.push((joins, wraps));
        if inner.is_empty() {
            return levels;
        }
        rest = inner;
    }
}

fn wraps<'w, 'n, 's>(
    steps: &'w [Step<'n, 's>],
) -> impl DoubleEndedIterator<Item = &'w Wrap<'n, 's>> {
    steps.iter().filter_map(|step| match step {
        Step::Wrap(wrap) => Some(wrap),
        Step::Join(..) => None,
    })
}

/// The sentence of `name` at `pos`, one level: its words, and the names
/// it cites still to be said.
fn expand<'n, 's>(
    name: &'n StableName,
    pos: &[u16],
    by: SiteSpeaker<'s>,
    detail: &Detail,
) -> Vec<Item<'n, 's>> {
    if !detail.opens(pos) {
        return vec![text(kind_np(name.kind))];
    }
    let walk = walk(name, by);
    assembled(&walk, walk.made_by(), pos, detail)
}

/// A walked name as the pieces it is said by, `feature` the words for the
/// node that made its leaf.
fn assembled<'n, 's>(
    Walk { steps, leaf, by }: &Walk<'n, 's>,
    feature: Sentence,
    pos: &[u16],
    detail: &Detail,
) -> Vec<Item<'n, 's>> {
    let mut cites = Cites {
        pos,
        next: 0,
        detail,
        by: by.unwrap_or(Speaker::TAG.unread()),
    };
    let levels = levels(steps);
    let last = levels.len() - 1;
    let mut items: Vec<Item<'n, 's>> = Vec::new();
    for (k, (_, level)) in levels.iter().enumerate() {
        items.extend(wraps(level).map(|w| text(prefix(w))));
        if k < last {
            items.push(text("("));
        }
    }
    match *by {
        Some(by) => {
            let said_whole = cites.said_whole_within(leaf);
            items.extend(head(leaf, *by, &mut cites));
            if !said_whole {
                items.push(text(sentence!(" of ", feature)));
            }
        }
        None => items.push(text(kind_np(leaf.kind))),
    }
    for (k, (joins, level)) in levels.iter().enumerate().rev() {
        if k < last {
            items.push(text(")"));
        }
        for wrap in wraps(level).rev() {
            if let Wrap::Part(q, by) = *wrap {
                cites.by = by;
                let (word, names) = match q {
                    Qualifier::Borders(walls) => (" bordering ", walls),
                    Qualifier::Keeps(edges) => (" along ", edges),
                    Qualifier::Ends(ends) => (" between ", ends),
                };
                items.push(text(word));
                items.extend(cites.list(names));
            }
        }
        for step in *joins {
            if let Step::Join(join, by) = *step {
                items.push(text(join_words(join, *by)));
            }
        }
    }
    // A cited name whose words run on past its node — a qualifier's
    // list, a join — is bracketed, so nothing the citing sentence says
    // after it reads as more of it.
    let (joins, outer) = levels[0];
    let runs_on = !joins.is_empty()
        || wraps(outer).any(|wrap| {
            matches!(
                wrap,
                Wrap::Part(
                    Qualifier::Borders(_) | Qualifier::Keeps(_) | Qualifier::Ends(_),
                    ..
                )
            )
        });
    if runs_on && !pos.is_empty() {
        items.insert(0, text("("));
        items.push(text(")"));
    }
    items
}

/// **The words for the node that made `name`'s entity, and what tells it
/// from another's**: those words as they are shown, after each instance
/// the entity came in through. The words are empty for
/// a part that is not at hand.
pub(crate) fn made_by(name: &StableName, by: SiteSpeaker<'_>) -> (Sentence, String) {
    let walk = walk(name, by);
    let made = walk.made_by();
    let mut shown = String::new();
    for wrap in wraps(&walk.steps) {
        if let Wrap::Instance(..) = wrap {
            shown.push_str(&prefix(wrap).shown());
        }
    }
    shown.push_str(&made.shown());
    (made, shown)
}

/// **A name's own words** ([`beside`]): its role and `feature`, the
/// words for the node that made its leaf, with no join it carries and each
/// thing its role cites said by its kind alone.
pub(crate) fn own(name: &StableName, by: SiteSpeaker<'_>, feature: Sentence) -> Sentence {
    let mut walk = walk(name, by);
    walk.steps.retain(|step| matches!(step, Step::Wrap(_)));
    let closed = Detail::Open(BTreeSet::new());
    let mut out = Sentence::new();
    for item in assembled(&walk, feature, &[], &closed) {
        match item {
            Item::Text(words) => out.append(words),
            Item::Name(cited, ..) => out.append(kind_np(cited.kind).into()),
        }
    }
    out
}

/// **The reads `name`'s entity was carried through**, outermost first,
/// each with the node that carried it: two bodies of one table that hold
/// one feature differ in one.
pub(crate) fn carried(name: &StableName) -> Vec<(RecipeNodeId, crate::VarId)> {
    walk(name, Speaker::TAG.unread())
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Join(Join { at, read }, _) => Some((*at, *read)),
            Step::Wrap(_) => None,
        })
        .collect()
}

/// The words a join says after the name it carried: what the carrying
/// node made of the read. An entity of a body that an operation continues
/// is not carried in, and its name says no such node (N1).
fn join_words(Join { at, read }: Join, by: Speaker<'_>) -> Sentence {
    match by.carry(at) {
        Some(Carry::Subtract) => sentence!(", cut in at ", by.node_as_kind(at, "Subtract")),
        Some(Carry::Union) => sentence!(
            ", joined at ",
            by.node_as_kind(at, "Union"),
            " from ",
            by.read(read)
        ),
        Some(Carry::Intersect) => sentence!(
            ", intersected at ",
            by.node_as_kind(at, "Intersect"),
            " from ",
            by.read(read)
        ),
        // Whether the carry joins is the document's to say; the read it
        // came through is the name's own, and two carries through two
        // reads are two names.
        None => sentence!(
            ", through ",
            Sentence::from(crate::ByTag::Carry(read)),
            " at ",
            by.node(at)
        ),
    }
}

/// The words a carry says before the leaf.
fn prefix(wrap: &Wrap<'_, '_>) -> Sentence {
    match wrap {
        Wrap::Split => "the split's part of ".into(),
        Wrap::ToolCopy => "the split's copy of ".into(),
        Wrap::Member(at) => format!("member {}'s copy of ", member_values(at)).into(),
        Wrap::Instance(instance, by) => sentence!(by.node(*instance), "'s copy of "),
        Wrap::Cut => "the surviving part of ".into(),
        Wrap::Part(Qualifier::Borders(_) | Qualifier::Keeps(_) | Qualifier::Ends(_), ..) => {
            "the part of ".into()
        }
    }
}

/// A member's index values as its name says them: the one value of a
/// one-index family, a tuple of several.
fn member_values(at: &super::role::MemberAt) -> String {
    let values: Vec<u32> = at.iter().map(|&(_, value)| value).collect();
    member_said(&values)
}

/// Which member of a family stands at the index values `at`, in words'
/// digits: the one value of a one-index family, a tuple of several.
pub(crate) fn member_said(at: &[u32]) -> String {
    match at {
        [value] => value.to_string(),
        values => {
            let values: Vec<String> = values.iter().map(u32::to_string).collect();
            format!("({})", values.join(", "))
        }
    }
}

fn plural(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Body => "bodies",
        EntityKind::Face => "faces",
        EntityKind::Edge => "edges",
        EntityKind::Vertex => "vertices",
    }
}

fn cap(e: CapEnd) -> &'static str {
    match e {
        CapEnd::Start => "start",
        CapEnd::End => "end",
    }
}

fn meridian(e: MeridianEnd) -> &'static str {
    match e {
        MeridianEnd::Start => "start",
        MeridianEnd::End => "end",
        MeridianEnd::Seam => "seam",
    }
}

/// A profile piece's role as a noun phrase: an indexed piece by its
/// index (`piece 1`), any other by its article (`the leg`).
pub(crate) fn role_np(role: PieceRole) -> String {
    match role {
        PieceRole::Piece(_) => role.to_string(),
        PieceRole::Leg | PieceRole::RunIn | PieceRole::Arc | PieceRole::RunOut => {
            format!("the {role}")
        }
    }
}

/// A profile piece of `feature`'s profile: its role, and the step that
/// drew it as the profile pane numbers it — with the profile, unless
/// `feature` is that profile or reads it alone — or, on a kernel-built
/// section, which circle. A leg is its step's only piece, so the step alone says
/// it (`loop 0 step 2`); a fillet's pieces say which (`the arc of loop
/// 0 step 2`).
pub(crate) fn piece(e: &ProfileEdgeRef, feature: RecipeNodeId, by: Speaker<'_>) -> Sentence {
    match e {
        ProfileEdgeRef::Piece { step, role, member } => {
            let step = match by.step(*step) {
                Some(at)
                    if feature == at.profile()
                        || by.sole_profile(feature) == Some(at.profile()) =>
                {
                    Sentence::from(at.to_string())
                }
                Some(at) => sentence!(format_args!("{at} in "), by.node(at.profile())),
                None => Sentence::from(crate::ByTag::Step(*step)),
            };
            let piece = match role {
                PieceRole::Leg => step,
                _ => sentence!(format_args!("{} of ", role_np(*role)), step),
            };
            if member.is_empty() {
                piece
            } else {
                sentence!(format_args!("member {}'s ", member_values(member)), piece)
            }
        }
        ProfileEdgeRef::Section { circle, role } => Sentence::from(format!(
            "{} of the {} circle",
            role_np(*role),
            match circle {
                SectionCircle::Outer => "outer",
                SectionCircle::Bore => "bore",
            }
        )),
        ProfileEdgeRef::Edge { step, edge } => {
            let side = sentence!(by.here().name(edge));
            match own_step(*step, feature, by) {
                Some(step) => sentence!(side, ", in ", step),
                None => side,
            }
        }
    }
}

/// Which region of `feature`'s profile a cap is, after the cap's own
/// words: ` over loop 1`, the loop that bounds it as the profile pane
/// numbers it, with the profile as [`piece`] says it, or by the step's
/// tag where the speaker's document does not hold the step. Nothing
/// where the profile can have one region only, so that the cap's own
/// words are enough.
fn over_region(r: &RegionRef, feature: RecipeNodeId, by: Speaker<'_>) -> Sentence {
    let one_region = || Sentence::from("");
    let RegionRef::Drawn { step, member } = r else {
        // A tube's section, which the kernel builds as one region.
        return one_region();
    };
    let at = by.step(*step);
    if member.is_empty() && at.is_some_and(crate::spoken::StepAt::in_the_sole_loop) {
        // The profile writes one loop, and draws it once.
        return one_region();
    }
    let lp = match at {
        Some(at) => {
            let own = feature == at.profile() || by.sole_profile(feature) == Some(at.profile());
            let lp = Sentence::from(match at.loop_() {
                Some(l) => format!("loop {l}"),
                None => "the path".to_owned(),
            });
            if own {
                lp
            } else {
                sentence!(lp, " in ", by.node(at.profile()))
            }
        }
        None => sentence!(
            "the loop ",
            Sentence::from(crate::ByTag::Step(*step)),
            " opens"
        ),
    };
    if member.is_empty() {
        sentence!(" over ", lp)
    } else {
        sentence!(
            format_args!(" over member {}'s ", member_values(member)),
            lp
        )
    }
}

/// The step `step`, where it is of another profile than `feature` reads
/// alone, or cannot be numbered: what a side of a face's own loop, whose
/// edge says where it is, needs said beside it.
fn own_step(step: StepId, feature: RecipeNodeId, by: Speaker<'_>) -> Option<Sentence> {
    let at = by.step(step)?;
    (by.sole_profile(feature) != Some(at.profile()) && feature != at.profile())
        .then(|| sentence!(format_args!("{at} in "), by.node(at.profile())))
}

/// [`piece`] at one level of a name: a side of a face's own loop cites its
/// edge as the level cites any other name.
fn piece_at<'n, 's>(
    e: &'n ProfileEdgeRef,
    feature: RecipeNodeId,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    match e {
        ProfileEdgeRef::Edge { step, edge } => {
            let mut said = vec![cites.one(edge)];
            said.extend(own_step(*step, feature, by).map(|step| text(sentence!(", in ", step))));
            said
        }
        ProfileEdgeRef::Piece { .. } | ProfileEdgeRef::Section { .. } => {
            vec![text(piece(e, feature, by))]
        }
    }
}

/// A run of pieces: authored ones in the order they are drawn, and a
/// face's own sides, which have none, as a set.
fn run<'n, 's>(
    r: &'n PieceRun,
    feature: RecipeNodeId,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    let between = match r.pieces() {
        [ProfileEdgeRef::Edge { .. }, ..] => " and ",
        _ => ", then ",
    };
    pieces(
        between,
        r.pieces().iter().map(|e| piece_at(e, feature, by, cites)),
    )
}

/// **The sections a loft wall or seam spans, said** before its pieces:
/// nothing for one that spans the whole loft ([`Speaker::spans_loft`]),
/// `between sections <a> and <b> ` for a slab's two, each by its
/// numeral, and `through sections ...` for a wall the document at hand
/// no longer holds whole.
fn between(
    sections: impl Iterator<Item = crate::node::SectionId>,
    feature: RecipeNodeId,
    by: Speaker<'_>,
) -> String {
    let sections: Vec<_> = sections.collect();
    if by.spans_loft(feature, &sections) {
        return String::new();
    }
    let said: Vec<String> = sections
        .iter()
        .map(|&s| by.section_numeral(feature, s))
        .collect();
    match said.as_slice() {
        [a, b] => format!("between sections {a} and {b} "),
        _ => format!("through sections {} ", said.join(", ")),
    }
}

fn pieces<'n, 's>(
    between: &'static str,
    said: impl Iterator<Item = Vec<Item<'n, 's>>>,
) -> Vec<Item<'n, 's>> {
    let mut out = Vec::new();
    for (i, piece) in said.enumerate() {
        if i > 0 {
            out.push(text(between));
        }
        out.extend(piece);
    }
    out
}

fn vertex<'n, 's>(
    v: &'n ProfileVertexRef,
    feature: RecipeNodeId,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    match v {
        ProfileVertexRef::Between { step, from, to } => {
            let mut said = vec![
                text("the corner from "),
                cites.one(from),
                text(" to "),
                cites.one(to),
            ];
            said.extend(own_step(*step, feature, by).map(|step| text(sentence!(", in ", step))));
            said
        }
        ProfileVertexRef::Piece { .. } | ProfileVertexRef::Section { .. } => {
            vec![text(sentence!(
                "the start of ",
                piece(&v.piece(), feature, by)
            ))]
        }
    }
}

/// A wrapped loft's strut, by the piece of section `s` whose direction it is
/// at.
fn facing<'n, 's>(
    s: SectionId,
    at: &'n LoftFacing,
    feature: RecipeNodeId,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    let mut said = vec![text(format!(
        "section {}'s strut at ",
        by.section_numeral(feature, s)
    ))];
    match at {
        LoftFacing::Side(e) => said.extend(piece_at(e, feature, by, cites)),
        LoftFacing::ArcStart(e) => {
            said.push(text("the start of "));
            said.extend(piece_at(e, feature, by, cites));
        }
        LoftFacing::ArcEnd(e) => {
            said.push(text("the end of "));
            said.extend(piece_at(e, feature, by, cites));
        }
        LoftFacing::Vertex(v @ ProfileVertexRef::Between { .. }) => {
            said.extend(vertex(v, feature, by, cites));
        }
        // The corner that a strut at an arc's start is at reads alike.
        LoftFacing::Vertex(v) => said.push(text(sentence!(
            "the point where ",
            piece(&v.piece(), feature, by),
            " starts"
        ))),
    }
    said
}

/// Where a part of a loft entity ends, `vertex` being what its pieces say.
fn part_end<'n, 's>(
    end: &'n PartEnd,
    vertex: &'static str,
    feature: RecipeNodeId,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    match end {
        PartEnd::Vertex => vec![text(vertex)],
        PartEnd::Strut(s) => vec![text(format!("strut {}", by.strut_numeral(feature, *s)))],
        PartEnd::Facing(s, at) => facing(*s, at, feature, by, cites),
    }
}

/// The role the walk stopped at, in words, before its feature: one
/// segment's role ([`role`]); at a seam junction, each seam that meets
/// there; for a path no operation mints, each segment's role in turn,
/// so that name too reads apart from every other.
fn head<'n, 's>(
    leaf: &'n StableName,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    let path = &leaf.path[..fragment_tail_start(&leaf.path)];
    let (lead, segs) = match path {
        [] => return vec![text(format!("the {}", leaf.kind.noun()))],
        [seg] => return role(seg, leaf, by, cites),
        // A strut's part, a sub-arc piece or a joint of a loft entity, or
        // a leg's piece or joint of a path sweep's, each said before the
        // whole it cuts.
        [whole, parts @ ..] if parts.iter().all(cuts) => {
            let mut items = Vec::new();
            for part in parts.iter().rev() {
                items.extend(role(part, leaf, by, cites));
                items.push(text(" "));
            }
            items.extend(role(whole, leaf, by, cites));
            return items;
        }
        many if many.iter().all(|s| matches!(s, RoleSeg::Seam { .. })) => {
            ("the junction of ", many)
        }
        many => ("the composite role of ", many),
    };
    let mut items = vec![text(lead)];
    for (i, seg) in segs.iter().enumerate() {
        if i > 0 {
            items.push(text("; "));
        }
        items.extend(role(seg, leaf, by, cites));
    }
    items
}

/// Whether a segment is SAID of the whole the segments before it name:
/// a piece of it ([`RoleSeg::is_piece`], the narrower question that a name
/// pattern asks), or what lies on it, as a joint, a strut's end, a turn or
/// a leg.
fn cuts(seg: &RoleSeg) -> bool {
    seg.is_piece()
        || matches!(
            seg,
            RoleSeg::SubArcJoint(_)
                | RoleSeg::AtStrut(_)
                | RoleSeg::AtFacing(..)
                | RoleSeg::Turn(_)
                | RoleSeg::Leg(_)
                | RoleSeg::LegJoint(_)
        )
}

/// A crossing's sense as the verb its line takes before what it is
/// read against.
fn sense_verb(sense: &Sense) -> &'static str {
    match sense {
        Sense::Enters => "enters",
        Sense::Leaves => "leaves",
        Sense::Outside => "meets from outside",
        Sense::Inside => "meets from inside",
        Sense::Through { .. } => "crosses",
    }
}

/// What a `Through` sense says between its line and its verb: the
/// things it enters along, each cited, or that it leaves along each
/// where it enters along none; nothing for any other sense.
fn entering<'n, 's>(sense: &'n Sense, cites: &mut Cites<'_, '_, 's>) -> Vec<Item<'n, 's>> {
    let Sense::Through { entering } = sense else {
        return Vec::new();
    };
    if entering.is_empty() {
        return vec![text(", leaving along each of its things,")];
    }
    let mut out = vec![text(", entering along ")];
    for (i, n) in entering.iter().enumerate() {
        if i > 0 {
            out.push(text(if i + 1 == entering.len() {
                " and "
            } else {
                ", "
            }));
        }
        out.push(cites.one(n));
    }
    out.push(text(","));
    out
}

/// What a vertex where lines meet a body is called: a crossing where
/// any of its lines passes through, a touch where none does.
fn meeting<'a>(senses: impl IntoIterator<Item = &'a Sense>) -> &'static str {
    if senses.into_iter().any(Sense::crosses) {
        "the crossing where "
    } else {
        "the touch where "
    }
}

/// One segment of `leaf`'s head, in words. Exhaustive over [`RoleSeg`],
/// so a new segment is given words here or the compile breaks, and each
/// segment's words differ from every other's.
fn role<'n, 's>(
    seg: &'n RoleSeg,
    leaf: &'n StableName,
    by: Speaker<'s>,
    cites: &mut Cites<'_, '_, 's>,
) -> Vec<Item<'n, 's>> {
    let f = leaf.node;
    let kind = leaf.kind.noun();
    let one = |s: Sentence| vec![text(s)];
    // `lead`, then what it is over.
    fn over<'n, 's>(lead: impl Into<Sentence>, of: Vec<Item<'n, 's>>) -> Vec<Item<'n, 's>> {
        let mut said = vec![text(lead)];
        said.extend(of);
        said
    }
    match seg {
        RoleSeg::OutputBody => one(Sentence::from("the output body")),
        RoleSeg::Cap(e, r) => one(sentence!(
            format_args!("the {} cap", cap(*e)),
            over_region(r, f, by)
        )),
        RoleSeg::Lateral(r) => over("the side wall over ", run(r, f, by, cites)),
        RoleSeg::RimEdge(c, r) => over(
            format!("the {} rim edge over ", cap(*c)),
            run(r, f, by, cites),
        ),
        RoleSeg::LateralEdge(v) => over("the lateral edge over ", vertex(v, f, by, cites)),
        RoleSeg::CapVertex(c, v) => over(
            format!("the {} cap vertex over ", cap(*c)),
            vertex(v, f, by, cites),
        ),
        RoleSeg::LoftWall(at) => over(
            format!(
                "the loft wall {}over ",
                between(at.iter().map(|&(s, _)| s), f, by)
            ),
            pieces(
                ", then ",
                at.iter().map(|(_, rim)| match rim {
                    LoftRim::Side(e) | LoftRim::Within(e) => piece_at(e, f, by, cites),
                    LoftRim::Corner(v) => vertex(v, f, by, cites),
                }),
            ),
        ),
        RoleSeg::LoftSeam(at) => over(
            format!(
                "the loft seam {}over ",
                between(at.iter().map(|&(s, _)| s), f, by)
            ),
            pieces(", then ", at.iter().map(|(_, v)| vertex(v, f, by, cites))),
        ),
        RoleSeg::LoftSectionEdge(s, e) => over(
            format!("the loft section {} edge over ", by.section_numeral(f, *s)),
            piece_at(e, f, by, cites),
        ),
        RoleSeg::LoftSectionVertex(s, v) => over(
            format!(
                "the loft section {} vertex over ",
                by.section_numeral(f, *s)
            ),
            vertex(v, f, by, cites),
        ),
        RoleSeg::SubArc(q) => one(Sentence::from(format!("sub-arc {} of", u64::from(*q) + 1))),
        RoleSeg::SubArcJoint(q) => one(Sentence::from(format!(
            "the joint of sub-arcs {} and {} of",
            q,
            u64::from(*q) + 1
        ))),
        RoleSeg::Between(from, to) => {
            let mut said = over("the part from ", part_end(from, "its start", f, by, cites));
            said.push(text(" to "));
            said.extend(part_end(to, "its end", f, by, cites));
            said.push(text(", of"));
            said
        }
        RoleSeg::AtStrut(s) => one(Sentence::from(format!(
            "the {kind} at strut {} of",
            by.strut_numeral(f, *s)
        ))),
        RoleSeg::AtFacing(s, at) => {
            let mut said = over(format!("the {kind} at "), facing(*s, at, f, by, cites));
            said.push(text(", of"));
            said
        }
        RoleSeg::Turn(to) => one(Sentence::from(match to {
            super::role::EdgeTurnTo::Convex => "the vertex where the corner turns convex, of",
            super::role::EdgeTurnTo::Concave => "the vertex where the corner turns concave, of",
        })),
        RoleSeg::Leg(k) => one(Sentence::from(format!(
            "the sweep's leg {} of",
            u64::from(*k) + 1
        ))),
        RoleSeg::LegJoint(k) => one(Sentence::from(format!(
            "the joint of the sweep's legs {} and {} of",
            k,
            u64::from(*k) + 1
        ))),
        RoleSeg::Band(r) => over("the band face over ", run(r, f, by, cites)),
        RoleSeg::BandRim(v) => over("the band rim over ", vertex(v, f, by, cites)),
        RoleSeg::Meridian(m, r) => over(
            format!("the {} meridian edge over ", meridian(*m)),
            run(r, f, by, cites),
        ),
        RoleSeg::MeridianVertex(m, v) => over(
            format!("the {} meridian vertex over ", meridian(*m)),
            vertex(v, f, by, cites),
        ),
        RoleSeg::RevolveCap(m, r) => one(sentence!(
            format_args!("the {} wedge cap", meridian(*m)),
            over_region(r, f, by)
        )),
        RoleSeg::Pole(v) => over("the pole over ", vertex(v, f, by, cites)),
        RoleSeg::AxisEdge(r) => over("the axis edge over ", run(r, f, by, cites)),
        RoleSeg::Seam { a, b } => vec![
            text(format!("the seam {kind} of ")),
            cites.one(a),
            text(" and "),
            cites.one(b),
        ],
        RoleSeg::Crossing { edge, face, sense } => {
            let mut out = vec![text(meeting([sense])), cites.one(edge)];
            out.extend(entering(sense, cites));
            out.push(text(format!(" {} the body of ", sense_verb(sense))));
            out.push(cites.one(face));
            out
        }
        // A seam of this node in the run is said by its two faces, each
        // a citation of the run's own; a seam another node minted is
        // cited whole, as any other line is.
        RoleSeg::EdgeCrossing(run) => {
            let mut out = vec![text(meeting(run.iter().map(|l| &l.sense)))];
            for (i, l) in run.iter().enumerate() {
                if i > 0 {
                    out.push(text(if i + 1 == run.len() { " and " } else { ", " }));
                }
                match l.line.path.as_slice() {
                    [RoleSeg::Seam { a, b }] if l.line.node == f => {
                        out.push(text("the seam of "));
                        out.push(cites.one(a));
                        out.push(text(" and "));
                        out.push(cites.one(b));
                    }
                    _ => out.push(cites.one(&l.line)),
                }
                out.extend(entering(&l.sense, cites));
                out.push(text(format!(" {} the rest", sense_verb(&l.sense))));
            }
            out
        }
        RoleSeg::Merged(set) => {
            // A set on an edge is the edge a join made of its members.
            let what = if leaf.kind == EntityKind::Edge {
                "the joined edge of "
            } else {
                "the merged face of "
            };
            let mut items = vec![text(what)];
            items.extend(cites.list(set));
            items
        }
        RoleSeg::SplitBody => one(Sentence::from("the split's body".to_owned())),
        RoleSeg::SectionFace => one(Sentence::from("the split's section face".to_owned())),
        RoleSeg::SectionEdge { face } => {
            vec![text("the split's section edge across "), cites.one(face)]
        }
        RoleSeg::CrossingVertex { edge, sense } => {
            let mut out = vec![text("the split's crossing where "), cites.one(edge)];
            out.extend(entering(sense, cites));
            out.push(text(format!(" {} the half", sense_verb(sense))));
            out
        }
        RoleSeg::BlendFace(edge) => vec![text("the blend face over "), cites.one(edge)],
        RoleSeg::CornerFace(v) => vec![text("the corner face at "), cites.one(v)],
        RoleSeg::TrimEdge { edge, support } => vec![
            text("the trim edge on "),
            cites.one(support),
            text(" of the blend over "),
            cites.one(edge),
        ],
        RoleSeg::FootVertex { vertex, support } => vec![
            text("the blend foot on "),
            cites.one(support),
            text(" at "),
            cites.one(vertex),
        ],
        RoleSeg::EndArc { vertex, edge } => vec![
            text("the end arc at "),
            cites.one(vertex),
            text(" of the blend over "),
            cites.one(edge),
        ],
        RoleSeg::Mitre { vertex } => vec![text("the mitre at "), cites.one(vertex)],
        RoleSeg::ConventionalVertex(edge) => {
            vec![text("the conventional vertex of "), cites.one(edge)]
        }
        RoleSeg::TurnFoot { vertex } => vec![text("the turn foot at "), cites.one(vertex)],
        RoleSeg::BandSection { vertex } => vec![text("the band section at "), cites.one(vertex)],
        RoleSeg::HostFoot { vertex, edge } => vec![
            text("the host foot at "),
            cites.one(vertex),
            text(" of the blend over "),
            cites.one(edge),
        ],
        RoleSeg::BandFace(edges) => {
            let mut items = vec![text("the blend band over ")];
            items.extend(cites.list(edges));
            items
        }
        RoleSeg::BandTrim { edge, support } => vec![
            text(format!(
                "the {}-side trim edge of the blend band over ",
                match support {
                    RimSupport::Host => "host",
                    RimSupport::Mate => "mate",
                }
            )),
            cites.one(edge),
        ],
        RoleSeg::BandFoot(v) => vec![text("the blend band's foot at "), cites.one(v)],
        // A band's crossing and its slit each say their band: two
        // bands can cross, or slit, one edge. A crossing says its sense
        // too: one band can cross one edge twice.
        RoleSeg::BandCross { edge, band, sense } => {
            let mut items = vec![text(meeting([sense])), cites.one(edge)];
            items.extend(entering(sense, cites));
            items.push(text(format!(" {} the blend band over ", sense_verb(sense))));
            items.extend(cites.list(band));
            items
        }
        RoleSeg::BandSlit { edge, band } => {
            let mut items = vec![text("the slit along "), cites.one(edge)];
            items.push(text(" of the blend band over "));
            items.extend(cites.list(band));
            items
        }
        RoleSeg::Inner(of) => vec![text("the cavity twin of "), cites.one(of)],
        RoleSeg::Rim(of) => vec![text("the shell rim of "), cites.one(of)],
        RoleSeg::HoleRim { of, hole } => {
            vec![text(format!("the rim of hole {hole} in ")), cites.one(of)]
        }
        RoleSeg::RimStrip(edges) => {
            let mut items = vec![text("the part of the shell rim on ")];
            items.extend(cites.list(edges));
            items
        }
        RoleSeg::WallEnd(edges) => {
            let mut items = vec![text("the end of the shell wall on ")];
            items.extend(cites.list(edges));
            items
        }
        RoleSeg::RimCrossing {
            edge,
            hollow,
            enters,
        } => vec![
            text("the point where "),
            cites.one(edge),
            text(if *enters {
                " runs over the cavity at the cavity twin of "
            } else {
                " leaves the cavity at the cavity twin of "
            }),
            cites.one(hollow),
        ],
        // A carry or a qualifier is a role only inside a path no
        // operation mints: the walk looks through a lone carry, and a
        // qualifier never ends the head. Each still has words of its
        // own, so such a path reads apart from every other.
        RoleSeg::From { read, of } => {
            vec![cites.one(of), text(sentence!(" through ", by.read(*read)))]
        }
        RoleSeg::SplitFragment { parent } => vec![text("the split's part of "), cites.one(parent)],
        RoleSeg::OnToolVertex { of } => vec![text("the split's copy of "), cites.one(of)],
        RoleSeg::Member { of, at } => {
            vec![
                text(format!("member {}'s copy of ", member_values(at))),
                cites.one(of),
            ]
        }
        RoleSeg::BandCut(of) => vec![text("the surviving part of "), cites.one(of)],
        RoleSeg::OfPart(of) => vec![text("the copy of "), cites.one(of)],
        RoleSeg::Fragment(q) => {
            let (word, names) = match q {
                Qualifier::Borders(walls) => ("the part bordering ", walls),
                Qualifier::Keeps(edges) => ("the part along ", edges),
                Qualifier::Ends(ends) => ("the part between ", ends),
            };
            let mut items = vec![text(word)];
            items.extend(cites.list(names));
            items
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::names::role::NameRef;
    use crate::names::role::RunLine;
    use crate::node::StepId;

    const EXTRUDE: RecipeNodeId = RecipeNodeId::new(0, 1 << 16);
    const OTHER: RecipeNodeId = RecipeNodeId::new(0, 2 << 16);
    const OP: RecipeNodeId = RecipeNodeId::new(0, 3 << 16);

    fn name(kind: EntityKind, node: RecipeNodeId, path: Vec<RoleSeg>) -> StableName {
        StableName { kind, node, path }
    }

    fn leg(step: u64) -> ProfileEdgeRef {
        ProfileEdgeRef::Piece {
            step: StepId::new(0, step << 16),
            role: PieceRole::Leg,
            member: Vec::new(),
        }
    }

    fn cap(end: CapEnd) -> StableName {
        name(
            EntityKind::Face,
            EXTRUDE,
            vec![RoleSeg::Cap(end, crate::RegionRef::Section)],
        )
    }

    fn wall(step: u64) -> StableName {
        name(
            EntityKind::Face,
            EXTRUDE,
            vec![RoleSeg::Lateral(leg(step).into())],
        )
    }

    fn rim(step: u64) -> StableName {
        name(
            EntityKind::Edge,
            EXTRUDE,
            vec![RoleSeg::RimEdge(CapEnd::End, leg(step).into())],
        )
    }

    fn said(n: &StableName) -> String {
        leaf_role(n).to_string()
    }

    fn open(at: &[&[u16]]) -> Detail {
        Detail::Open(at.iter().map(|pos| pos.to_vec()).collect())
    }

    /// **A piece says its member only where it has one**: outside any
    /// block nothing more, and one a block's member drew its member's
    /// values first, a tuple for several.
    #[test]
    fn a_piece_says_its_member_only_where_it_has_one() {
        let said = |member: crate::names::MemberAt| {
            piece(
                &ProfileEdgeRef::Piece {
                    step: StepId::new(0, 1 << 16),
                    role: PieceRole::Leg,
                    member,
                },
                EXTRUDE,
                Speaker::TAG,
            )
            .to_string()
        };
        let bare = said(Vec::new());
        assert!(!bare.contains("member"), "no member said: {bare}");
        let (i, j) = (crate::VarId::new(1, 9), crate::VarId::new(1, 10));
        assert_eq!(said(vec![(i, 2)]), format!("member 2's {bare}"));
        assert_eq!(
            said(vec![(i, 2), (j, 0)]),
            format!("member (2, 0)'s {bare}")
        );
    }

    /// **A crossing says its sense, and a meeting no edge passes
    /// through is a touch**: an edge meeting a face from outside or from
    /// inside, two edges touching each other's body from outside, and
    /// one edge crossing where the other touches.
    #[test]
    fn a_touch_says_which_side_it_meets_from() {
        use crate::names::role::Sense;
        let crossing = |sense| {
            name(
                EntityKind::Vertex,
                OP,
                vec![RoleSeg::Crossing {
                    edge: NameRef::new(rim(1)),
                    face: NameRef::new(wall(2)),
                    sense,
                }],
            )
        };
        let edges = |a_sense, b_sense| {
            name(
                EntityKind::Vertex,
                OP,
                vec![RoleSeg::EdgeCrossing(vec![
                    RunLine {
                        line: NameRef::new(rim(1)),
                        sense: a_sense,
                    },
                    RunLine {
                        line: NameRef::new(rim(2)),
                        sense: b_sense,
                    },
                ])],
            )
        };
        for (sense, head, verb) in [
            (Sense::Enters, "the crossing where ", " enters the body of "),
            (Sense::Leaves, "the crossing where ", " leaves the body of "),
            (
                Sense::Outside,
                "the touch where ",
                " meets from outside the body of ",
            ),
            (
                Sense::Inside,
                "the touch where ",
                " meets from inside the body of ",
            ),
        ] {
            let s = said(&crossing(sense.clone()));
            assert!(s.starts_with(head) && s.contains(verb), "{sense:?}: {s}");
        }
        let touch = said(&edges(Sense::Outside, Sense::Outside));
        assert!(
            touch.starts_with("the touch where ")
                && touch.matches(" meets from outside the rest").count() == 2
                && touch.contains(" the rest and "),
            "{touch}"
        );
        let mixed = said(&edges(Sense::Enters, Sense::Inside));
        assert!(
            mixed.starts_with("the crossing where ")
                && mixed.contains(" enters the rest and ")
                && mixed.contains(" meets from inside the rest"),
            "{mixed}"
        );
        let through = said(&edges(
            Sense::Outside,
            Sense::Through {
                entering: vec![NameRef::new(wall(2))],
            },
        ));
        assert!(
            through.starts_with("the crossing where ")
                && through.contains(" meets from outside the rest and ")
                && through.contains(", entering along ")
                && through.contains(", crosses the rest"),
            "{through}"
        );
        let none = said(&crossing(Sense::Through {
            entering: Vec::new(),
        }));
        assert!(
            none.contains(", leaving along each of its things, crosses the body of "),
            "{none}"
        );
        assert_ne!(
            said(&crossing(Sense::Outside)),
            said(&crossing(Sense::Inside)),
            "the two touches read apart"
        );
    }

    /// By tag every carry says the read it came through, after the
    /// feature that made the leaf; which node holds the name is the
    /// enclosing sentence's to say.
    #[test]
    fn by_tag_each_carry_says_its_read_and_the_feature_is_said() {
        let carried = name(
            EntityKind::Face,
            OP,
            vec![RoleSeg::From {
                read: crate::VarId::new(1, 10 << 16),
                of: NameRef::new(name(
                    EntityKind::Face,
                    OTHER,
                    vec![RoleSeg::From {
                        read: crate::VarId::new(1, 77 << 16),
                        of: NameRef::new(cap(CapEnd::End)),
                    }],
                )),
            }],
        );
        assert_eq!(
            said(&carried),
            "the end cap of node 000000000001, through read 00000000000a at node \
             000000000003, through read 00000000004d at node 000000000002"
        );
        assert_eq!(role_leaf(&carried).node, EXTRUDE);
        assert_eq!(said(&cap(CapEnd::End)), "the end cap of node 000000000001");
        assert_eq!(
            carried.to_string(),
            said(&carried),
            "the name's own Display"
        );
    }

    /// By tag a carry says the read it came through and the node that
    /// carried it, and not what the node made of it: that is the
    /// document's to say. Two copies of one master carried in through
    /// two reads read apart.
    #[test]
    fn by_tag_a_carry_says_its_read() {
        let through = |read| {
            name(
                EntityKind::Face,
                OP,
                vec![RoleSeg::From {
                    read,
                    of: NameRef::new(cap(CapEnd::End)),
                }],
            )
        };
        let (one, two) = (
            through(crate::VarId::new(1, 10 << 16)),
            through(crate::VarId::new(1, 11 << 16)),
        );
        assert_eq!(
            said(&one),
            format!("the end cap of node 000000000001, through read 00000000000a at node {OP}")
        );
        assert_ne!(said(&one), said(&two));
    }

    /// The parts of one cut face differ in what they border, and a
    /// split's two parts in their side: each is said.
    #[test]
    fn the_parts_of_one_face_are_told_apart() {
        let part = |q| {
            name(
                EntityKind::Face,
                OP,
                vec![
                    RoleSeg::From {
                        read: crate::VarId::new(1, 10),
                        of: NameRef::new(cap(CapEnd::End)),
                    },
                    RoleSeg::Fragment(q),
                ],
            )
        };
        assert_eq!(
            said(&part(Qualifier::Borders(vec![wall(1)]))),
            "the part of (the end cap of node 000000000001, through read 000000000000 at node \
             000000000003) bordering the side wall over the profile step 000000000001 of node \
             000000000001"
        );
        let piece = name(
            EntityKind::Face,
            OP,
            vec![RoleSeg::SplitFragment {
                parent: NameRef::new(wall(1)),
            }],
        );
        // The half is the variable's, not the name's (N1, the scope).
        assert_eq!(
            said(&piece),
            "the split's part of the side wall over the profile step 000000000001 of node \
             000000000001"
        );
    }

    /// A blend face, a shell's cavity twin and a split's section edge
    /// are said over what they were made against, which keeps its own
    /// feature.
    #[test]
    fn blend_shell_and_split_faces_are_said_over_their_source() {
        let blend = |step| {
            name(
                EntityKind::Face,
                OP,
                vec![RoleSeg::BlendFace(NameRef::new(rim(step)))],
            )
        };
        assert_eq!(
            said(&blend(1)),
            "the blend face over the end rim edge over the profile step 000000000001 of node \
             000000000001 of node 000000000003"
        );
        assert_ne!(said(&blend(1)), said(&blend(2)));
        let twin = name(
            EntityKind::Face,
            OP,
            vec![RoleSeg::Inner(NameRef::new(cap(CapEnd::Start)))],
        );
        assert_eq!(
            said(&twin),
            "the cavity twin of the start cap of node 000000000001 of node 000000000003"
        );
    }

    /// The full form says every cited name in full; a lesser detail
    /// says a citation it does not open by its kind, and a list by the
    /// members it opens and how many more.
    #[test]
    fn the_detail_bounds_how_much_of_a_cited_name_is_said() {
        let seam = name(
            EntityKind::Edge,
            OTHER,
            vec![RoleSeg::Seam {
                a: NameRef::new(cap(CapEnd::End)),
                b: NameRef::new(wall(1)),
            }],
        );
        let blend = name(
            EntityKind::Face,
            OP,
            vec![RoleSeg::BlendFace(NameRef::new(seam))],
        );
        assert_eq!(
            said(&blend),
            "the blend face over the seam edge of the end cap of node 000000000001 and the side \
             wall over the profile step 000000000001 of node 000000000001 of node 000000000002 \
             of node 000000000003"
        );
        assert_eq!(
            words(&blend, Speaker::TAG.unread(), &open(&[&[0]])).to_string(),
            "the blend face over the seam edge of a face and a face of node 000000000002 of node \
             000000000003"
        );
        assert_eq!(
            words(&blend, Speaker::TAG.unread(), &open(&[])).to_string(),
            "the blend face over an edge of node 000000000003"
        );
        let merged = name(
            EntityKind::Face,
            OP,
            vec![RoleSeg::Merged(vec![wall(1), wall(2), wall(3)])],
        );
        assert_eq!(
            words(&merged, Speaker::TAG.unread(), &open(&[])).to_string(),
            "the merged face of 3 faces of node 000000000003"
        );
        assert!(
            words(&merged, Speaker::TAG.unread(), &open(&[&[0], &[1]]))
                .to_string()
                .contains(" and 1 more of node"),
            "two in full, then how many more"
        );
        // A set on an edge is the edge a join made of its members.
        let joined = name(
            EntityKind::Edge,
            OP,
            vec![RoleSeg::Merged(vec![rim(1), rim(2)])],
        );
        assert_eq!(
            words(&joined, Speaker::TAG.unread(), &open(&[])).to_string(),
            "the joined edge of 2 edges of node 000000000003"
        );
    }

    /// A derivation of any depth is said whole from an explicit stack.
    #[test]
    fn a_deep_derivation_is_said_whole() {
        let deep = (0..3).fold(cap(CapEnd::End), |n, i| {
            name(
                EntityKind::Face,
                OP,
                vec![RoleSeg::Member {
                    at: vec![(crate::VarId::new(9, 9), i)],
                    of: NameRef::new(n),
                }],
            )
        });
        assert_eq!(
            said(&deep),
            "member 2's copy of member 1's copy of member 0's copy of the end cap of node \
             000000000001"
        );
    }

    /// A name whose citations nest past every thread's stack is said in
    /// full on the smallest stack.
    #[test]
    fn a_citation_nested_past_every_stack_is_said_on_the_smallest_stack() {
        const DEEP: usize = 20_000;
        let said = test_utils::own_thread::on_the_smallest_stack(|| {
            let deep = (0..DEEP).fold(cap(CapEnd::End), |n, _| {
                name(EntityKind::Face, OP, vec![RoleSeg::Inner(NameRef::new(n))])
            });
            said(&deep)
        });
        assert_eq!(said.matches("the cavity twin of ").count(), DEEP);
    }

    /// A table naming `names`, each a face of its own.
    fn table(names: &[&StableName]) -> NameTable {
        let mut table = NameTable::new();
        for (i, name) in (1u64..).zip(names) {
            let face = crate::names::EntityRef {
                body: 0,
                key: crate::names::EntityKey::Face(topo::FaceKey::from(
                    slotmap::KeyData::from_ffi(i),
                )),
            };
            table.insert((*name).clone(), face).expect("each name once");
        }
        table
    }

    fn merged(members: Vec<StableName>) -> StableName {
        name(EntityKind::Face, OP, vec![RoleSeg::Merged(members)])
    }

    /// Each name of `names`, said at the detail a table of them all
    /// gives it.
    fn within(names: &[&StableName]) -> Vec<String> {
        let table = table(names);
        let details = table_details(&table);
        names
            .iter()
            .map(|n| words(n, Speaker::TAG.unread(), &details[*n]).to_string())
            .collect()
    }

    fn detail_in(names: &[&StableName], name: &StableName) -> Detail {
        table_details(&table(names))[name].clone()
    }

    /// The scoped detail opens a citation only where a rival needs it:
    /// a blend face beside a cap opens nothing, and beside a blend over
    /// another rim opens the one rim that tells them apart.
    #[test]
    fn the_unique_detail_opens_only_what_a_rival_needs() {
        let blend = |step| {
            name(
                EntityKind::Face,
                OP,
                vec![RoleSeg::BlendFace(NameRef::new(rim(step)))],
            )
        };
        let (one, two, top) = (blend(1), blend(2), cap(CapEnd::End));
        assert_eq!(
            detail_in(&[&one, &top], &one),
            open(&[]),
            "nothing alike, nothing opened"
        );
        assert_eq!(
            detail_in(&[&one, &two, &top], &one),
            open(&[&[0]]),
            "the rim the two blends differ by, and no more"
        );
    }

    /// **No two names of a table read alike as each is said**, including
    /// a name an earlier detail had told apart: `mixed` reads "2
    /// entities" beside `faces`' "2 faces", but opens to the same "the
    /// side wall … and 1 more" at the member the other rival needed
    /// opened.
    #[test]
    fn the_unique_detail_reads_apart_from_every_name_of_the_table() {
        let faces = merged(vec![wall(1), wall(2)]);
        let rival = merged(vec![wall(2), wall(3)]);
        let mixed = merged(vec![wall(1), rim(4)]);
        let names = [&faces, &rival, &mixed];
        assert_ne!(
            detail_in(&names, &faces),
            Detail::Full,
            "an opening tells all three apart"
        );
        let said = within(&names);
        assert!(
            said[0] != said[1] && said[0] != said[2] && said[1] != said[2],
            "said within the table, two names read alike: {said:#?}"
        );
        assert_eq!(
            words(&mixed, Speaker::TAG.unread(), &open(&[&[0]])).to_string(),
            words(&faces, Speaker::TAG.unread(), &open(&[&[0]])),
            "the premise: the opening the first rival asks for makes the second alike"
        );
    }

    /// **Each name is told apart as every other is said, at its own
    /// detail**: `x` and `w` each read apart from every rival at one
    /// shared detail, but `x` opens its second member and `w` its first,
    /// and both then say "the side wall over step 2 … and 1 more". Lists
    /// in canonical order, then out of it.
    #[test]
    fn two_names_at_their_own_details_never_read_alike() {
        for steps in [[[1, 2], [2, 5], [1, 6]], [[2, 1], [2, 3], [3, 4]]] {
            let [x, w, r] = steps.map(|s| merged(s.iter().map(|&k| wall(k)).collect()));
            let top = name(
                EntityKind::Face,
                OP,
                vec![RoleSeg::From {
                    read: crate::VarId::new(1, 10),
                    of: NameRef::new(cap(CapEnd::End)),
                }],
            );
            let said = within(&[&x, &w, &r, &top]);
            for (i, one) in said.iter().enumerate() {
                for other in &said[i + 1..] {
                    assert_ne!(one, other, "{steps:?}: two names read alike: {said:#?}");
                }
            }
        }
    }

    /// Two bands crossing, or slitting, one edge differ only in their
    /// band, and one band's two crossings of one edge only in their
    /// sense: each says it.
    #[test]
    fn a_band_crossing_and_slit_say_what_tells_them_apart() {
        let edge = || NameRef::new(rim(1));
        let crossing = |band: Vec<StableName>, sense| {
            name(
                EntityKind::Vertex,
                OP,
                vec![RoleSeg::BandCross {
                    edge: edge(),
                    band,
                    sense,
                }],
            )
        };
        let slit = |band: Vec<StableName>| {
            name(
                EntityKind::Edge,
                OP,
                vec![RoleSeg::BandSlit { edge: edge(), band }],
            )
        };
        let (near, far) = (vec![rim(1), rim(2)], vec![rim(1), rim(3)]);
        let into = said(&crossing(near.clone(), Sense::Enters));
        assert_ne!(into, said(&crossing(far.clone(), Sense::Enters)));
        assert_ne!(into, said(&crossing(near.clone(), Sense::Leaves)));
        assert_ne!(said(&slit(near)), said(&slit(far)));
    }

    /// A path no operation mints is said segment by segment, so two of
    /// them read apart wherever a segment differs, and a seam junction
    /// says each seam that meets there.
    #[test]
    fn a_composite_path_and_a_junction_say_every_segment() {
        let composite = |q| {
            name(
                EntityKind::Face,
                OP,
                vec![
                    RoleSeg::Fragment(q),
                    RoleSeg::Cap(CapEnd::End, crate::RegionRef::Section),
                ],
            )
        };
        let (first, second) = (
            composite(Qualifier::Borders(vec![wall(1)])),
            composite(Qualifier::Borders(vec![wall(2)])),
        );
        assert!(
            said(&first).starts_with("the composite role of the part bordering "),
            "{}",
            said(&first)
        );
        assert_ne!(said(&first), said(&second));
        let seam = |a: StableName, b: StableName| RoleSeg::Seam {
            a: NameRef::new(a),
            b: NameRef::new(b),
        };
        let junction = |step| {
            name(
                EntityKind::Vertex,
                OP,
                vec![
                    seam(cap(CapEnd::End), wall(1)),
                    seam(cap(CapEnd::End), wall(step)),
                ],
            )
        };
        assert!(
            said(&junction(2)).starts_with("the junction of the seam vertex of the end cap"),
            "{}",
            said(&junction(2))
        );
        assert_ne!(said(&junction(2)), said(&junction(3)));
    }
}
