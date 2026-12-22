//! **Bodies mated together in one space**, read as the one body the
//! product takes them in as (`crates/viewer/README.md`, *Bodies mated
//! together in one space enter another together, as one body placed
//! once*): who they are, the `⊔` that lists them, and where the world
//! holds a copy of it ([`Group::of`]).
//!
//! **Membership is read off the mates**: every placement in the space
//! whose mates read a body there stands with that body, and what stands
//! with either stands with both. Each is read as the drawn body it has
//! become ([`Doc`] order: the fillet of the elbow, not the elbow). A
//! `⊔` in the space that lists one of them is the group's own, and what
//! it lists is in the group whatever the mates say.
//!
//! What writes a group is the product's door
//! ([`crate::session::SessionOp::AddToProduct`]); this module writes
//! nothing.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::BTreeSet;

use pncad::document::{
    BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Speaker, Spell, VarDef,
    VarId, VarKind,
};

use crate::world::{Covers, RunStanding};

/// **One member of a group**: a body read whole, or the members of a
/// family no feature has taken alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The body or the family, or the piece of a copy the product reads.
    pub read: VarId,
    /// The family's members it is, by their index values, where a
    /// feature reads the others; `None` for the read whole.
    pub only: Option<Vec<Vec<i64>>>,
}

impl Member {
    /// The entries that list this member in a `⊔`: a family spliced in
    /// whole, or each member it is.
    pub fn entries(&self, doc: &Doc<ProfileProgram>) -> Vec<Spell<BodyRead<Formula>>> {
        match &self.only {
            None => vec![doc.spell(self.read, BodyRead::plain(Operand::Var(self.read)))],
            Some(members) => members
                .iter()
                .map(|at| {
                    Spell::One(BodyRead::indexed(
                        Operand::Var(self.read),
                        at.iter().map(|&value| Formula::count(value)).collect(),
                    ))
                })
                .collect(),
        }
    }
}

/// **Where the world holds a group already.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InWorld {
    /// Nowhere: one placement of it is to be written.
    Nowhere,
    /// These copies of its `⊔`, in document order.
    Copies(Vec<VarId>),
    /// Placements of one member alone, which are to copy the `⊔`.
    OfOneMember(Vec<RecipeNodeId>),
    /// Copies that each hold a part of it, which no one placement
    /// answers for.
    Apart(Vec<RecipeNodeId>),
    /// A placement of a body a member was made from: the world holds the
    /// member as it was.
    OfAnEarlierBody {
        /// The placement.
        copy: RecipeNodeId,
        /// The member.
        now: RecipeNodeId,
    },
}

/// **A group**, as the document holds it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The space the bodies stand in.
    pub space: VarId,
    /// The `⊔` that lists the group, where one does.
    pub list: Option<RecipeNodeId>,
    /// What it lists, in its order.
    pub listed: Vec<VarId>,
    /// The bodies it does not list yet, in document order.
    pub joining: Vec<Member>,
    /// Where the world holds it.
    pub in_world: InWorld,
}

