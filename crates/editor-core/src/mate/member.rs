//! **The member vocabulary** — what a mate side resolves to, and the
//! static offset the resolution derives (A11's member rule).
//!
//! One walk answers both questions. It runs from the body a side's
//! selection reads down the reads to its name's head, through the
//! families whose member the name says and the unions whose operand it
//! says, and it yields the MEMBER (the identity the solve keys pairs
//! by) together with the CHAIN of families it passed.
//!
//! Structural throughout: no expression is evaluated in the walk, so
//! the member a side resolves to never depends on a slot value. The offset —
//! which is arithmetic, not admission — does evaluate, in the solve's
//! one environment at its scalar ([`super::solve::solve_document`]).

use crate::doc::Doc;
use crate::names::{RoleSeg, VerbatimEdge};
use crate::node::{Node, RecipeNodeId};

/// **The member a mate reference resolves to** (A11's member
/// vocabulary): a live `InstantiatePart`, `Place` or construction,
/// reached from the reference's operand through the nodes that carry a
/// body to it without renaming it — any number of `Union`s, each of
/// which the name qualifies `From`, keyed by the member's read — and
/// at each family the walk passes, the member of it the name says
/// (`Member { at, of }`, D10 `[repetition]`).
///
/// A member is its instance and the family members the walk passed on
/// the way down: two references to two members of one family stand on
/// two members, and two references through ONE family member spelled
/// two ways — read at a placement, and at a union above it naming that
/// member — are one member, and their mates fold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The instance this member stands on.
    pub instance: RecipeNodeId,
    /// **The family members the walk passed**, OUTERMOST first, each
    /// at the index values the name says. Empty for a reference read
    /// through no family.
    pub chain: Vec<Placing>,
}

/// One family member on a member's chain.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Placing {
    /// The family the operation `family` defines, at the index values
    /// the reference's name says.
    Member {
        /// The family's operation.
        family: RecipeNodeId,
        /// The member's index values.
        at: crate::names::MemberAt,
    },
}

impl Placing {
    /// The recipe node this placing is.
    #[must_use]
    pub fn node(&self) -> RecipeNodeId {
        match self {
            Self::Member { family, .. } => *family,
        }
    }
}

/// **The member key, written out.** Its order, every node compared by
/// id (which is document order: an id's mint ordinal leads it), is
/// stated rather than derived, so whatever orders members orders them
/// by recipe structure: `(instance, chain)`, the chain compared
/// lexicographically, outermost first.
impl Ord for Member {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        (self.instance, &self.chain).cmp(&(other.instance, &other.chain))
    }
}

