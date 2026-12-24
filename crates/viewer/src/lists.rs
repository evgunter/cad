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
//! door alike: a new kind of entry is a new arm there.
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
        let var = crate::world::read_var(doc, &read);
        let read = BodyRead::plain(read);
        match var {
            Some(var) => doc.spell(var, read),
            None => Spell::One(read),
        }
        .into()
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

/// The entries of a `⊔`'s `members` as the document holds them: a family
/// read whole is the one splice of it.
pub(crate) fn stored(members: &Bodies<BodyRead<VarId>>) -> Vec<Stored> {
    match members {
        Bodies::Family(read) => vec![Spell::All(read.clone())],
        Bodies::Spelled(entries) => entries.clone(),
    }
}

/// [`stored`], of members as they are written.
fn written(node: pncad::document::AuthoredNode) -> Vec<Written> {
    match node {
        Node::Assemble {
            members: Bodies::Family(read),
        } => vec![Spell::All(read)],
        Node::Assemble {
            members: Bodies::Spelled(entries),
        } => entries,
        _ => unreachable!("a `⊔` is authored as one"),
    }
}

/// **The entries of the `⊔` `list`**, in order; none for any other node.
pub fn entries(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<Entry> {
    let Some(node @ Node::Assemble { members }) = doc.node(list) else {
        return Vec::new();
    };
    stored(members)
        .into_iter()
        .zip(written(node.authored(doc)))
        .zip(written(node.written(doc)))
        .map(|((reads, kept), mut afresh)| {
            let read = afresh.read_mut();
            if let Operand::Var(var) = read.read {
                read.read = written_out(doc, var);
            }
            Entry {
                reads,
                written: Rewritten { kept, afresh },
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
    match entry {
        Spell::One(read) | Spell::All(read) => {
            crate::world::shown_by(doc, list, read.read, &read.at)
        }
    }
}

/// **The bodies an operation reads**, each whole or the members it names:
/// what it takes the place of, in every list that shows them.
#[derive(Debug, Clone, Default)]
pub struct Taken(Vec<ReadBody>);

impl Taken {
    /// What an operation reading `reads` takes. A read that does not say
    /// which body it is (a member out of the family's range) takes
    /// nothing.
    pub fn by<'r>(
        doc: &Doc<ProfileProgram>,
        reads: impl IntoIterator<Item = &'r BodyRead<Formula>>,
    ) -> Self {
        Self(
            reads
                .into_iter()
                .filter_map(|read| read_by(doc, read))
                .collect(),
        )
    }

    /// Whether it holds all that `shown` shows.
    pub fn holds(&self, doc: &Doc<ProfileProgram>, shown: &ReadBody) -> bool {
        let of_it: Vec<&ReadBody> = self
            .0
            .iter()
            .filter(|taken| taken.node == shown.node)
            .collect();
        if shown.piece.is_some() && of_it.iter().any(|taken| taken.piece == shown.piece) {
            return true;
        }
        let whole: Vec<&Covers> = of_it
            .iter()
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

    /// **Whether an operation reading these takes the place of `entry` in
    /// `list`**: it reads everything the entry shows. An entry it reads
    /// some of stays, since the rest would leave the list with it; so does
    /// a list's read of another member at each of the list's own.
    fn takes(&self, doc: &Doc<ProfileProgram>, list: RecipeNodeId, entry: &Stored) -> bool {
        let each = entry.read().is_indexed()
            && doc
                .node_reach(list)
                .chain()
                .is_none_or(|indices| !indices.is_empty());
        !each && shows(doc, list, entry).is_some_and(|shown| self.holds(doc, &shown))
    }

    /// Whether it holds every body of `node`.
    pub fn reads_whole(&self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
        let covers = Covers::all();
        self.holds(
            doc,
            &ReadBody {
                node,
                covers,
                piece: None,
            },
        )
    }

    /// The variables that `list`'s taken entries read ([`Self::takes`]).
    pub fn of_list(&self, doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<VarId> {
        let Some(Node::Assemble { members }) = doc.node(list) else {
            return Vec::new();
        };
        stored(members)
            .iter()
            .filter(|entry| self.takes(doc, list, entry))
            .map(|entry| entry.read().read)
            .collect()
    }

    /// Whether the product slot itself reads a body this holds, whatever
    /// a `⊔` it reads lists.
    pub fn is_the_product(&self, doc: &Doc<ProfileProgram>) -> bool {
        doc.product().is_some_and(|var| {
            let slot = doc.spell(var, BodyRead::plain(var));
            self.takes(doc, RecipeNodeId::WORLD, &slot)
        })
    }

    /// **`list` with `by` in the place of what is taken**: at the first
    /// entry taken, the others taken going with it, and every other entry
    /// as it was.
    pub fn replaced(
        &self,
        doc: &Doc<ProfileProgram>,
        list: RecipeNodeId,
        by: &[Written],
    ) -> Vec<Written> {
        let mut by = Some(by);
        entries(doc, list)
            .into_iter()
            .flat_map(|entry| {
                if self.takes(doc, list, &entry.reads) {
                    by.take().unwrap_or_default().to_vec()
                } else {
                    vec![entry.written.kept]
                }
            })
            .collect()
    }
}

/// What the one read `read` of an operation shows, its indices evaluated
/// in the document's own environment.
fn read_by(doc: &Doc<ProfileProgram>, read: &BodyRead<Formula>) -> Option<ReadBody> {
    let var = crate::world::read_var(doc, &read.read)?;
    let member = |node, values: Vec<i64>| {
        let members = crate::world::members_of(doc, node)?;
        let at = members.iter().position(|member| *member == values)?;
        Some(Covers::Only(BTreeSet::from([u32::try_from(at).ok()?])))
    };
    let shown = crate::world::shown_by(doc, RecipeNodeId::WORLD, var, &[])?;
    let covers = if read.is_indexed() {
        let values = read
            .at
            .iter()
            .map(|index| {
                let index = doc.resolve(index).ok()?;
                pncad::document::eval_count(&index, doc.nominal_env()).ok()
            })
            .collect::<Option<Vec<i64>>>()?;
        member(shown.node, values)?
    } else {
        // A source of a member is that member or nothing.
        let source = doc.through_sources(var);
        if source.is_indexed() {
            let values = source
                .at
                .iter()
                .map(|&index| doc.count_at(index, None))
                .collect::<Option<Vec<i64>>>()?;
            member(shown.node, values)?
        } else {
            shown.covers
        }
    };
    Some(ReadBody { covers, ..shown })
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