impl Group {
    /// **The group the body `read` names is in**, `product` what the
    /// product slot reads: `None` for a body in the world, which enters
    /// nothing, and for one nothing is mated to and no placed `⊔` lists.
    /// A piece of a copy the product reads is a member as that piece.
    pub fn of(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        read: VarId,
        product: &[VarId],
    ) -> Option<Self> {
        let body = drawn_as(doc, read)?;
        let space = doc.space_of(body).filter(|&space| space != VarId::WORLD)?;
        let mated = mated_with(doc, standing, space, body);
        let lists: Vec<(RecipeNodeId, Vec<VarId>)> = lists_in(doc, space)
            .into_iter()
            .filter(|(_, listed)| {
                listed
                    .iter()
                    .any(|&var| drawn_as(doc, var).is_some_and(|var| mated.contains(&var)))
            })
            .collect();
        let placed: Vec<(usize, Vec<VarId>)> = lists
            .iter()
            .enumerate()
            .map(|(at, &(list, _))| (at, copies_in_world(doc, list)))
            .filter(|(_, copies)| !copies.is_empty())
            .collect();
        if mated.len() < 2 && placed.is_empty() {
            return None;
        }
        let chosen = placed.first().map_or(0, |&(at, _)| at);
        let (list, listed) = lists
            .get(chosen)
            .map_or((None, Vec::new()), |(list, listed)| {
                (Some(*list), listed.clone())
            });
        let held: BTreeSet<VarId> = listed
            .iter()
            .filter_map(|&var| drawn_as(doc, var))
            .collect();
        let joining: Vec<Member> = mated
            .iter()
            .filter(|var| !held.contains(var))
            .flat_map(|&var| members_of(doc, standing, var, product))
            .collect();
        let in_world = match &placed[..] {
            [] => {
                let of_each: Vec<Vec<RecipeNodeId>> = held
                    .iter()
                    .chain(mated.iter().filter(|var| !held.contains(var)))
                    .map(|&var| {
                        doc.placements_of_var(var)
                            .into_iter()
                            .filter(|&copy| doc.node_space(copy) == Some(VarId::WORLD))
                            .collect::<Vec<_>>()
                    })
                    .filter(|copies| !copies.is_empty())
                    .collect();
                match &of_each[..] {
                    [] => copy_of_an_earlier_body(doc, standing, space, &mated)
                        .unwrap_or(InWorld::Nowhere),
                    [copies] => InWorld::OfOneMember(copies.clone()),
                    several => InWorld::Apart(several.concat()),
                }
            }
            [(_, copies)] => InWorld::Copies(copies.clone()),
            several => InWorld::Apart(
                several
                    .iter()
                    .flat_map(|(_, copies)| copies)
                    .filter_map(|&copy| doc.operation_of(copy))
                    .collect(),
            ),
        };
        Some(Self {
            space,
            list,
            listed,
            joining,
            in_world,
        })
    }

    /// Every body of the group, those its `⊔` lists first.
    pub fn members(&self) -> impl Iterator<Item = VarId> + '_ {
        self.listed
            .iter()
            .copied()
            .chain(self.joining.iter().map(|member| member.read))
    }

    /// Whether the read `var` is one of its bodies.
    pub fn holds(&self, doc: &Doc<ProfileProgram>, var: VarId) -> bool {
        let body = drawn_as(doc, var);
        body.is_some() && self.members().any(|member| drawn_as(doc, member) == body)
    }

    /// Its bodies by name.
    pub fn said(&self, doc: &Doc<ProfileProgram>) -> String {
        let mut members: Vec<VarId> = self.members().collect();
        members.dedup();
        named(doc, &members)
    }
}

/// `bodies` by name, each once: "A, B and C".
pub fn named(doc: &Doc<ProfileProgram>, bodies: &[VarId]) -> String {
    let by = Speaker::of(doc);
    let said: Vec<String> = bodies
        .iter()
        .map(|&body| crate::tree::said(&pncad::document::sentence!(by.read(body))))
        .collect();
    match said.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => said.concat(),
    }
}

/// **The list a member the product holds is taken out of**: the `⊔`
/// outside the world that lists `body` and whose copy the product reads,
/// and that copy.
pub fn listed_in_product(doc: &Doc<ProfileProgram>, body: VarId) -> Option<(RecipeNodeId, VarId)> {
    let body = drawn_as(doc, body)?;
    let space = doc.space_of(body).filter(|&space| space != VarId::WORLD)?;
    let product = crate::world::product_reads(doc);
    lists_in(doc, space)
        .into_iter()
        .filter(|(_, listed)| {
            listed
                .iter()
                .any(|&member| drawn_as(doc, member) == Some(body))
        })
        .find_map(|(list, _)| {
            let copy = copies_in_world(doc, list)
                .into_iter()
                .find(|copy| product.contains(copy))?;
            Some((list, copy))
        })
}

/// **The body the picture draws for the read `var`**: the copy a pick
/// picks a piece of, what a source reads, else `var` itself.
pub fn drawn_as(doc: &Doc<ProfileProgram>, var: VarId) -> Option<VarId> {
    let mut at = var;
    let mut seen = BTreeSet::new();
    while seen.insert(at) {
        at = match doc.var(at)?.def() {
            VarDef::Pick(pick) => pick.placement,
            VarDef::Source(body) => body.read,
            _ => return Some(at),
        };
    }
    None
}