impl PartialOrd for Member {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// What the member walk yields: the member, and the reference's name
/// as the member's instance names it, one `Member` qualifier off per
/// family on the member's chain.
#[derive(Debug, Clone)]
pub(super) struct Walk {
    pub(super) member: Member,
    /// The name inside every `Member` qualifier the walk took off,
    /// headed at the member's instance: a copy's SOURCE's name.
    placed: crate::names::StableName,
}

impl Walk {
    /// **The face of the part the reference names** — the name the walk
    /// reached at the member, without the mark of the instance that placed
    /// the part, so spelled as the part spells it, in the part's own
    /// coordinates; the name as it is where no instance marked it.
    ///
    /// `None` when that name is no face's.
    pub(super) fn part_face(&self) -> Option<crate::FaceName> {
        let name = match self.placed.copied() {
            Some((instance, _)) => crate::names::PlacedPart { instance }.unmarked(&self.placed)?,
            None => self.placed.clone(),
        };
        crate::FaceName::new(name).ok()
    }
}

/// **The walk from a reference's operand down to its name's head** —
/// the single traversal admission and the static offset share.
///
/// Structural only: no expression is evaluated here (the vocabulary
/// is decided on node kinds and name segments alone), so the member a
/// reference resolves to never depends on a slot value.
///
/// # Errors
///
/// The node the walk STOPPED at: the one that is neither a
/// pass-through it can continue through nor a live instance it can
/// stand a member on. That is the node a refusal names, and it is not
/// in general the reference's own head — a stranded operand stops the
/// walk before the head is ever reached.
pub(super) fn walk<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    at: RecipeNodeId,
    name: &crate::names::StableName,
) -> Result<Walk, RecipeNodeId> {
    let mut at = at;
    let mut name = name;
    let mut chain: Vec<Placing> = Vec::new();
    loop {
        // A family's member: the name must SAY which member, and the
        // walk continues at the same operation under the name inside
        // the qualifier, which is the member's own.
        if name.node == at
            && let Some(RoleSeg::Member { at: values, of }) = name.path.first()
        {
            // The qualifier keys every index the family is over, in
            // order: one that keys fewer names no member.
            let keys: Vec<crate::VarId> = values.iter().map(|&(index, _)| index).collect();
            if doc.node_reach(at).chain() != Some(keys.as_slice()) {
                return Err(at);
            }
            chain.push(Placing::Member {
                family: at,
                at: values.clone(),
            });
            name = of;
            continue;
        }
        // A placement's copy, an instance's or a `Place`'s: the member the
        // solve poses, whoever minted the name.
        if matches!(
            doc.node(at),
            Some(node) if node.makes_a_copy()
        ) {
            return Ok(Walk {
                member: Member {
                    instance: at,
                    chain,
                },
                placed: name.clone(),
            });
        }
        if at != name.node {
            // Not the head yet: no name-carrying edge
            // ([`crate::names::verbatim_edge`]) projects this body. A
            // split's intact pass-through or a mirror's image is a
            // different body, not this one placed. A drafted body, or
            // one that an operation continued, is a construction, read
            // below at its own identity. (A union is
            // the head of every name it carries, so the walk meets it
            // below, at the head.)
            match doc
                .node(at)
                .and_then(|node| crate::names::verbatim_edge(doc, node))
            {
                Some(
                    VerbatimEdge::Intact { .. }
                    | VerbatimEdge::Reflected { .. }
                    | VerbatimEdge::Copied { .. },
                )
                | None => {
                    return Err(at);
                }
                Some(VerbatimEdge::Drafted { .. } | VerbatimEdge::Continued { .. }) => {}
            }
        }
        match doc.node(at) {
            // A union's member: the name must SAY which member, and the
            // walk continues at that member under the name inside the
            // qualifier. A union moves nothing, so it is no placer: a
            // reference read here and one read at the member it names
            // stand on one member.
            Some(Node::Union { members, .. } | Node::Assemble { members, .. }) => {
                let [RoleSeg::From { read, of }] = name.path.as_slice() else {
                    return Err(at);
                };
                // A member that no entry lists is none of the union's. A
                // key is read as written; one that is not is taken to
                // list, and evaluation answers.
                let named: Option<Vec<u32>> = match of.path.first() {
                    Some(RoleSeg::Member { at, .. }) => Some(at.iter().map(|&(_, v)| v).collect()),
                    _ => None,
                };
                let lists = |entry: &crate::Spell<crate::VarId>| {
                    let value = |key: &[crate::KeyCount<crate::VarId>]| {
                        doc.key_fits(*read, key, true)
                            .then(|| crate::edit::written_key(doc, key))
                            .flatten()
                    };
                    named
                        .as_ref()
                        .is_none_or(|at| entry.lists(at, value) != Some(false))
                };
                if !(members.entries().iter())
                    .any(|entry| entry.read().read == *read && lists(entry))
                {
                    return Err(at);
                }
                name = of;
                at = doc.operation_of(*read).ok_or(at)?;
            }
            // A construction, the root of its own space (D10): at its
            // own identity, so a mate reads it as a body of the space
            // its copy joins.
            Some(node)
                if !matches!(
                    node,
                    Node::World | Node::Measure { .. } | Node::Assertion(_)
                ) =>
            {
                return Ok(Walk {
                    member: Member {
                        instance: at,
                        chain,
                    },
                    placed: name.clone(),
                });
            }
            _ => return Err(at),
        }
    }
}

/// **The member a mate side's head resolves to**, or `None` for a head
/// outside A11's member vocabulary. A side the document holds is read
/// to its head by [`head_of`]; an authoring door asks of the head it is
/// about to write.
///
/// This is the vocabulary's one home — the admission rule the solve
/// reads and any authoring door must gate on, so a door cannot admit
/// a reference the solve will refuse (or refuse one it would place).
///
/// The rule is a WALK, from the operation defining the selection's
/// body down its reads to the selected name's head, which must be a
/// live `InstantiatePart`, `Place` or construction. Between them it
/// admits any number of `Union`s, each of which must carry a `From`
/// qualifier keyed by one of its member reads, and at each family, the
/// `Member` qualifier naming which member ([`Member::chain`]).
///
/// Structural only — no expression is evaluated here, so the member
/// never depends on a slot value: admission reads the NAME.
///
/// Outside the vocabulary: a non-instance head; a union whose name
/// carries no `From` qualifier keyed by one of its member reads;
/// anything the walk meets that places no body of its own — a boolean,
/// a split, a head the walk never reaches at all; and a side that is no
/// live one-face selection ([`head_of`]).
///
/// [`crate::refactor::split`]'s interface-crossing collector is one of
/// those gates: a collector admitting a reference the member walk
/// does not admit would mint a record for a mate that never solved,
/// which is what AQ8 option (b) SKIP refuses (`ASSEMBLY.md`'s AQ8
/// clause).
///
/// The walk reads the name alone, so a head of any entity kind — a
/// face, an edge or a vertex read at its node ([`Headed`]) — takes the
/// one vocabulary.
pub fn member_of<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    head: &impl Headed,
) -> Option<Member> {
    walked(doc, head).map(|w| w.member)
}

/// [`walk`] from `head`: its name at its node, or, for a head reading
/// one member of a family (`xs[i]`), the family's name for that member's
/// entity ([`member_spelling`]). `None` where the walk refuses.
fn walked<P: crate::program::ProfilePayload>(doc: &Doc<P>, head: &impl Headed) -> Option<Walk> {
    let (at, name) = head.head();
    let spelled;
    let name = match head.member() {
        [] => name,
        member => {
            spelled = member_spelling(doc, at, member, name)?;
            &spelled
        }
    };
    walk(doc, at, name).ok()
}

/// **A reference the member walk starts from**: the node it is read at
/// and its name — a mate head ([`crate::node::SitedFace`]) or a
/// reference of any entity kind ([`crate::node::SitedRef`]) — and the
/// member of the node's family it reads, if any.
pub trait Headed {
    /// The node the name is read at, and the name.
    fn head(&self) -> (RecipeNodeId, &crate::names::StableName);
    /// The member of the family at the head's node it reads, by its
    /// index values (`xs[i]`); empty for the node's own body.
    fn member(&self) -> &[u32] {
        &[]
    }
}

impl Headed for crate::node::SitedFace {
    fn head(&self) -> (RecipeNodeId, &crate::names::StableName) {
        (self.at, &self.name)
    }
    fn member(&self) -> &[u32] {
        &self.member
    }
}

impl Headed for crate::node::SitedRef {
    fn head(&self) -> (RecipeNodeId, &crate::names::StableName) {
        (self.at, &self.name)
    }
}

impl<H: Headed> Headed for &H {
    fn head(&self) -> (RecipeNodeId, &crate::names::StableName) {
        (**self).head()
    }
    fn member(&self) -> &[u32] {
        (**self).member()
    }
}

/// **The member a side resolves to, and the side's name as that
/// member's instance names it** — [`member_of`]'s walk, with the name
/// it reached at the instance: inside one `Member` qualifier per family
/// the walk passed ([`Member::chain`]) and one `From` per union, so a
/// copy answers its SOURCE's name. That name is a row of the instance's
/// own product table.
///
/// `None` exactly where [`member_of`] answers `None`.
pub fn member_reading<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    head: &impl Headed,
) -> Option<(Member, crate::names::StableName)> {
    walked(doc, head).map(|w| (w.member, w.placed))
}

/// **The face of the part a side names** — the side walked to its member,
/// and the name the walk reached there as the part spells it, without the
/// mark of the instance that placed it.
///
/// `None` when the side is outside A11's member vocabulary
/// ([`member_of`] answers `None`), or when that name is no face's.
pub fn head_face<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    head: &crate::node::SitedFace,
) -> Option<crate::FaceName> {
    walked(doc, head)?.part_face()
}