/// Every `⊔` in `space` but the product's own, and what it lists.
fn lists_in(doc: &Doc<ProfileProgram>, space: VarId) -> Vec<(RecipeNodeId, Vec<VarId>)> {
    let own = crate::world::products_own_list(doc);
    doc.ids()
        .into_iter()
        .filter(|&id| Some(id) != own)
        .filter_map(|id| match doc.node(id)? {
            Node::Assemble { members } => Some((
                id,
                members.rows().into_iter().map(|(_, r)| r.read).collect(),
            )),
            _ => None,
        })
        .filter(|&(id, _)| doc.node_space(id) == Some(space))
        .collect()
}

/// The world's copies of the `⊔` `list`, or of a `⊔` that lists it at
/// any depth, in document order.
fn copies_in_world(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<VarId> {
    let mut bodies = doc.outputs(list);
    let mut at = 0;
    while let Some(&body) = bodies.get(at) {
        at += 1;
        for id in doc.ids() {
            let Some(Node::Assemble { members }) = doc.node(id) else {
                continue;
            };
            if members.rows().iter().any(|(_, read)| read.read == body) {
                for out in doc.outputs(id) {
                    if !bodies.contains(&out) {
                        bodies.push(out);
                    }
                }
            }
        }
    }
    let copies: BTreeSet<RecipeNodeId> = bodies
        .into_iter()
        .flat_map(|body| doc.placements_of_var(body))
        .collect();
    copies
        .into_iter()
        .filter_map(|copy| crate::world::world_copy(doc, copy))
        .collect()
}

/// **`body` and every body in `space` mated to it**, at any remove, each
/// as the drawn body it has become, in document order.
fn mated_with(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    space: VarId,
    body: VarId,
) -> BTreeSet<VarId> {
    // Each placement in the space with what its mates read there.
    let mut together: Vec<BTreeSet<VarId>> = doc
        .placements()
        .into_iter()
        .filter(|&placement| doc.node_space(placement) == Some(space))
        .filter_map(|placement| {
            let mates = doc
                .node(placement)?
                .bundle()?
                .iter()
                .filter_map(|c| c.mate());
            let read: BTreeSet<VarId> = mates
                .flat_map(|mate| anchors(doc, mate.to.read))
                .filter(|&anchor| doc.space_of(anchor) == Some(space))
                .collect();
            if read.is_empty() {
                return None;
            }
            Some(
                read.into_iter()
                    .chain(doc.output(placement, 0))
                    .flat_map(|var| become_of(doc, standing, var))
                    .collect(),
            )
        })
        .collect();
    let mut group = become_of(doc, standing, body);
    while let Some(at) = together.iter().position(|set| !set.is_disjoint(&group)) {
        group.extend(together.swap_remove(at));
    }
    group.retain(|&var| is_a_body(doc, var));
    group
}

/// **What a mate's side stands on**: the bodies and datums `read` is
/// read off, down the poses and frames it is built from, to the first of
/// each.
fn anchors(doc: &Doc<ProfileProgram>, read: VarId) -> BTreeSet<VarId> {
    let mut found = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut next = doc.read_ports(read);
    while let Some((node, port)) = next.pop() {
        if !seen.insert((node, port)) {
            continue;
        }
        let read = doc.output(node, port).filter(|&var| is_a_body(doc, var));
        let datum = doc.node(node).is_some_and(Node::is_datum);
        let stands = read.or_else(|| {
            doc.outputs(node)
                .into_iter()
                .find(|&var| datum || is_a_body(doc, var))
        });
        match stands {
            Some(var) => {
                found.insert(var);
            }
            None => next.extend(doc.upstream(node).into_iter().map(|up| (up, 0))),
        }
    }
    found
}

/// **The drawn bodies `var` has become**: the results, at any depth, of
/// the features in its space that read it, itself where none does or
/// where one took only members of it. A feature with no value draws
/// nothing, so it takes nothing, as in the picture.
fn become_of(doc: &Doc<ProfileProgram>, standing: &RunStanding, var: VarId) -> BTreeSet<VarId> {
    let mut drawn = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut next = vec![var];
    while let Some(at) = next.pop() {
        if !seen.insert(at) {
            continue;
        }
        let takers = takers(doc, standing, at);
        if !takers.iter().any(|(_, only)| only.is_none()) {
            drawn.insert(at);
        }
        for (taker, _) in takers {
            next.extend(
                doc.outputs(taker)
                    .into_iter()
                    .filter(|&out| is_a_body(doc, out)),
            );
        }
    }
    drawn
}

/// The features in `var`'s space with a value that read it as a body,
/// each with the members it takes where it takes some alone: a pattern
/// among them, whose first member stands where the body does. A `⊔` and
/// any other placement leave the body the one it is.
fn takers(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
) -> Vec<(RecipeNodeId, Option<BTreeSet<u32>>)> {
    let Some((node, port)) = doc.defined_by(var) else {
        return Vec::new();
    };
    let split = matches!(doc.node(node), Some(Node::Split { .. }));
    let family = crate::world::members_of(doc, node).is_some();
    doc.ids()
        .into_iter()
        .filter(|&id| !standing.lacks(id) && doc.node_space(id) == doc.space_of(var))
        .filter(|&id| {
            doc.node(id)
                .is_some_and(|held| !held.makes_a_copy() && !matches!(held, Node::Assemble { .. }))
        })
        .flat_map(|id| {
            crate::world::takes(doc, id)
                .into_iter()
                .filter(|&(at, _)| at == node)
                .filter_map(move |(_, covers)| match covers {
                    covers if split => covers.covers(u32::from(port)).then_some((id, None)),
                    Covers::Only(members) if family => Some((id, Some(members))),
                    _ => Some((id, None)),
                })
        })
        // A pattern's family is the body it repeats and its copies.
        .chain(doc.placements_of_var(var).into_iter().filter_map(|id| {
            let repeats = doc.node_space(id) == doc.space_of(var)
                && !standing.lacks(id)
                && crate::world::members_of(doc, id).is_some();
            repeats.then_some((id, None))
        }))
        .collect()
}

/// The world's copy of a body one of `mated` was made from, where it
/// holds one.
fn copy_of_an_earlier_body(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    space: VarId,
    mated: &BTreeSet<VarId>,
) -> Option<InWorld> {
    doc.placements().into_iter().find_map(|copy| {
        if doc.node_space(copy) != Some(VarId::WORLD) {
            return None;
        }
        let was = doc.through_sources(doc.copied_read(copy)?).read;
        if doc.space_of(was) != Some(space) {
            return None;
        }
        let now = become_of(doc, standing, was)
            .into_iter()
            .find(|now| mated.contains(now))?;
        Some(InWorld::OfAnEarlierBody {
            copy,
            now: doc.operation_of(now)?,
        })
    })
}

/// The members the drawn body `var` is listed as: the pieces of it the
/// product reads, where it reads some; the members of a family no
/// feature took; else itself.
fn members_of(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
    product: &[VarId],
) -> Vec<Member> {
    let mut pieces: Vec<Member> = Vec::new();
    for &read in product {
        if doc.pick(doc.through_sources(read).read).is_some() && drawn_as(doc, read) == Some(var) {
            pieces.push(Member { read, only: None });
        }
    }
    if !pieces.is_empty() {
        return pieces;
    }
    let taken: BTreeSet<u32> = takers(doc, standing, var)
        .into_iter()
        .filter_map(|(_, only)| only)
        .flatten()
        .collect();
    let only = (!taken.is_empty())
        .then(|| crate::world::members_of(doc, doc.operation_of(var)?))
        .flatten()
        .map(|members| {
            members
                .into_iter()
                .zip(0u32..)
                .filter(|(_, at)| !taken.contains(at))
                .map(|(values, _)| values)
                .collect()
        });
    vec![Member { read: var, only }]
}

/// Whether `var` holds a body or a family of them.
fn is_a_body(doc: &Doc<ProfileProgram>, var: VarId) -> bool {
    doc.var(var)
        .is_some_and(|held| matches!(held.kind(), VarKind::Body | VarKind::Bodies))
}