/// **A name read in `body`, as the table of the variable it reads
/// spells it**: itself for a plain read; for one member of a family
/// (`xs[i]`, REFERENCES DM3), [`member_spelling`] at the index values
/// the read writes — counts written in the document, never evaluated
/// ([`crate::edit::written_member`]). `None` where an index is no
/// written count or the read is not at its family's rank.
pub(crate) fn spelled_whole<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    body: &crate::BodyRead<crate::VarId>,
    name: &crate::names::StableName,
) -> Option<crate::names::StableName> {
    spelled_in_member(doc, body, name, &[])
}

/// **[`spelled_whole`] for a read a member of another family makes**:
/// each index of `body` takes the count the document writes for it, or
/// its value in `at`, the member the reader is.
pub(crate) fn spelled_in_member<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    body: &crate::BodyRead<crate::VarId>,
    name: &crate::names::StableName,
    at: &[(crate::VarId, u32)],
) -> Option<crate::names::StableName> {
    if !body.is_indexed() {
        return Some(name.clone());
    }
    // A key that names no member spells none.
    if !doc.key_fits(body.read, &body.at, false) {
        return None;
    }
    let values: Vec<u32> = body
        .at
        .iter()
        .map(|key| match crate::edit::written_count(doc, key.count) {
            Some(count) => u32::try_from(count).ok(),
            None => at
                .iter()
                .find(|&&(held, _)| held == key.count)
                .map(|&(_, value)| value),
        })
        .collect::<Option<_>>()?;
    member_spelling(doc, doc.operation_of(body.read)?, &values, name)
}

/// **The family's name for an entity of one of its members**: the
/// member's own name `name` under the `Member` qualifier at the values
/// `member` of the indices the family `at` reaches, in order — how the
/// family's table, and every body built from the family, names the
/// entity. The one spelling of a member read as a name, which the
/// member walk reads; `None` where `member` is not one value per index
/// of the family.
pub(crate) fn member_spelling<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    at: RecipeNodeId,
    member: &[u32],
    name: &crate::names::StableName,
) -> Option<crate::names::StableName> {
    let chain = doc.node_reach(at).chain()?.to_vec();
    if chain.len() != member.len() {
        return None;
    }
    Some(crate::names::StableName {
        kind: name.kind,
        node: at,
        path: vec![RoleSeg::Member {
            at: chain.into_iter().zip(member.iter().copied()).collect(),
            of: crate::names::NameRef::new(name.clone()),
        }],
    })
}

/// **A mate side's head, read off its selection** (D10): the node whose
/// output the selection's body read is, and the one face name the
/// selection holds — where the member walk starts.
///
/// `None` when `side` is no live selection of one face name in a body
/// a live operation defines: the selection, or the body it is read
/// in, was deleted, or it holds a name of another kind. Each is the
/// mate's evaluation's refusal in its own words (the read's
/// `UnresolvedRead`, the selection's `SelectKind`).
///
/// A side reading one member of a family (`xs[i]`, REFERENCES DM3)
/// names the member's own face, and its head says so natively: the
/// family's operation, the index values the side's read writes, and
/// that own face ([`crate::node::SitedFace::in_member`]) — counts
/// written in the document, never evaluated (`edit::selection_body_fault`).
/// The walk reads it under the family's spelling ([`Headed::member`]);
/// it lowers back to the side's own read, `xs[i]` by the own name.
/// `None` where an index is no written count.
pub fn head_of<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    side: crate::VarId,
) -> Option<crate::node::SitedFace> {
    let select = doc.selection(side)?;
    let [name] = select.names.as_slice() else {
        return None;
    };
    let at = doc.operation_of(select.body.read)?;
    let name = crate::FaceName::new(name.clone()).ok()?;
    match select.body.is_indexed() {
        false => Some(crate::node::SitedFace::new(at, name)),
        true => {
            let member = crate::edit::written_member(doc, &select.body)?;
            Some(crate::node::SitedFace::in_member(at, member, name))
        }
    }
}

/// **A head's face as the table of the node it is read at spells it**:
/// its own name for a body's head; for a member's, [`member_spelling`] —
/// the family's name for that member's face, which a body built from
/// the family (an instance's copy) carries. A name, never a side to
/// author: a split's crossing records it. `None` where the member is
/// not one value per index of the family.
pub(crate) fn spelled_head<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    head: &crate::node::SitedFace,
) -> Option<crate::names::StableName> {
    match head.member.as_slice() {
        [] => Some((*head.name).clone()),
        member => member_spelling(doc, head.at, member, &head.name),
    }
}
