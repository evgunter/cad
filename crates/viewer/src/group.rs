//! **Bodies mated together in one space**, read as the one body the
//! product takes them in as (`crates/viewer/README.md`, *Bodies mated
//! together in one space enter another together, as one body placed
//! once*): who they are, the `⊔` that lists them, and where the world
//! holds a copy of it ([`Group::of`]).
//!
//! **Membership is read off the mates**: every placement in the space
//! whose mates read a body there stands with that body, and what stands
//! with either stands with both. A datum joins nobody, and neither does
//! a mate one side of which has nothing left outside the body of a
//! feature that took both. Each is read as the drawn body it has become
//! ([`Doc`] order: the fillet of the elbow, not the elbow), one body
//! for each mate: where a body became several, the one clicked, and no
//! question where other mates hold all of them together. A `⊔` in the
//! space that lists one of them is the group's own, and what
//! it lists is in the group whatever the mates say.
//!
//! **A group holds each body once, as the latest body it has become**:
//! an entry of the `⊔`, or of a `⊔` it lists, whose body a feature has
//! taken since is the same member, read as that feature's result, and so
//! is an entry that is another version of the body clicked
//! ([`Group::replaced`]).
//!
//! What writes a group is the product's door
//! ([`crate::session::SessionOp::AddToProduct`]); this module writes
//! nothing.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pncad::document::{
    BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell, VarDef, VarId,
    VarKind,
};

use pncad::prelude::{RoleSeg, StableName};

use crate::world::{Covers, MemberAt, ReadBody, RunStanding};

/// What the control that takes a body on its own out of the product says.
pub(crate) const TAKE_OUT_OF_THE_PRODUCT: &str = "Take out of the product";

/// **How much of a family an add is of.** For a body that is no family each
/// is that body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// Each member that nothing else shows ([`stand_elsewhere`]).
    Whole,
    /// The member at this place, and no other.
    Member(u32),
    /// The member at this place, which a group's list shows already: every
    /// member that the list shows stays as it is.
    Shown(u32),
    /// The family by itself, each member as it is.
    AsItIs,
    /// What the lists have of it: a body that the product lists already,
    /// on its way into the world.
    AsListed,
}

/// **One member of a group**: a body read whole, a family less the
/// members features have taken alone, or one member of a family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The body or the family, or the piece of a copy the product reads.
    pub read: VarId,
    /// How much of a family.
    pub of: OfFamily,
}

/// The members of a family that a [`Member`] is, by their index values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfFamily {
    /// Every one but these, since a feature reads each alone; none left out
    /// for a body read whole.
    AllBut(Vec<Vec<i64>>),
    /// This one.
    Only(Vec<i64>),
}

impl OfFamily {
    /// Whether the member at `key` is one of them.
    fn has(&self, key: &Vec<i64>) -> bool {
        match self {
            Self::AllBut(less) => !less.contains(key),
            Self::Only(only) => only == key,
        }
    }
}

impl Member {
    /// Member `at` of the family `read`, or the one body.
    fn just(doc: &Doc<ProfileProgram>, read: VarId, at: Option<u32>) -> Self {
        let key = at.and_then(|at| member_key(doc, read, at));
        let of = key.map_or_else(|| OfFamily::AllBut(Vec::new()), OfFamily::Only);
        Self { read, of }
    }

    /// What this member shows, beside no list.
    fn shows(&self, doc: &Doc<ProfileProgram>) -> Option<ReadBody> {
        let shown = crate::world::shown_by(doc, RecipeNodeId::WORLD, self.read, &[])?;
        let members = crate::world::members_of(doc, shown.node).unwrap_or_default();
        let out = (0u32..).zip(members);
        let out: BTreeSet<u32> = out
            .filter(|(_, key)| !self.of.has(key))
            .flat_map(|(at, _)| crate::lists::bodies_of_member(doc, shown.node, at))
            .collect();
        let covers = shown.covers.without(&out);
        Some(ReadBody { covers, ..shown })
    }

    /// The entry that lists this member in a `⊔`.
    pub fn entry(&self, doc: &Doc<ProfileProgram>) -> Spell<Formula> {
        let read = Operand::Var(self.read);
        match &self.of {
            OfFamily::AllBut(less) => {
                crate::lists::Rewritten::from(doc.spell(self.read, BodyRead::plain(read)))
                    .leaving_out(less)
                    .kept
            }
            OfFamily::Only(key) => Spell::One(crate::combine::member_read(read, key)),
        }
    }
}

/// **Where the world holds a group**, where one press answers for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InWorld {
    /// Nowhere: one placement of it is to be written.
    Nowhere,
    /// Copies of its `⊔`.
    Copies {
        /// The one the product reads, else the first.
        one: VarId,
        /// Every one, in document order.
        all: Vec<VarId>,
    },
    /// A placement of one member alone, which is to copy the `⊔`.
    OfOneMember(RecipeNodeId),
}

/// **Why no one press brings a group together.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoOnePress {
    /// A mate or the list reads a body that has become several, and the
    /// click is on none of them.
    Several(Several),
    /// Several placements of one member alone, none of them clicked.
    OfOneMemberTwice(Vec<RecipeNodeId>),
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

/// **A member the `⊔` lists as a body it no longer is.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replaced {
    /// The body its entry reads.
    pub was: VarId,
    /// What that body has become, in place of the entry: itself among
    /// them where the lists have some of it still.
    pub now: Vec<VarId>,
}

/// **A body that has become several**, none of which was clicked: which
/// one is meant is for the click to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Several {
    /// The body a mate or a list reads.
    pub was: VarId,
    /// The drawn bodies made from it.
    pub now: Vec<VarId>,
    /// Where a list asks, and no mate: the member that has several, of a
    /// family, and each of them, with its member where it is one of a family.
    pub listed: Option<Versions>,
}

/// **The versions of one body that a list has**, as [`Several`] names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// The member of the family listed; `None` for one body.
    pub member: Option<Vec<u32>>,
    /// Each version: a body, or the member of a family.
    pub now: Vec<(VarId, Vec<u32>)>,
}

impl Several {
    /// Whether the product, which shows `shows`, has one of the versions that a
    /// list asks of: then that is the one, and the body listed stands beside it.
    pub(crate) fn has_one(&self, shows: &Shows<'_>) -> bool {
        let doc = shows.doc;
        // By what it stands on, but not by the body listed.
        let is_there = |mut on: (VarId, u32)| {
            loop {
                if on.0 == self.was {
                    return false;
                }
                if shows.itself(on.0, on.1) {
                    return true;
                }
                match stands_on(doc, on) {
                    Some(of) => on = of,
                    None => return false,
                }
            }
        };
        let mut versions = self.listed.iter().flat_map(|listed| &listed.now);
        versions.any(|(var, key)| {
            let count = crate::lists::member_count(doc, *var).unwrap_or(1);
            let is_it = |&at: &u32| {
                key.is_empty() || member_key(doc, *var, at).is_some_and(|of| said_key(of) == *key)
            };
            (0..count).filter(is_it).any(|at| is_there((*var, at)))
        })
    }
}

/// **A `⊔` whose list is to be written**, and the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Rewrite {
    /// The `⊔`: the group's, or one it lists.
    pub list: RecipeNodeId,
    /// Its entries, each body once and as it is now.
    pub entries: Vec<Spell<Formula>>,
}

/// **A group**, as the document holds it now.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The space the bodies stand in.
    pub space: VarId,
    /// The `⊔` that lists the group, where one does.
    pub list: Option<RecipeNodeId>,
    /// The bodies it lists, those of a `⊔` it lists among them, in its
    /// order, each as the body it has become.
    pub listed: Vec<VarId>,
    /// Its entries that read a body another has replaced.
    pub replaced: Vec<Replaced>,
    /// Those bodies, and each step on the way from one to what is listed for
    /// it: a pattern of it, of which there are shells.
    passed: BTreeSet<VarId>,
    /// What it shows once the press is made, member by member, by their place;
    /// of one body, 0.
    shown: BTreeSet<(VarId, u32)>,
    /// What its `⊔` shows before the press, in the same way.
    before: BTreeSet<(VarId, u32)>,
    /// The lists that hold them, as they are to be written.
    pub rewrites: Vec<Rewrite>,
    /// The bodies it does not list yet, in document order.
    pub joining: Vec<Member>,
    /// The members of the family asked for that a list of it has an entry
    /// of, and does not show.
    pub brings: Option<Brings>,
    /// Whether an add of one body reads it: each entry stays as the product shows
    /// it, but for what the body was made of.
    as_shown: bool,
    /// What gave way to that one body, member by member. A group that stands
    /// elsewhere may show the same still.
    gone: BTreeSet<(VarId, u32)>,
    /// The product's copies of other groups that are left with nothing.
    emptied: Vec<VarId>,
    /// Where the world holds it.
    pub in_world: InWorld,
}

/// **The members of a family that an add puts in the list of a group that
/// has an entry of the family.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brings {
    /// The family, as it is drawn.
    pub family: VarId,
    /// The `⊔`.
    pub list: RecipeNodeId,
    /// The members, by their place.
    pub members: BTreeSet<u32>,
}

impl Group {
    /// **The group the body `read` names is in**, `asked` how much of it is
    /// asked for where it is a family, and `product` what the
    /// product slot reads: `None` for a body in the world, which enters
    /// nothing, and for one nothing is mated to and no placed `⊔` lists.
    /// A `⊔` that shows one member of a family and nothing else is that member,
    /// placed ([`the_one_member`]), and no group.
    /// A piece of a copy the product reads is a member as that piece.
    /// `at` is the placement clicked, where the click was on a copy.
    ///
    /// # Errors
    ///
    /// [`NoOnePress`]: the steps are a person's to choose.
    pub fn of(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        (read, asked): (VarId, Asked),
        product: &[VarId],
        at: Option<RecipeNodeId>,
    ) -> Result<Option<Self>, NoOnePress> {
        let group = Self::of_beside(doc, standing, (read, asked), product, at, true)?;
        // A pattern's copy may come with it that stands on the member asked for:
        // that is the member, and nothing stands beside it.
        let twice = |group: &Self| {
            let (Asked::Member(at), Some(var)) = (asked, drawn_as(doc, read)) else {
                return false;
            };
            stand_in_for(doc, var).into_iter().any(|(copies, on)| {
                let mut on = on.into_iter().filter(|&(_, of)| of == at);
                on.any(|(copy, _)| group.shown.contains(&(copies, copy)))
            })
        };
        if group
            .as_ref()
            .is_some_and(|group| !group.as_shown && twice(group))
        {
            return Self::of_beside(doc, standing, (read, asked), product, at, false);
        }
        Ok(group)
    }

    /// [`Self::of`], the member asked for `beside` what a feature made of it, or
    /// as that.
    fn of_beside(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        (read, asked): (VarId, Asked),
        product: &[VarId],
        at: Option<RecipeNodeId>,
        beside: bool,
    ) -> Result<Option<Self>, NoOnePress> {
        let Some(body) = drawn_as(doc, read) else {
            return Ok(None);
        };
        let Some(space) = doc.space_of(body).filter(|&space| space != VarId::WORLD) else {
            return Ok(None);
        };
        let every = lists_in(doc, space);
        let mut mated =
            mated_with(doc, standing, space, body, &every).map_err(NoOnePress::Several)?;
        // A list that has the body itself answers for it, whatever it has become.
        let has = |list: RecipeNodeId| {
            let mut listed = bodies_listed(doc, list).into_iter();
            listed.any(|var| drawn_as(doc, var) == Some(body))
        };
        let meets = |list: RecipeNodeId| {
            let mut listed = bodies_listed(doc, list).into_iter();
            listed.any(|var| !become_of(doc, standing, var).is_disjoint(&mated))
        };
        let pressed = match asked {
            Asked::Member(at) | Asked::Shown(at) => Some(at),
            Asked::Whole | Asked::AsItIs | Asked::AsListed => None,
        };
        let lists: Vec<RecipeNodeId> = every
            .into_iter()
            .filter(|&list| meets(list) || has(list) || shows_a_rival(doc, list, (body, pressed)))
            .filter(|&list| {
                mated.len() > 1
                    || asked == Asked::AsListed
                    || the_one_member(doc, list, body).is_none()
            })
            .collect();
        // One member that no list has comes as it is, with what is mated to the
        // family, and not to what was made of it.
        if lists.is_empty() && matches!(asked, Asked::Member(_)) && !mated.contains(&body) {
            mated = mated_as_listed(doc, standing, space, &BTreeSet::from([body]));
        }
        let holds = |copy: &VarId| {
            let mut held = product.iter();
            held.any(|&held| crate::world::same_body(doc, held, *copy))
        };
        let mut placed: Vec<(RecipeNodeId, Vec<VarId>)> = outermost(
            doc,
            lists
                .iter()
                .copied()
                .filter(|&list| !copies_in_world(doc, list).is_empty())
                .collect(),
        )
        .into_iter()
        .map(|list| (list, copies_in_world(doc, list)))
        .collect();
        // Nothing holds the lists of one body together: the one that the
        // product has answers for it.
        if mated.len() < 2
            && let Some(at) = (placed.iter()).position(|(_, copies)| copies.iter().any(holds))
        {
            placed = vec![placed.swap_remove(at)];
        }
        let shows = Shows::by_the_product(doc, standing, &crate::lists::of_the_product(doc));
        // One body that is asked for goes where what it was made of is, in
        // whichever group the product shows that.
        let one = match asked {
            Asked::Member(at) => Some(Some(at)),
            Asked::Shown(_) => Some(None),
            // The one body of a feature is of the member that it was made of; and
            // one that is there moves nothing.
            Asked::Whole | Asked::AsListed if of_a_listed_family(&shows, body) => {
                Some((!shows.itself(body, 0)).then_some(0))
            }
            Asked::Whole | Asked::AsItIs | Asked::AsListed => None,
        };
        let one = one.filter(|_| beside);
        let goes = one.flatten().map(|at| gives_way_to(&shows, (body, at)));
        let goes = goes.unwrap_or_default();
        let groups = shows.lists.iter().map(|&(list, _)| list);
        let groups = groups
            .filter(|&list| list != RecipeNodeId::WORLD && doc.node_space(list) == Some(space));
        // A list of a group's list is read with that.
        let groups = outermost(doc, groups.collect());
        let home = groups.iter().find(|&&list| shows_any_of(doc, list, &goes));
        if let Some(&home) = home {
            placed = vec![(home, copies_in_world(doc, home))];
        }
        if mated.len() < 2 && placed.is_empty() {
            return Ok(None);
        }
        let list = placed
            .first()
            .map(|&(list, _)| list)
            .or_else(|| outermost(doc, lists).first().copied());
        let in_product = list.is_some_and(|list| copies_in_world(doc, list).iter().any(holds));
        let as_shown = one.is_some() && in_product;
        let mut now = AsNow {
            keeps: keeps_of(body, asked).filter(|_| beside),
            pressed,
            ..AsNow::default()
        };
        let mut comes = Vec::new();
        let mut emptied = Vec::new();
        let mut gone = BTreeSet::new();
        let has_it = match list {
            Some(list) if as_shown => {
                let mut under = AsNow::default();
                under.read_as_shown(doc, list, &BTreeSet::new(), &mut Vec::new());
                let mut lists = under.lists.iter();
                let has_it = lists.find_map(|&list| listed_by_list(doc, list, body));
                // Each group that stands elsewhere has bodies of its own, and one of
                // them gives way once. What went, what is read, and the groups that
                // are left with nothing.
                let others = || groups.iter().filter(|other| !under.lists.contains(other));
                let give_way = |comes: &mut Vec<(VarId, Option<u32>)>| {
                    let mut now = AsNow::default();
                    now.came.extend(one.flatten().map(|_| body));
                    now.read_as_shown(doc, list, &goes, comes);
                    let mut taken = vec![(list, std::mem::take(&mut now.gone))];
                    let mut emptied = Vec::new();
                    for &other in others() {
                        let mut goes = goes.clone();
                        for (list, gone) in &taken {
                            if !stand_together(doc, *list, other, &holds) {
                                goes.retain(|&of| !gone.iter().any(|&gone| is_of(doc, of, gone)));
                            }
                        }
                        let holds_any = now.read_as_shown(doc, other, &goes, &mut Vec::new());
                        taken.push((other, std::mem::take(&mut now.gone)));
                        if !holds_any {
                            let copies = copies_in_world(doc, other).into_iter();
                            emptied.extend(copies.filter(|copy| holds(copy)));
                        }
                    }
                    let gone: BTreeSet<(VarId, u32)> =
                        taken.into_iter().flat_map(|(_, gone)| gone).collect();
                    (gone, now, emptied)
                };
                if let Some(at) = one.flatten() {
                    let (gone, ..) = give_way(&mut Vec::new());
                    if has_it.is_none() {
                        comes.push(as_member(doc, (body, at)));
                    }
                    let halves = other_halves(&shows, (body, at), &gone).into_iter();
                    comes.extend(halves.map(|half| as_member(doc, half)));
                }
                (gone, now, emptied) = give_way(&mut comes);
                has_it
            }
            Some(list) => {
                now.read(doc, standing, list, body)
                    .map_err(NoOnePress::Several)?;
                let listed = |now: &AsNow| {
                    let mut lists = now.lists.iter();
                    lists.find_map(|&list| listed_by_list(doc, list, body))
                };
                let has_it = listed(&now);
                if let Asked::Member(at) = asked
                    && has_it.is_none()
                {
                    now.lists_with_the_rest(doc, (body, at));
                    // What is asked for joins, where a feature has made something
                    // of it too.
                    if beside && !now.holds(body) {
                        mated.insert(body);
                    }
                }
                has_it
            }
            None => None,
        };
        let brings = has_it.as_ref().and_then(|listed| {
            let members = listed.absent(&shows, asked);
            (!members.is_empty()).then_some(Brings {
                family: body,
                list: listed.list,
                members,
            })
        });
        // Of the bodies that a list had, and not of a step on the way from one.
        let mut had: BTreeSet<VarId> = BTreeSet::new();
        let mut before: BTreeSet<(VarId, u32)> = BTreeSet::new();
        for &list in &now.lists {
            for entry in crate::lists::entries(doc, list) {
                let Some(var) = drawn_as(doc, entry.var()) else {
                    continue;
                };
                had.insert(var);
                let nested = doc.operation_of(var).and_then(|at| doc.node(at));
                if !matches!(nested, Some(Node::Assemble { .. })) {
                    before.extend(shown_of(doc, var, entry.shown(doc, list).as_ref()));
                }
            }
        }
        let passed = now.replaced.iter().map(|replaced| replaced.was).collect();
        now.replaced.retain(|replaced| had.contains(&replaced.was));
        for replaced in &mut now.replaced {
            let was = replaced.was;
            if now.held.contains(&was) && !replaced.now.contains(&was) {
                replaced.now.push(was);
                replaced.now.sort();
            }
        }
        // Where each body stays as the list has it, nothing joins that was made of
        // one, or stands on that alone.
        let stays = (as_shown || matches!(asked, Asked::Shown(_))).then(|| {
            let mut held = now.held.clone();
            held.insert(body);
            mated_as_listed(doc, standing, space, &held)
        });
        let joining: Vec<Member> = mated
            .iter()
            .filter(|&&var| !now.holds(var) && !(var == body && (has_it.is_some() || as_shown)))
            .filter(|&var| stays.as_ref().is_none_or(|stays| stays.contains(var)))
            .flat_map(|&var| match asked {
                Asked::Member(_) | Asked::Shown(_) if var == body => {
                    one_asked(doc, standing, var, asked)
                }
                _ => members_of(doc, standing, var, product),
            })
            .chain(
                comes
                    .into_iter()
                    .map(|(read, at)| Member::just(doc, read, at)),
            )
            .collect();
        let in_world = match &placed[..] {
            [] => {
                let bodies: BTreeSet<VarId> = now
                    .listed
                    .iter()
                    .filter_map(|&var| drawn_as(doc, var))
                    .chain(mated.iter().copied())
                    .collect();
                let of_each: Vec<Vec<RecipeNodeId>> = bodies
                    .into_iter()
                    .map(|var| {
                        // A pattern of a family is no placement to copy a `⊔`.
                        let repeats = |copy: &VarId| {
                            crate::lists::is_a_family(doc, var)
                                && crate::lists::is_a_family(doc, *copy)
                        };
                        crate::world::world_copies_of_read(doc, &Operand::Var(var))
                            .into_iter()
                            .filter(|copy| !repeats(copy))
                            .filter_map(|copy| doc.operation_of(copy))
                            .collect::<Vec<_>>()
                    })
                    .filter(|copies| !copies.is_empty())
                    .collect();
                match &of_each[..] {
                    [] => match copy_of_an_earlier_body(doc, standing, space, &mated) {
                        Some((copy, now)) => {
                            return Err(NoOnePress::OfAnEarlierBody { copy, now });
                        }
                        None => InWorld::Nowhere,
                    },
                    [copies] => match (&copies[..], at.filter(|at| copies.contains(at))) {
                        (&[one], _) | (_, Some(one)) => InWorld::OfOneMember(one),
                        _ => return Err(NoOnePress::OfOneMemberTwice(copies.clone())),
                    },
                    several => return Err(apart(several.concat())),
                }
            }
            [(_, copies)] => match copies.iter().find(|&copy| holds(copy)) {
                Some(&one) => InWorld::Copies {
                    one,
                    all: copies.clone(),
                },
                None => copies
                    .first()
                    .map_or(InWorld::Nowhere, |&one| InWorld::Copies {
                        one,
                        all: copies.clone(),
                    }),
            },
            several => {
                return Err(apart(
                    several
                        .iter()
                        .flat_map(|(_, copies)| copies)
                        .filter_map(|&copy| doc.operation_of(copy))
                        .collect(),
                ));
            }
        };
        let mut shown = now.shown;
        shown.extend(shown_by_members(doc, &joining));
        if let Some(brings) = &brings {
            shown.extend(brings.members.iter().map(|&at| (brings.family, at)));
        }
        Ok(Some(Self {
            space,
            list,
            shown,
            before,
            listed: now.listed,
            replaced: now.replaced,
            passed,
            rewrites: now.rewrites,
            joining,
            brings,
            as_shown,
            gone,
            emptied,
            in_world,
        }))
    }

    /// **The family `body`, in its own space and mated to nothing, as a
    /// group of one**, or as much of it as is `asked` for, which no `⊔`
    /// lists yet. `None` for a body in the world.
    pub fn of_one(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        body: VarId,
        asked: Asked,
    ) -> Option<Self> {
        let joining = one_asked(doc, standing, body, asked);
        Some(Self {
            shown: shown_by_members(doc, &joining).collect(),
            before: BTreeSet::new(),
            space: doc.space_of(body).filter(|&space| space != VarId::WORLD)?,
            list: None,
            listed: Vec::new(),
            replaced: Vec::new(),
            passed: BTreeSet::new(),
            rewrites: Vec::new(),
            joining,
            brings: None,
            as_shown: false,
            gone: BTreeSet::new(),
            emptied: Vec::new(),
            in_world: InWorld::Nowhere,
        })
    }

    /// **What a press brings, member by member**: all that the group shows after
    /// it, but what its `⊔` shows before, where that is `there`.
    pub(crate) fn comes(&self, there: bool) -> BTreeSet<(VarId, u32)> {
        let before = |shown: &&(VarId, u32)| there && self.before.contains(shown);
        self.shown
            .iter()
            .filter(|at| !before(at))
            .copied()
            .collect()
    }

    /// What of the body `was` a press takes out of the lists, by their words,
    /// and whether they keep some of it; `None` where all of it stays.
    pub(crate) fn goes(&self, doc: &Doc<ProfileProgram>, was: VarId) -> Option<(String, bool)> {
        let of = |set: &BTreeSet<(VarId, u32)>| -> BTreeSet<(VarId, u32)> {
            set.iter().filter(|(var, _)| *var == was).copied().collect()
        };
        let (had, has) = (of(&self.before), of(&self.shown));
        let mut gone: BTreeSet<(VarId, u32)> = had.difference(&has).copied().collect();
        gone.extend(of(&self.gone));
        if gone.is_empty() {
            None
        } else if has.is_empty() {
            Some((named(doc, &[was]), false))
        } else {
            let each = gone.iter().map(|&(var, at)| {
                let name = member_named_at(doc, var, at);
                let name = name.unwrap_or_else(|| named(doc, &[var]));
                // Another group has it still.
                if has.contains(&(var, at)) {
                    format!("{name} in one group")
                } else {
                    name
                }
            });
            Some((joined(&each.collect::<Vec<_>>()), true))
        }
    }

    /// Whether it shows member `at` of `var` after the press, or any of it.
    pub(crate) fn shows_after(
        &self,
        doc: &Doc<ProfileProgram>,
        var: VarId,
        at: Option<u32>,
    ) -> bool {
        let drawn = drawn_as(doc, var);
        let mut shown = self.shown.iter();
        shown.any(|&(var, of)| Some(var) == drawn && at.is_none_or(|at| at == of))
    }

    /// The group, as it is after a list of it took back what this press
    /// [`Self::brings`], of a press on `was`.
    pub(crate) fn pressed_on(self, was: &Self) -> Self {
        let before = was.before.clone();
        Self { before, ..self }
    }

    /// Every body of the group, those its `⊔` lists first.
    pub fn members(&self) -> impl Iterator<Item = VarId> + '_ {
        self.listed
            .iter()
            .copied()
            .chain(self.joining.iter().map(|member| member.read))
    }

    /// Whether the read `var` is one of its bodies, or one an entry of it
    /// reads and another has replaced.
    pub fn holds(&self, doc: &Doc<ProfileProgram>, var: VarId) -> bool {
        let body = drawn_as(doc, var);
        let was = self.replaced.iter().map(|replaced| replaced.was);
        if self.emptied.contains(&var) {
            return true;
        }
        body.is_some()
            && self
                .members()
                .chain(was)
                .any(|member| drawn_as(doc, member) == body)
    }

    /// Whether a list of it has the body `var`, as itself or as what was made
    /// of it, from it or from what it was made of.
    pub(crate) fn has_listed(&self, doc: &Doc<ProfileProgram>, var: VarId) -> bool {
        let mut listed = self.listed.iter().chain(&self.passed).copied();
        let body = drawn_as(doc, var);
        body.is_some() && listed.any(|listed| drawn_as(doc, listed) == body)
    }

    /// Whether a press on the body `read` would have something stand twice in the
    /// product that lists `product`, with what the entries show that the press
    /// leaves, which are neither the group's copy nor of a body that the group
    /// takes in: a body, or a member of `read` in what was made of it.
    pub(crate) fn doubles(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        (product, read): (&[crate::lists::Entry], VarId),
    ) -> bool {
        let stays = |entry: &&crate::lists::Entry| {
            let copy = matches!(&self.in_world, InWorld::Copies { one, .. } if *one == entry.var());
            !copy && !self.holds(doc, entry.var())
        };
        let others: Vec<crate::lists::Entry> = product.iter().filter(stays).cloned().collect();
        let others = Shows::by_the_product(doc, standing, &others);
        let mut shown = self.shown.iter();
        if shown.any(|&(var, at)| others.stands(var, at)) {
            return true;
        }
        let has = Shows::by_members(doc, standing, &self.shown).of(read);
        let others = others.of(read);
        has.keys().any(|at| others.contains_key(at))
    }

    /// Whether the `⊔` `list` is as an add of `asked` of `body` is to leave it, once
    /// this group is written in it: with the one body asked for, where the others
    /// stay as they are; else with each body once ([`lists_each_body_once`]).
    pub(crate) fn is_listed(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        list: RecipeNodeId,
        (body, asked): (VarId, Asked),
    ) -> bool {
        match asked {
            Asked::Member(at) if self.as_shown => {
                shows_any_of(doc, list, &BTreeSet::from([(body, at)]))
            }
            _ => self.as_shown || lists_each_body_once(doc, standing, list, (body, asked)),
        }
    }

    /// Whether its `⊔` holds every body of it, as it is now.
    pub fn is_written(&self) -> bool {
        self.list.is_some()
            && self.joining.is_empty()
            && self.rewrites.is_empty()
            && self.brings.is_none()
    }

    /// **The bodies a press puts into the world**, where none of them
    /// stands yet: every one where the world holds the group nowhere, all
    /// but the one whose copy it re-points, or those the copies gain,
    /// what a member has become among them.
    pub fn entering(&self, doc: &Doc<ProfileProgram>) -> Vec<VarId> {
        match &self.in_world {
            InWorld::Nowhere => self.bodies_of(doc, &self.comes(false)),
            InWorld::OfOneMember(at) => {
                let there = doc.copied_read(*at).and_then(|read| drawn_as(doc, read));
                let mut every = self.bodies_of(doc, &self.comes(false));
                every.retain(|&member| drawn_as(doc, member) != there);
                every
            }
            InWorld::Copies { .. } => self.bodies_of(doc, &self.comes(true)),
        }
    }

    /// The bodies of the group that `some` has a member of, in its order.
    pub(crate) fn bodies_of(
        &self,
        doc: &Doc<ProfileProgram>,
        some: &BTreeSet<(VarId, u32)>,
    ) -> Vec<VarId> {
        let mut bodies = self.every();
        bodies.retain(|&body| {
            let drawn = drawn_as(doc, body);
            some.iter().any(|&(var, _)| Some(var) == drawn)
        });
        bodies
    }

    /// Which placements a press changes, by name: the one it re-points
    /// onto the group's `⊔` (" in place of the copy of Plate"), or, where
    /// the world holds the group more than once, every copy of it, which
    /// joining the group changes together (", in A and B").
    pub fn placements_changed(&self, doc: &Doc<ProfileProgram>) -> String {
        match &self.in_world {
            InWorld::OfOneMember(at) => {
                format!(" in place of {}", crate::nodes::name_of(doc, *at))
            }
            InWorld::Copies { .. } if self.is_written() => String::new(),
            InWorld::Copies { all, .. } => in_each(doc, all),
            InWorld::Nowhere => String::new(),
        }
    }

    /// [`Self::members`], a family listed a member at a time once.
    pub fn every(&self) -> Vec<VarId> {
        let mut members: Vec<VarId> = self.members().collect();
        members.dedup();
        members
    }
}

/// `copies` of one group by name, ", in A and B"; nothing for one, which
/// is the group as the product has it.
fn in_each(doc: &Doc<ProfileProgram>, copies: &[VarId]) -> String {
    match copies {
        [] | [_] => String::new(),
        several => format!(", in {}", named(doc, several)),
    }
}

/// [`NoOnePress::Apart`] over `copies`, each once, in document order.
fn apart(mut copies: Vec<RecipeNodeId>) -> NoOnePress {
    copies.sort();
    copies.dedup();
    NoOnePress::Apart(copies)
}

/// `bodies` by name, each once and as a relation says it
/// ([`crate::combine::operand_said`]): "A, B and C".
pub fn named(doc: &Doc<ProfileProgram>, bodies: &[VarId]) -> String {
    let said: Vec<String> = bodies
        .iter()
        .map(|&body| {
            let read = BodyRead::plain(Operand::Var(body));
            crate::nodes::said_in(doc, &crate::combine::operand_said(doc, &read))
        })
        .collect();
    joined(&said)
}

/// **`bodies` by name, each by those of its members that `some` has**: by
/// the members that it has, or, where it has more than it lacks, by those that
/// it lacks.
pub(crate) fn said(
    doc: &Doc<ProfileProgram>,
    bodies: &[VarId],
    some: &BTreeSet<(VarId, u32)>,
) -> String {
    let in_part = |var: VarId| -> Option<Vec<String>> {
        let count = crate::lists::member_count(doc, var)?;
        let drawn = drawn_as(doc, var)?;
        let (has, lacks): (Vec<u32>, Vec<u32>) =
            (0..count).partition(|&at| some.contains(&(drawn, at)));
        let member = |&at: &u32| member_named_at(doc, var, at);
        if has.is_empty() || lacks.is_empty() {
            None
        } else if has.len() <= lacks.len() {
            has.iter().map(member).collect()
        } else {
            let lacks: Vec<String> = lacks.iter().map(member).collect::<Option<_>>()?;
            Some(vec![format!(
                "{} but {}",
                named(doc, &[var]),
                joined(&lacks)
            )])
        }
    };
    let said = bodies.iter();
    let said = said.flat_map(|&var| in_part(var).unwrap_or_else(|| vec![named(doc, &[var])]));
    let mut said: Vec<String> = said.collect();
    // What follows "A but A[1] and" reads as left out too.
    said.sort_by_key(|said| said.contains(" but "));
    joined(&said)
}

/// `said` as a sentence lists it: "A, B and C".
fn joined(said: &[String]) -> String {
    match said.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => said.concat(),
    }
}

/// **How the product lists a body** ([`in_product`]).
#[derive(Debug, Clone)]
pub struct Listed {
    /// The list that has an entry of it: the world for the product's own,
    /// else the `⊔` of a group that the product holds a copy of.
    pub list: RecipeNodeId,
    /// What the product reads it by: that entry's read, or the group's
    /// copy.
    pub read: VarId,
    /// What it was asked of.
    of: VarId,
    /// For a family, how many members it has and those the list shows,
    /// none where they are all left out. `None` for one body.
    members: Option<(u32, BTreeSet<u32>)>,
    /// Whether an entry reads a member that the family has no more, which
    /// fails the list.
    gone: bool,
}

/// How `entries`, those of `list`, list the body `var`, which the product
/// reads by `read`; `None` where none of them is of it.
fn listed_in(
    doc: &Doc<ProfileProgram>,
    (list, entries): (RecipeNodeId, &[crate::lists::Entry]),
    var: VarId,
    read: VarId,
) -> Option<Listed> {
    let is_it = |held| reads_alike(doc, list, held, var);
    entries
        .iter()
        .any(|entry| is_it(entry.var()))
        .then(|| Listed {
            list,
            read,
            of: var,
            members: crate::lists::members_shown(doc, (list, entries), var, &is_it),
            gone: crate::lists::names_a_member_gone(doc, (list, entries), var, &is_it),
        })
}

/// How the `⊔` `list` lists the body `var`, whether or not the product holds
/// a copy of it ([`Listed::read`] is `var` here).
pub(crate) fn listed_by_list(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    var: VarId,
) -> Option<Listed> {
    listed_in(doc, (list, &crate::lists::entries(doc, list)), var, var)
}

/// **Whether the product lists the body `var`, and how**: the one answer
/// for the product's own list and for a group's, which the pane, the
/// product's button, its press and the way out all ask. An entry that shows
/// nothing, a family less all its members, is an entry still
/// ([`Listed::shows`] says that it shows none).
pub fn in_product(doc: &Doc<ProfileProgram>, var: VarId) -> Option<Listed> {
    listed_by(doc, &crate::lists::of_the_product(doc), var)
}

/// [`in_product`], of body `body` of `var` where it is a family: by the list
/// that shows that member, where one does.
pub fn in_product_for(doc: &Doc<ProfileProgram>, var: VarId, body: Option<u32>) -> Option<Listed> {
    let at = body.and_then(|body| crate::lists::member_at(doc, var, body));
    listed_for(doc, &crate::lists::of_the_product(doc), (var, at))
}

/// [`in_product`], of a product that lists `product`.
pub(crate) fn listed_by(
    doc: &Doc<ProfileProgram>,
    product: &[crate::lists::Entry],
    var: VarId,
) -> Option<Listed> {
    // One that shows it before one that names it alone.
    let mut listed = listings(doc, product, var);
    listed.sort_by_key(|listed| !listed.shows(doc, None));
    listed.into_iter().next()
}

/// [`listed_by`], of the member `at` of the family `var` where one is asked
/// for: by the list that shows it, where one does.
pub(crate) fn listed_for(
    doc: &Doc<ProfileProgram>,
    product: &[crate::lists::Entry],
    (var, at): (VarId, Option<u32>),
) -> Option<Listed> {
    let mut listed = listings(doc, product, var).into_iter();
    at.and_then(|at| listed.find(|listed| listed.shows_member(at)))
        .or_else(|| listed_by(doc, product, var))
}

/// Every way that a product which lists `product` lists the body `var`: by an
/// entry of its own, else by each group's `⊔` that it has a copy of.
fn listings(doc: &Doc<ProfileProgram>, product: &[crate::lists::Entry], var: VarId) -> Vec<Listed> {
    let own = product.iter().map(crate::lists::Entry::var);
    if let Some(read) = own
        .clone()
        .find(|&held| reads_alike(doc, RecipeNodeId::WORLD, held, var))
    {
        let listed = listed_in(doc, (RecipeNodeId::WORLD, product), var, read);
        return listed.into_iter().collect();
    }
    let space = drawn_as(doc, var).and_then(|body| doc.space_of(body));
    let Some(space) = space.filter(|&space| space != VarId::WORLD) else {
        return Vec::new();
    };
    let groups = lists_in(doc, space).into_iter().filter_map(|list| {
        let entries = crate::lists::entries(doc, list);
        let listed = listed_in(doc, (list, &entries), var, var)?;
        let mut copies = copies_in_world(doc, list).into_iter();
        let read = copies.find(|&copy| own.clone().any(|held| held == copy))?;
        Some(Listed { read, ..listed })
    });
    groups.collect()
}

impl Listed {
    /// Whether it shows the body asked of: body `body` of a family, or any
    /// of it. An entry of a member that the family has no more is some of it:
    /// the failure is what it shows, and taking it out is the cure.
    pub fn shows(&self, doc: &Doc<ProfileProgram>, body: Option<u32>) -> bool {
        self.members.as_ref().is_none_or(|(_, shown)| match body {
            Some(body) => {
                crate::lists::member_at(doc, self.of, body).is_some_and(|at| shown.contains(&at))
            }
            None => self.gone || !shown.is_empty(),
        })
    }

    /// Whether it shows member `at` of the family.
    pub(crate) fn shows_member(&self, at: u32) -> bool {
        (self.members.as_ref()).is_some_and(|(_, shown)| shown.contains(&at))
    }

    /// Whether it lists a family and shows no member of it.
    pub(crate) fn shows_none(&self) -> bool {
        (self.members.as_ref()).is_some_and(|(_, shown)| shown.is_empty())
    }

    /// **The members of the family that an add brings back**, `shows` being
    /// what the product shows: the one `asked` for, but where the product shows
    /// it itself, or every one that it shows nothing of and that nothing else
    /// has ([`stand_elsewhere`]). None for one body, which is shown.
    pub(crate) fn absent(&self, shows: &Shows<'_>, asked: Asked) -> BTreeSet<u32> {
        let Some((count, shown)) = &self.members else {
            return BTreeSet::new();
        };
        let there = shows.of(self.of);
        let mut absent: BTreeSet<u32> = match asked {
            Asked::Member(at) => BTreeSet::from([at]),
            Asked::Whole => {
                let elsewhere = stand_elsewhere(shows.doc, shows.standing, self.of);
                let absent = (0..*count).filter(|at| !elsewhere.contains(at));
                absent.filter(|at| !there.contains_key(at)).collect()
            }
            Asked::Shown(_) | Asked::AsItIs | Asked::AsListed => BTreeSet::new(),
        };
        // A copy that stands on a body that is there is there.
        absent.retain(|&at| !shown.contains(&at) && !shows.stands(self.of, at));
        absent
    }

    /// The members that the list leaves out once those at `back` are in it.
    pub(crate) fn left_out_after(&self, back: &BTreeSet<u32>) -> BTreeSet<u32> {
        let (count, shown) =
            (self.members.as_ref()).map_or((0, None), |(count, shown)| (*count, Some(shown)));
        (0..count)
            .filter(|at| !back.contains(at) && !shown.is_some_and(|shown| shown.contains(at)))
            .collect()
    }

    /// The group whose list it is in; `None` for the product's own.
    pub fn group(&self) -> Option<RecipeNodeId> {
        Some(self.list).filter(|&list| list != RecipeNodeId::WORLD)
    }
}

/// Whether the entry read `held` of `list` reads the body that `var` does:
/// in the product's own list through sources alone, and in a group's as the
/// body it is drawn as, a piece of a copy being that copy's.
pub(crate) fn reads_alike(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    held: VarId,
    var: VarId,
) -> bool {
    if list == RecipeNodeId::WORLD {
        crate::world::same_body(doc, held, var)
    } else {
        drawn_as(doc, held).is_some_and(|held| drawn_as(doc, var) == Some(held))
    }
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

/// **The body a pick on `node` of the entity `name` names**, by the node
/// and the output body that draw it: for a piece of a copy of a `⊔`, the
/// entry of the list the piece is, through any `⊔` listed there; else
/// `node`'s own.
///
/// The copy's own reading of the name ([`pncad::document::member_reading`])
/// gives the `⊔`'s name for the piece. The entry is read off that name and
/// not by the walk below it, which answers what stands under a union the
/// `⊔` lists, or a split without saying which half.
pub fn body_picked(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: Option<u32>,
    name: Option<&StableName>,
) -> (RecipeNodeId, Option<u32>) {
    let entry = name.and_then(|name| {
        let mut at = list_copied(doc, node)?;
        let head = pncad::document::SitedRef::new(node, name.clone());
        let (_, name) = pncad::document::member_reading(doc, &head)?;
        let mut name = &name;
        loop {
            let (read, of) = name.path.iter().find_map(|seg| match seg {
                RoleSeg::From { read, of } if name.node == at => Some((*read, of)),
                _ => None,
            })?;
            let (node, port) = doc.defined_by(drawn_as(doc, read)?)?;
            if !matches!(doc.node(node), Some(Node::Assemble { .. })) {
                let split = matches!(doc.node(node), Some(Node::Split { .. }));
                let body = match member_of_name(doc, node, of) {
                    Some(member) if split => crate::world::half_body(member, port),
                    Some(member) => member,
                    None => u32::from(port),
                };
                return Some((node, Some(body)));
            }
            (at, name) = (node, of);
        }
    });
    entry.unwrap_or((node, body))
}

/// The member of the family that `held` is drawn as that `name`, the name of
/// a piece of it, is of; `None` where that says no one member.
pub(crate) fn member_named(
    doc: &Doc<ProfileProgram>,
    held: VarId,
    name: &StableName,
) -> Option<u32> {
    let (node, _) = doc.defined_by(drawn_as(doc, held)?)?;
    member_of_name(doc, node, name)
}

/// The member of the family `node` that `name`, a name in its value, is of
/// ([`RoleSeg::Member`]); `None` for a node evaluated once.
fn member_of_name(doc: &Doc<ProfileProgram>, node: RecipeNodeId, name: &StableName) -> Option<u32> {
    let members = crate::world::members_of(doc, node)?;
    let at = name.path.iter().find_map(|seg| match seg {
        RoleSeg::Member { at, .. } if name.node == node => Some(at),
        _ => None,
    })?;
    let same = |member: &Vec<i64>| {
        let at = at.iter().map(|&(_, value)| i64::from(value));
        member.iter().copied().eq(at)
    };
    u32::try_from(members.iter().position(same)?).ok()
}

/// The `⊔` whose copy `placement` is, where it places one.
pub(crate) fn list_copied(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
) -> Option<RecipeNodeId> {
    doc.operation_of(doc.through_sources(doc.copied_read(placement)?).read)
        .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })))
}

/// **Every body the read `var` puts in the product**: those a `⊔` lists
/// for a copy of one, else `var` itself.
pub fn bodies_of(doc: &Doc<ProfileProgram>, var: VarId) -> Vec<VarId> {
    drawn_as(doc, var)
        .and_then(|body| list_copied(doc, doc.operation_of(body)?))
        .map_or_else(|| vec![var], |list| bodies_listed(doc, list))
}

/// **Member `body` of the family `var`**, as a sentence names it; `None`
/// where `var` reads no family, or `body` names no member.
pub(crate) fn member_said(
    doc: &Doc<ProfileProgram>,
    var: VarId,
    body: Option<u32>,
) -> Option<String> {
    member_named_at(doc, var, crate::lists::member_at(doc, var, body?)?)
}

/// What an add of a family, or of the member `body` of it, stands beside: the
/// features that still read that member, or every member (" beside Chamfer,
/// which uses it"). A feature that reads some members is not beside the
/// family, whose add leaves those out. Empty for any other body.
pub(crate) fn beside_what_took(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
    body: Option<u32>,
) -> String {
    if !crate::lists::is_a_family(doc, var) {
        return String::new();
    }
    let at = body.and_then(|body| crate::lists::member_at(doc, var, body));
    let own = takers(doc, standing, var).into_iter().filter(|(_, only)| {
        let reads = |only: &BTreeSet<MemberAt>| at.is_some_and(|at| only.contains(&MemberAt(at)));
        only.as_ref().is_none_or(reads)
    });
    let copies = member_copies(doc, var).into_iter();
    let copies = copies
        .filter(|&(_, of)| at == Some(of))
        .flat_map(|(copy, _)| takers(doc, standing, copy));
    let took: Vec<String> = own
        .chain(copies)
        .map(|(taker, _)| crate::nodes::name_of(doc, taker))
        .collect();
    if took.is_empty() {
        String::new()
    } else {
        format!(" beside {}, which uses it", joined(&took))
    }
}

/// The member at `at` of the family `var` reads, by name.
fn member_named_at(doc: &Doc<ProfileProgram>, var: VarId, at: u32) -> Option<String> {
    let family = doc.operation_of(doc.through_sources(var).read)?;
    let key = crate::world::members_of(doc, family)?
        .into_iter()
        .nth(usize::try_from(at).ok()?)?;
    let read = crate::combine::member_read(Operand::Var(var), &key);
    Some(crate::nodes::said_in(
        doc,
        &crate::combine::operand_said(doc, &read),
    ))
}

/// **What the control that takes `var` out of the product says**: every
/// body the press takes, by name, where it is a group or one of a
/// group's, with every copy it is taken from where the world holds the
/// group more than once, and the act alone for a body on its own.
///
/// One member of a family, clicked, is named: the press takes it alone.
pub fn take_out_label(doc: &Doc<ProfileProgram>, var: VarId, body: Option<u32>) -> String {
    if let Some(member) = member_said(doc, var, body) {
        let copies = in_product_for(doc, var, body)
            .and_then(|listed| listed.group())
            .map(|list| in_each(doc, &copies_in_world(doc, list)))
            .unwrap_or_default();
        return format!("Take {member} out of the product{copies}");
    }
    let group = drawn_as(doc, var)
        .and_then(|body| list_copied(doc, doc.operation_of(body)?))
        .is_some();
    let taken = || named(doc, &bodies_of(doc, var));
    if group {
        format!("Take {} out of the product", taken())
    } else if let Some(list) = in_product(doc, var).and_then(|listed| listed.group()) {
        let copies = in_each(doc, &copies_in_world(doc, list));
        format!("Take {} out of the product{copies}", taken())
    } else if crate::lists::is_a_family(doc, var) {
        format!("Take {} out of the product", taken())
    } else {
        TAKE_OUT_OF_THE_PRODUCT.to_owned()
    }
}

/// The bodies the `⊔` `list` lists, those of each `⊔` it lists in that
/// one's place.
fn bodies_listed(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<VarId> {
    let mut bodies = Vec::new();
    let mut seen = BTreeSet::new();
    let mut next = vec![(list, None)];
    while let Some((at, read)) = next.pop() {
        match doc.node(at) {
            Some(Node::Assemble { .. }) if seen.insert(at) => {
                let reads = reads_shown(doc, at).into_iter().rev();
                next.extend(reads.filter_map(|read| Some((source(doc, read)?, Some(read)))));
            }
            _ => bodies.extend(read.filter(|read| !bodies.contains(read))),
        }
    }
    bodies
}

/// The node that draws the read `var`.
fn source(doc: &Doc<ProfileProgram>, var: VarId) -> Option<RecipeNodeId> {
    doc.operation_of(drawn_as(doc, var)?)
}

/// Those of `lists` no other of them lists, at any depth.
fn outermost(doc: &Doc<ProfileProgram>, lists: Vec<RecipeNodeId>) -> Vec<RecipeNodeId> {
    let within = |list: RecipeNodeId| {
        let mut nested = BTreeSet::new();
        let mut next = vec![list];
        while let Some(at) = next.pop() {
            if let Some(Node::Assemble { members }) = doc.node(at) {
                for id in members.reads().filter_map(|read| source(doc, read.read)) {
                    if nested.insert(id) {
                        next.push(id);
                    }
                }
            }
        }
        nested
    };
    let nested: BTreeSet<RecipeNodeId> = lists.iter().flat_map(|&list| within(list)).collect();
    lists
        .into_iter()
        .filter(|list| !nested.contains(list))
        .collect()
}

/// **Which members of a listed family stay as the list has them**, beside
/// what features make of them. The others give way to that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Keeps {
    /// The member asked for by itself.
    One(u32),
    /// Every one.
    All,
}

/// **What a `⊔` lists, each body once and as the latest body it has
/// become**, read down the `⊔`s it lists.
#[derive(Default)]
struct AsNow {
    /// What the entries met show, a family's members one by one
    /// ([`crate::lists::shows`]).
    met: Vec<ReadBody>,
    /// The bodies and families any of which is met.
    held: BTreeSet<VarId>,
    /// The `⊔`s met.
    lists: BTreeSet<RecipeNodeId>,
    /// What of the family asked for stays, beside what features make of it.
    keeps: Option<(VarId, Keeps)>,
    /// The member asked for, of the family that is clicked.
    pressed: Option<u32>,
    /// The features whose result stays out, since another version of a member
    /// that it has is the one asked for.
    out: BTreeSet<RecipeNodeId>,
    listed: Vec<VarId>,
    /// What came in the place of what an add of one body was made of.
    came: BTreeSet<VarId>,
    /// What gave way to that, member by member.
    gone: BTreeSet<(VarId, u32)>,
    /// What the entries kept show, member by member.
    shown: BTreeSet<(VarId, u32)>,
    replaced: Vec<Replaced>,
    rewrites: Vec<Rewrite>,
}

impl AsNow {
    /// Reads `list`, whose entries follow what is read already, for a
    /// click on `clicked`; whether any of it is new.
    fn read(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        list: RecipeNodeId,
        clicked: VarId,
    ) -> Result<bool, Several> {
        if !self.lists.insert(list) {
            return Ok(false);
        }
        let mut entries = Vec::new();
        let mut changed = false;
        let mut next = VecDeque::from(crate::lists::entries(doc, list));
        while let Some(entry) = next.pop_front() {
            let (read, authored) = (entry.reads.read().clone(), entry.written.kept.clone());
            let entry_reads = &entry.reads;
            let Some(body) = drawn_as(doc, read.read) else {
                entries.push(authored);
                continue;
            };
            let takers = takers(doc, standing, body);
            // The one member of a family an indexed entry reads.
            let one = doc
                .operation_of(body)
                .filter(|_| read.is_indexed())
                .and_then(|family| crate::world::members_read(doc, list, family, &read.at))
                .and_then(|members| members.first().copied().map(MemberAt));
            let piece =
                Some(doc.through_sources(read.read).read).filter(|&read| doc.pick(read).is_some());
            // Whether a feature reads any body the entry shows: a member
            // it leaves out is another entry's.
            let shown = entry.shown(doc, list);
            let keeps = self.keeps.filter(|&(family, _)| family == body);
            let keeps = keeps.map(|(_, keeps)| keeps);
            let stays = |MemberAt(member): MemberAt| match keeps {
                Some(Keeps::One(at)) => at == member,
                Some(Keeps::All) => true,
                None => false,
            };
            let all_stay = matches!(keeps, Some(Keeps::All));
            // Of several versions of one member, the one that is asked for.
            let members = shown_of(doc, body, shown.as_ref()).into_iter();
            let members = members.map(|(_, at)| at).filter(|&at| !stays(MemberAt(at)));
            let members: BTreeSet<u32> = members.collect();
            let lost = if piece.is_some() {
                BTreeMap::new()
            } else {
                self.versions_lost(doc, standing, (body, clicked), &members)?
            };
            // One that has other members too goes on having those; and a pattern
            // the copies that stand on none, beside one body of the member.
            let winners = takers.iter().filter(|(taker, only)| {
                let mut of = only.iter().flatten();
                let has = of.any(|MemberAt(at)| lost.values().any(|lost| lost.contains(at)));
                let out = lost.contains_key(taker) || self.out.contains(taker);
                has && !out && !made_by_member(doc, body, *taker)
            });
            let winners: BTreeSet<RecipeNodeId> = winners.map(|&(taker, _)| taker).collect();
            let in_part = lost.iter().find(|(loser, lost)| {
                let copies = doc.node(**loser).is_some_and(Node::makes_a_copy);
                !members.is_subset(lost) || copies && !winners.is_empty()
            });
            if let Some((&loser, lost)) = in_part {
                changed = true;
                let mut now = BTreeSet::new();
                for out in bodies_out(doc, loser).into_iter().rev() {
                    let made = crate::lists::Entry::of(doc, out).of_the_members_of(doc, &entry);
                    let made = without_versions(doc, made, (body, lost), out);
                    now.extend(become_of(doc, standing, out));
                    next.push_front(made);
                }
                for out in winners.into_iter().flat_map(|taker| bodies_out(doc, taker)) {
                    now.extend(become_of(doc, standing, out));
                    next.push_front(crate::lists::Entry::of(doc, out));
                }
                self.replaces(body, now);
                continue;
            }
            let takers: Vec<(RecipeNodeId, Option<BTreeSet<MemberAt>>)> = takers
                .into_iter()
                .filter(|(taker, _)| !lost.contains_key(taker) && !self.out.contains(taker))
                .collect();
            let mut out = self.out.clone();
            out.extend(lost.keys());
            let takes =
                |(_, only): &&(RecipeNodeId, Option<BTreeSet<MemberAt>>)| match (only, &shown) {
                    (Some(only), Some(shown)) => only
                        .iter()
                        .any(|&member| !stays(member) && !shown.bodies_of(doc, member).is_empty()),
                    (None, _) => !all_stay && !one.is_some_and(stays),
                    (Some(_), None) => true,
                };
            let taken = takers.iter().any(|taker| takes(&taker));
            // Another version of the body clicked, which takes its place.
            let rivals = if piece.is_none() && body != clicked && !all_stay {
                rivals_of(doc, (body, &members), (clicked, self.pressed))
            } else {
                BTreeSet::new()
            };
            if !rivals.is_empty() && rivals != members {
                changed = true;
                let keys = rivals.iter().filter_map(|&at| member_key(doc, body, at));
                let rest = keys.fold(entry, crate::lists::Entry::leaving_out);
                next.push_front(rest);
                next.push_front(crate::lists::Entry::of(doc, clicked));
                self.replaces(body, BTreeSet::from([body, clicked]));
                continue;
            }
            let version = !rivals.is_empty();
            if !taken && !version {
                let nested = doc
                    .operation_of(body)
                    .filter(|_| piece.is_none())
                    .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })));
                if let Some(at) = nested {
                    if self.read(doc, standing, at, clicked)? {
                        entries.push(authored);
                    } else {
                        changed = true;
                    }
                    continue;
                }
                changed |= self.meets(doc, (read.read, body), shown, authored, &mut entries);
                continue;
            }
            changed = true;
            // The member asked for by itself stays, in an entry of its own
            // where a feature has it, and the entry is of the others.
            let has = |only: &Option<BTreeSet<MemberAt>>, at| {
                only.as_ref()
                    .is_none_or(|only| only.contains(&MemberAt(at)))
            };
            if let Some(Keeps::One(at)) = keeps
                && takers.iter().any(|(_, only)| has(only, at))
                && let Some(shown) = shown.as_ref().filter(|_| entry_reads.is_splice())
                && let bodies = shown.bodies_of(doc, MemberAt(at))
                && !bodies.is_empty()
                && let Some(alone) = crate::lists::member_alone(doc, read.read, at)
                && let Some(key) = member_key(doc, body, at)
            {
                let of_it = ReadBody {
                    covers: Covers::Only(bodies),
                    ..shown.clone()
                };
                let read = (read.read, body);
                self.meets(doc, read, Some(of_it), alone.kept, &mut entries);
                // Read again only without it, so that the walk ends.
                let others = entry.leaving_out(key);
                let holds = |shown: ReadBody| {
                    let gone = shown.bodies_of(doc, MemberAt(at)).is_empty();
                    gone && crate::lists::holds_a_body(doc, &shown)
                };
                if others.shown(doc, list).is_some_and(holds) {
                    next.push_front(others);
                }
                continue;
            }
            let of_some = entry.is_of_some();
            // Of a feature of each member, or a pattern of the family, an
            // entry that lists some of the members lists what was made of
            // those, and that is read as this was.
            if of_some && !version {
                let taking = takers
                    .iter()
                    .filter(takes)
                    .map(|&(taker, _)| taker)
                    .collect();
                let (now, made) =
                    made_of_each(doc, standing, (body, clicked), taking, (&out, &members))?;
                if !made.is_empty() {
                    self.replaces(body, now);
                    let made = made.into_iter().rev();
                    for out in made {
                        next.push_front(
                            crate::lists::Entry::of(doc, out).of_the_members_of(doc, &entry),
                        );
                    }
                    continue;
                }
            }
            // An entry that lists some of a family, a row of it or all but
            // some, goes on listing those that no feature took of it.
            let some = (entry_reads.is_splice()
                && of_some
                && !version
                && takers.iter().all(|(_, only)| only.is_some()))
            .then_some(shown.as_ref())
            .flatten();
            if let Some(shown) = some {
                let took = |only: &Option<BTreeSet<MemberAt>>| -> BTreeSet<u32> {
                    let only = only.iter().flatten().filter(|&&member| !stays(member));
                    only.flat_map(|&member| shown.bodies_of(doc, member))
                        .collect()
                };
                let gone: BTreeSet<u32> = takers.iter().flat_map(|(_, only)| took(only)).collect();
                let mut now = BTreeSet::from([body]);
                let became = listed_as(doc, standing, body, clicked, (&out, &members))?;
                for (taker, _) in takers.iter().filter(|(_, only)| !took(only).is_empty()) {
                    let made = doc.outputs(*taker).into_iter();
                    let made = made.filter(|&out| is_a_body(doc, out));
                    let made = made.flat_map(|out| become_of(doc, standing, out));
                    now.extend(made.filter(|made| became.contains(made)));
                }
                let taken = ReadBody {
                    covers: Covers::Only(gone.clone()),
                    ..shown.clone()
                };
                let rest = match crate::lists::unmet(doc, shown, &authored, &[taken]) {
                    crate::lists::Unmet::All => Some(authored),
                    crate::lists::Unmet::Some(rest) => Some(rest),
                    crate::lists::Unmet::Nothing => None,
                };
                if let Some(rest) = rest {
                    let shown = ReadBody {
                        covers: shown.covers.without(&gone),
                        ..shown.clone()
                    };
                    self.meets(doc, (read.read, body), Some(shown), rest, &mut entries);
                }
                for &var in now.iter().filter(|&&var| var != body) {
                    self.meets_all(doc, standing, var, &mut entries);
                }
                self.replaces(body, now);
                continue;
            }
            let now: BTreeSet<VarId> = match one {
                _ if version => BTreeSet::from([clicked]),
                None => listed_as(doc, standing, body, clicked, (&out, &members))?,
                Some(one) => takers
                    .iter()
                    .filter(|(_, only)| only.as_ref().is_none_or(|only| only.contains(&one)))
                    .flat_map(|&(taker, _)| doc.outputs(taker))
                    .filter(|&out| is_a_body(doc, out))
                    .flat_map(|out| become_of(doc, standing, out))
                    .collect(),
            };
            for &var in &now {
                self.meets_all(doc, standing, var, &mut entries);
            }
            self.replaces(body, now);
        }
        let holds = !entries.is_empty();
        // A list with nothing left is dropped by the one that lists it.
        if changed && holds {
            self.rewrites.push(Rewrite { list, entries });
        }
        Ok(holds)
    }

    /// **Which features lose which of the members at `members` of the listed
    /// `body`**, 0 for one body: of those that each made something of one member,
    /// all but the one on the way to `clicked`. One that has several members of
    /// it alone, a union say, comes with none of them then.
    ///
    /// # Errors
    ///
    /// [`Several`] where the click is on none of them.
    fn versions_lost(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        (body, clicked): (VarId, VarId),
        members: &BTreeSet<u32>,
    ) -> Result<BTreeMap<RecipeNodeId, BTreeSet<u32>>, Several> {
        let family = crate::lists::is_a_family(doc, body);
        let mut takers = takers(doc, standing, body);
        takers.retain(|(taker, _)| !self.out.contains(taker));
        let mut lost: BTreeMap<RecipeNodeId, BTreeSet<u32>> = BTreeMap::new();
        for &at in members {
            let has = |(taker, only): &&(RecipeNodeId, Option<BTreeSet<MemberAt>>)| {
                let takes = only
                    .as_ref()
                    .is_none_or(|only| only.contains(&MemberAt(at)));
                takes && !cut_with(doc, *taker, body).contains(&at)
            };
            let have = takers.iter().filter(has).map(|&(taker, _)| taker);
            let have: BTreeSet<RecipeNodeId> = have.collect();
            let have: Vec<(RecipeNodeId, BTreeSet<VarId>)> = have
                .into_iter()
                .map(|taker| {
                    let made = bodies_out(doc, taker).into_iter();
                    (
                        taker,
                        made.flat_map(|out| become_of(doc, standing, out)).collect(),
                    )
                })
                .collect();
            if have
                .iter()
                .all(|(_, now)| Some(now) == have.first().map(|(_, now)| now))
            {
                continue;
            }
            let (won, other): (Vec<_>, Vec<_>) =
                have.iter().partition(|(_, now)| now.contains(&clicked));
            if won.is_empty() {
                let of = have.iter().flat_map(|(taker, _)| bodies_out(doc, *taker));
                let of = of.flat_map(|out| last_versions(doc, standing, (body, at), out));
                let mut now: Vec<(VarId, Vec<u32>)> = Vec::new();
                for version in of {
                    if !now.contains(&version) {
                        now.push(version);
                    }
                }
                let key = |at| said_key(member_key(doc, body, at).unwrap_or_default());
                return Err(Several {
                    was: body,
                    now: now.iter().map(|&(now, _)| now).collect(),
                    listed: Some(Versions {
                        member: family.then(|| key(at)),
                        now,
                    }),
                });
            }
            for (taker, _) in other {
                lost.entry(*taker).or_default().insert(at);
            }
        }
        // What is one body of several members comes whole or not at all.
        for (taker, _) in &takers {
            if !made_by_member(doc, body, *taker) && lost.remove(taker).is_some() {
                self.out.insert(*taker);
            }
        }
        Ok(lost)
    }

    /// Has the list that shows some of the family `body`, of which member `at`
    /// is asked for, have that one with them, in one entry.
    fn lists_with_the_rest(&mut self, doc: &Doc<ProfileProgram>, (body, at): (VarId, u32)) {
        let Some(count) = crate::lists::member_count(doc, body) else {
            return;
        };
        let shown = self.shown.iter().filter(|&&(var, _)| var == body);
        let mut has: BTreeSet<u32> = shown.map(|&(_, at)| at).collect();
        if has.is_empty() {
            return;
        }
        let some = has.len();
        has.insert(at);
        let is_it = |entry: &Spell<Formula>| {
            let read = crate::world::read_var(doc, &entry.read().read);
            read.is_some_and(|read| drawn_as(doc, read) == Some(body))
        };
        let entries =
            |rewrite: &Rewrite| rewrite.entries.iter().filter(|entry| is_it(entry)).count();
        let Some(rewrite) = self
            .rewrites
            .iter_mut()
            .find(|rewrite| entries(rewrite) > 0)
        else {
            return;
        };
        if has.len() == some && entries(rewrite) == 1 {
            return;
        }
        let less = (0..count).filter(|at| !has.contains(at));
        let less: Vec<Vec<i64>> = less.filter_map(|at| member_key(doc, body, at)).collect();
        let whole = crate::lists::Entry::of(doc, body)
            .written
            .leaving_out(&less)
            .kept;
        let mut whole = Some(whole);
        let old = std::mem::take(&mut rewrite.entries).into_iter();
        rewrite.entries = old
            .filter_map(|entry| {
                if is_it(&entry) {
                    whole.take()
                } else {
                    Some(entry)
                }
            })
            .collect();
        self.shown.extend(has.into_iter().map(|at| (body, at)));
    }

    /// [`Self::meets`] of all that the drawn body `var` is listed as.
    fn meets_all(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        var: VarId,
        entries: &mut Vec<Spell<Formula>>,
    ) {
        for member in members_of(doc, standing, var, &[]) {
            let (shown, entry) = (member.shows(doc), member.entry(doc));
            self.meets(doc, (member.read, var), shown, entry, entries);
        }
    }

    /// **`list` as the product shows it, for an add of one body**: each entry as it
    /// is written, less the members at `goes`, which the body was made of. Where
    /// the first of those was, `comes` is listed, the body and its member, and it
    /// is empty then. Whether the list has anything after it.
    ///
    /// Nothing else is changed, whatever features have made of it since: that is
    /// [`Self::read`]'s to say, of a whole feature.
    fn read_as_shown(
        &mut self,
        doc: &Doc<ProfileProgram>,
        list: RecipeNodeId,
        goes: &BTreeSet<(VarId, u32)>,
        comes: &mut Vec<(VarId, Option<u32>)>,
    ) -> bool {
        if !self.lists.insert(list) {
            return true;
        }
        let mut entries = Vec::new();
        let mut changed = false;
        for entry in crate::lists::entries(doc, list) {
            let written = entry.written.kept.clone();
            let read = entry.reads.read().read;
            let Some(body) = drawn_as(doc, read) else {
                entries.push(written);
                continue;
            };
            // A piece of a copy is a body as that piece.
            let piece = doc.pick(doc.through_sources(read).read).is_some();
            let nested = doc.operation_of(body).filter(|_| !piece);
            let nested = nested.filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })));
            if let Some(at) = nested {
                if self.read_as_shown(doc, at, goes, comes) {
                    entries.push(written);
                } else {
                    changed = true;
                }
                continue;
            }
            let shown = entry.shown(doc, list);
            let all = shown_of(doc, body, shown.as_ref());
            let (gone, stays): (Vec<_>, Vec<_>) = all.into_iter().partition(|of| goes.contains(of));
            self.gone.extend(&gone);
            if gone.is_empty() || !stays.is_empty() {
                let keys = gone.iter().filter_map(|&(_, at)| member_key(doc, body, at));
                let keys: Vec<Vec<i64>> = keys.collect();
                let of = gone.iter().flat_map(|&(_, at)| {
                    let shown = shown.as_ref();
                    shown.map_or_else(BTreeSet::new, |shown| shown.bodies_of(doc, MemberAt(at)))
                });
                let of: BTreeSet<u32> = of.collect();
                let rest = shown.map(|shown| ReadBody {
                    covers: shown.covers.without(&of),
                    ..shown
                });
                entries.push(match &keys[..] {
                    [] => written,
                    keys => entry.written.leaving_out(keys).kept,
                });
                self.lists_as_is((read, body), rest, stays);
            }
            if !gone.is_empty() {
                changed = true;
                let mut now = BTreeSet::new();
                for (var, at) in comes.drain(..) {
                    let came = Member::just(doc, var, at);
                    let shown = came.shows(doc);
                    let of = shown_of(doc, var, shown.as_ref());
                    entries.push(came.entry(doc));
                    self.lists_as_is((var, var), shown, of);
                    self.came.insert(var);
                }
                now.extend(&self.came);
                self.replaces(body, now);
            }
        }
        let holds = !entries.is_empty();
        if changed && holds {
            self.rewrites.push(Rewrite { list, entries });
        }
        holds
    }

    /// Notes an entry of the body `body`, read by `read`, that shows `shown`, the
    /// members `of` it, and is listed as it is.
    fn lists_as_is(
        &mut self,
        (read, body): (VarId, VarId),
        shown: Option<ReadBody>,
        of: Vec<(VarId, u32)>,
    ) {
        self.held.insert(body);
        self.shown.extend(of);
        self.met.extend(shown);
        if !self.listed.contains(&read) {
            self.listed.push(read);
        }
    }

    /// Notes that the bodies `now` are listed for `was`.
    fn replaces(&mut self, was: VarId, now: BTreeSet<VarId>) {
        let at = self.replaced.iter().position(|held| held.was == was);
        let at = at.unwrap_or_else(|| {
            self.replaced.push(Replaced {
                was,
                now: Vec::new(),
            });
            self.replaced.len() - 1
        });
        // Two entries of one body have each become some of it.
        let mut all: BTreeSet<VarId> = now;
        all.extend(&self.replaced[at].now);
        self.replaced[at].now = all.into_iter().collect();
    }

    /// Adds to `entries` what `written`, reading `read` of the body `body`
    /// and showing `shown`, holds that is not met yet, and says whether that
    /// is less than all of it.
    fn meets(
        &mut self,
        doc: &Doc<ProfileProgram>,
        (read, body): (VarId, VarId),
        shown: Option<ReadBody>,
        written: Spell<Formula>,
        entries: &mut Vec<Spell<Formula>>,
    ) -> bool {
        let unmet = match &shown {
            Some(shown) => crate::lists::unmet(doc, shown, &written, &self.met),
            None => crate::lists::Unmet::All,
        };
        let (entry, changed) = match unmet {
            crate::lists::Unmet::All => (written, false),
            crate::lists::Unmet::Some(rest) => (rest, true),
            crate::lists::Unmet::Nothing => return true,
        };
        entries.push(entry);
        self.held.insert(body);
        self.shown.extend(shown_of(doc, body, shown.as_ref()));
        self.met.extend(shown);
        if !self.listed.contains(&read) {
            self.listed.push(read);
        }
        changed
    }

    /// Whether any of `body` is met: itself, a member or a piece of it.
    fn holds(&self, body: VarId) -> bool {
        self.held.contains(&body)
    }
}

/// **Whether the `⊔` `list` lists each body once, as the latest body it
/// has become**, in the lists it lists too. A member asked for by itself
/// (`asked`, of the family `body`) stands beside what a feature made of it.
pub fn lists_each_body_once(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    list: RecipeNodeId,
    (body, asked): (VarId, Asked),
) -> bool {
    let mut now = AsNow {
        keeps: keeps_of(body, asked),
        ..AsNow::default()
    };
    // A list with nothing to replace asks nothing of the click.
    now.read(doc, standing, list, VarId::WORLD) == Ok(true)
        && now.rewrites.is_empty()
        && now.replaced.is_empty()
}

/// [`AsNow::keeps`] of an add of `asked` of the body `body`.
fn keeps_of(body: VarId, asked: Asked) -> Option<(VarId, Keeps)> {
    match asked {
        Asked::Member(at) => Some((body, Keeps::One(at))),
        Asked::Shown(_) | Asked::AsItIs => Some((body, Keeps::All)),
        Asked::Whole | Asked::AsListed => None,
    }
}

/// **All that member `at` of `body` was made of**, each body with its member (0
/// for one body): down from it through each feature to every body whose material
/// it has, a union's operands each, and through each pattern to what the copy
/// stands on. A subtract's tool is not in the result, and a mirror's image
/// is of nothing here: it is a body beside the one it is of.
pub(crate) fn made_of_all(doc: &Doc<ProfileProgram>, of: (VarId, u32)) -> BTreeSet<(VarId, u32)> {
    let mut all = material_of(doc, of);
    all.remove(&of);
    all.into_keys().collect()
}

/// **What gives way to member `at` of `body`**, or to the one body: all that it
/// was made of ([`made_of_all`]), and each pattern's copy that stands on one of
/// those, which is that body.
fn gives_way(doc: &Doc<ProfileProgram>, of: (VarId, u32)) -> BTreeSet<(VarId, u32)> {
    let mut all = made_of_all(doc, of);
    let mut next: Vec<(VarId, u32)> = all.iter().copied().collect();
    while let Some((var, at)) = next.pop() {
        for (copies, on) in stand_in_for(doc, var) {
            let copies = on
                .iter()
                .filter(|(_, of)| **of == at)
                .map(|(&at, _)| (copies, at));
            next.extend(copies.filter(|&copy| copy != of && all.insert(copy)));
        }
    }
    all
}

/// `body` with its member, that of one body being none.
fn as_member(doc: &Doc<ProfileProgram>, (body, at): (VarId, u32)) -> (VarId, Option<u32>) {
    (body, crate::lists::is_a_family(doc, body).then_some(at))
}

/// **The other half of each split on the way from what gives way, `gone`, to the
/// asked body `of`**, where nothing in the product holds that half: it would be
/// gone with what is split. What is cut away is no half.
fn other_halves(
    shows: &Shows<'_>,
    of: (VarId, u32),
    gone: &BTreeSet<(VarId, u32)>,
) -> BTreeSet<(VarId, u32)> {
    let doc = shows.doc;
    let mut on_the_way = made_of_all(doc, of);
    on_the_way.insert(of);
    let mut found = BTreeSet::new();
    for &(half, at) in &on_the_way {
        let Some(split) = doc.operation_of(half) else {
            continue;
        };
        let is_split = matches!(doc.node(split), Some(Node::Split { .. }));
        let under = gives_way(doc, (half, at));
        // What was split went, or another version of it, which had both halves.
        let went = gone.iter().any(|gone| {
            let of = made_of_all(doc, *gone);
            let had_both = *gone != (half, at) && !of.contains(&(half, at));
            under.contains(gone) || !of.is_disjoint(&under) && had_both
        });
        if !is_split || !went {
            continue;
        }
        let others = bodies_out(doc, split).into_iter().map(|out| (out, at));
        found.extend(others.filter(|other| {
            !on_the_way.contains(other) && !shows.of(other.0).contains_key(&other.1)
        }));
    }
    found
}

/// The bodies whose material the feature of `made` put in its member `at`, each
/// with its member: at each seat the member that is read there for that one, by
/// its index or by the one binder of both; and of a family spliced in, those that
/// the entry lists for that one. Where that cannot be told, none.
fn made_into(doc: &Doc<ProfileProgram>, (made, at): (VarId, u32)) -> BTreeSet<(VarId, u32)> {
    let mut of = BTreeSet::new();
    let Some(node) = doc.operation_of(made) else {
        return of;
    };
    let nth = usize::try_from(at).ok();
    let reader = nth.and_then(|at| doc.members(node)?.get(at));
    let beside = |held: &&_| !matches!(held, Node::Mirror { .. } | Node::Assemble { .. });
    let entries = { doc.node(node).filter(beside) }.map(crate::world::operands);
    for entry in entries.into_iter().flatten() {
        // A selection of a body is read in it.
        let read = match doc.var(entry.read().read).map(|var| var.def()) {
            Some(VarDef::Select(select)) => doc.selected_body(select),
            _ => entry.read().clone(),
        };
        let through = doc.through_sources(read.read);
        let by = if read.is_indexed() {
            &read.at
        } else {
            &through.at
        };
        let Some((family, port)) =
            drawn_as(doc, through.read).and_then(|read| doc.defined_by(read))
        else {
            continue;
        };
        // A read in the family's own binder is of its variable there.
        let outputs = doc.outputs(family);
        let Some(&var) = outputs.get(usize::from(port)) else {
            continue;
        };
        if entry.is_splice() {
            let value = |key: &[VarId]| key.iter().map(|&at| doc.count_at(at, reader)).collect();
            let listed = (0u32..).zip(doc.members(family).into_iter().flatten());
            let listed = listed.filter(|(_, member)| entry.lists(&member.at, value) == Some(true));
            of.extend(listed.map(|(at, _)| (var, at)));
        } else if by.is_empty() {
            let into = members_made_into(doc, (var, None), (made, at));
            of.extend(into.into_iter().map(|at| (var, at)));
        } else {
            let each = crate::world::members_read(doc, node, family, by);
            let own = each.and_then(|each| each.get(nth?).copied());
            of.extend(own.map(|at| (var, at)));
        }
    }
    of
}

/// Member `at` of `body`, or the one body, and all that it was made of, each
/// with its member: through each feature, and through each pattern to what its
/// copy stands on; and which features on the way read each. A tool is not in what
/// it cuts, and a copy is the body that it stands on: what reads the one reads
/// the other, and the pattern is no feature on the way.
fn material_of(
    doc: &Doc<ProfileProgram>,
    of: (VarId, u32),
) -> BTreeMap<(VarId, u32), BTreeSet<RecipeNodeId>> {
    let mut found: BTreeMap<(VarId, u32), BTreeSet<RecipeNodeId>> = BTreeMap::new();
    let mut next = vec![(of, None)];
    while let Some((on, by)) = next.pop() {
        let mut new = !found.contains_key(&on);
        new |= by.is_some_and(|by| found.entry(on).or_default().insert(by));
        found.entry(on).or_default();
        let Some(node) = doc.operation_of(on.0).filter(|_| new) else {
            continue;
        };
        if doc.node(node).is_some_and(Node::makes_a_copy) {
            next.extend(stands_on(doc, on).map(|of| (of, by)));
        } else {
            next.extend(made_into(doc, on).into_iter().map(|of| (of, Some(node))));
        }
    }
    found
}

/// Whether the `⊔` `list` shows another version of `body`, or of its member `at`
/// ([`rivals_of`]), which gives way to it.
fn shows_a_rival(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    (body, at): (VarId, Option<u32>),
) -> bool {
    let listed = bodies_listed(doc, list).into_iter();
    let mut listed = listed.filter_map(|var| drawn_as(doc, var));
    listed.any(|var| {
        let of = listed_by_list(doc, list, var).filter(|_| var != body);
        let shown = of.map(|of| of.members.map_or(BTreeSet::from([0]), |(_, shown)| shown));
        shown.is_some_and(|shown| !rivals_of(doc, (var, &shown), (body, at)).is_empty())
    })
}

/// Of `material` ([`material_of`]), the bodies that were made of no other: what it
/// all comes from.
fn sources(
    doc: &Doc<ProfileProgram>,
    material: &BTreeMap<(VarId, u32), BTreeSet<RecipeNodeId>>,
) -> BTreeSet<(VarId, u32)> {
    // A copy that stands on nothing is a body of its own.
    let is_one = |&of: &(VarId, u32)| {
        let node = doc.operation_of(of.0).and_then(|node| doc.node(node));
        if node.is_some_and(Node::makes_a_copy) {
            stands_on(doc, of).is_none()
        } else {
            made_into(doc, of).is_empty()
        }
    };
    material.keys().copied().filter(is_one).collect()
}

/// The members at `members` of `body` that are another version of what was
/// clicked, `clicked` or its member `pressed`: two features each took one body on
/// the way to them. A split's halves part at one feature, and are two bodies.
/// One that comes from any body that what was clicked does not come from is none:
/// it would take that one out with it, and a body that is there twice is seen,
/// where a lost one is not.
fn rivals_of(
    doc: &Doc<ProfileProgram>,
    (body, members): (VarId, &BTreeSet<u32>),
    (clicked, pressed): (VarId, Option<u32>),
) -> BTreeSet<u32> {
    let count = crate::lists::member_count(doc, clicked).unwrap_or(1);
    let of = |at| material_of(doc, (clicked, at));
    let clicked: Vec<_> = (0..count)
        .filter(|&at| pressed.is_none_or(|pressed| pressed == at))
        .map(of)
        .collect();
    let comes: BTreeSet<(VarId, u32)> = clicked.iter().flat_map(|of| sources(doc, of)).collect();
    let rival = |&&at: &&u32| {
        let holds = material_of(doc, (body, at));
        // One that holds anything else would take that with it.
        if !sources(doc, &holds).is_subset(&comes) {
            return false;
        }
        clicked.iter().any(|theirs| {
            holds.iter().any(|(of, by)| {
                let other = theirs.get(of).filter(|other| !other.is_empty());
                !by.is_empty() && other.is_some_and(|other| other.is_disjoint(by))
            })
        })
    };
    members.iter().filter(rival).copied().collect()
}

/// `entry`, of the body `out` that a feature or a pattern made of each member of
/// `family`, without what it has of those at `lost`: the shell of each, or of a
/// pattern the copies that stand on them.
fn without_versions(
    doc: &Doc<ProfileProgram>,
    entry: crate::lists::Entry,
    (family, lost): (VarId, &BTreeSet<u32>),
    out: VarId,
) -> crate::lists::Entry {
    let copies = doc.operation_of(out).and_then(|node| doc.node(node));
    let copies = copies.is_some_and(Node::makes_a_copy);
    let count = crate::lists::member_count(doc, out).unwrap_or(0);
    let goes = |&at: &u32| {
        let of = members_made_into(doc, (family, None), (out, at));
        let stands = || stands_on(doc, (out, at)).is_some_and(|(var, _)| var == family);
        !of.is_disjoint(lost) && (!copies || stands())
    };
    let keys = (0..count)
        .filter(goes)
        .filter_map(|at| member_key(doc, out, at));
    keys.fold(entry, crate::lists::Entry::leaving_out)
}

/// What copy `at` of `var` stands on ([`stand_in_for`]): a member of the family
/// that it is a pattern of, or, for the first of a pattern of one body, that.
fn stands_on(doc: &Doc<ProfileProgram>, (var, at): (VarId, u32)) -> Option<(VarId, u32)> {
    // One placement by itself is another body, wherever it stands.
    let copy = doc.operation_of(var);
    let copy = copy.filter(|&copy| crate::world::members_of(doc, copy).is_some())?;
    let of = doc.through_sources(doc.copied_read(copy)?).read;
    if !crate::lists::is_a_family(doc, of) {
        return (at == 0).then_some((of, 0));
    }
    let (_, on) = (stand_in_for(doc, of).into_iter()).find(|&(copies, _)| copies == var)?;
    Some((of, *on.get(&at)?))
}

/// [`gives_way`], in the groups that the product has, with each version of the
/// body that they show ([`rivals_of`]).
fn gives_way_to(shows: &Shows<'_>, (body, at): (VarId, u32)) -> BTreeSet<(VarId, u32)> {
    let doc = shows.doc;
    let mut goes = gives_way(doc, (body, at));
    let mut now = AsNow::default();
    for &(list, _) in shows
        .lists
        .iter()
        .filter(|(list, _)| *list != RecipeNodeId::WORLD)
    {
        now.read_as_shown(doc, list, &BTreeSet::new(), &mut Vec::new());
    }
    let mut shown: BTreeMap<VarId, BTreeSet<u32>> = BTreeMap::new();
    for (var, at) in now.shown.into_iter().filter(|&(var, _)| var != body) {
        shown.entry(var).or_default().insert(at);
    }
    for (var, members) in &shown {
        let rivals = rivals_of(doc, (*var, members), (body, Some(at)));
        goes.extend(rivals.into_iter().map(|at| (*var, at)));
    }
    goes
}

/// Whether a feature made the one body `body` of a member of a family that a
/// group of the product lists.
fn of_a_listed_family(shows: &Shows<'_>, body: VarId) -> bool {
    let doc = shows.doc;
    if crate::lists::is_a_family(doc, body) {
        return false;
    }
    let of = made_of_all(doc, (body, 0));
    let mut groups = shows.lists.iter().map(|&(list, _)| list);
    groups.any(|list| {
        let mut listed = bodies_listed(doc, list).into_iter();
        listed.any(|var| {
            let family = drawn_as(doc, var).filter(|&var| crate::lists::is_a_family(doc, var));
            family.is_some_and(|family| of.iter().any(|&(var, _)| var == family))
        })
    })
}

/// Whether a group that the product has, or `only` that one, shows a body that
/// one of the members at `members` of `made` was made of: an add of that one has
/// it give way.
pub(crate) fn takes_a_place(
    shows: &Shows<'_>,
    only: Option<RecipeNodeId>,
    (made, members): (VarId, &BTreeSet<u32>),
) -> bool {
    let groups = shows.lists.iter().map(|&(list, _)| list);
    let groups =
        groups.filter(|&list| list != RecipeNodeId::WORLD && only.is_none_or(|only| only == list));
    let groups: Vec<RecipeNodeId> = groups.collect();
    members.iter().any(|&at| {
        let goes = gives_way_to(shows, (made, at));
        let mut groups = groups.iter();
        groups.any(|&list| shows_any_of(shows.doc, list, &goes))
    })
}

/// Whether one of the bodies `a` and `b`, each with its member, is the other or
/// was made of it.
fn is_of(doc: &Doc<ProfileProgram>, a: (VarId, u32), b: (VarId, u32)) -> bool {
    a == b || made_of_all(doc, a).contains(&b) || made_of_all(doc, b).contains(&a)
}

/// Whether a copy of the `⊔` `a` that the product `holds` is written to stand
/// where one of `b` does.
fn stand_together(
    doc: &Doc<ProfileProgram>,
    a: RecipeNodeId,
    b: RecipeNodeId,
    holds: &impl Fn(&VarId) -> bool,
) -> bool {
    let copies = |list| {
        let copies = copies_in_world(doc, list).into_iter();
        copies.filter(|copy| holds(copy)).collect::<Vec<_>>()
    };
    let of_b = copies(b);
    (copies(a).iter()).any(|&a| of_b.iter().any(|&b| crate::world::placed_alike(doc, a, b)))
}

/// Whether the `⊔` `list` shows any of the bodies at `any`, by an entry of its
/// own or in a list that it lists.
fn shows_any_of(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    any: &BTreeSet<(VarId, u32)>,
) -> bool {
    let mut now = AsNow::default();
    now.read_as_shown(doc, list, &BTreeSet::new(), &mut Vec::new());
    !now.shown.is_disjoint(any)
}

/// [`shown_of`] each of `members`.
fn shown_by_members<'a>(
    doc: &'a Doc<ProfileProgram>,
    members: &'a [Member],
) -> impl Iterator<Item = (VarId, u32)> + 'a {
    members.iter().flat_map(|member| {
        let var = drawn_as(doc, member.read);
        let shown = member.shows(doc);
        var.map(|var| shown_of(doc, var, shown.as_ref()))
            .unwrap_or_default()
    })
}

/// The members of the body `var` that `shown`, a read of it, shows; of one
/// body, 0.
fn shown_of(doc: &Doc<ProfileProgram>, var: VarId, shown: Option<&ReadBody>) -> Vec<(VarId, u32)> {
    let count = crate::lists::member_count(doc, var);
    let Some((count, shown)) = count.zip(shown) else {
        return vec![(var, 0)];
    };
    (0..count)
        .filter(|&at| !shown.bodies_of(doc, MemberAt(at)).is_empty())
        .map(|at| (var, at))
        .collect()
}

/// Every `⊔` in `space` but the product's own.
fn lists_in(doc: &Doc<ProfileProgram>, space: VarId) -> Vec<RecipeNodeId> {
    let own = crate::world::products_own_list(doc);
    let mut lists = doc.ids();
    lists.retain(|&id| {
        Some(id) != own
            && matches!(doc.node(id), Some(Node::Assemble { .. }))
            && doc.node_space(id) == Some(space)
    });
    lists
}

/// What the entries of `list` that show a body read, in order: a family
/// all of whose members the list leaves out is not listed.
fn reads_shown(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<VarId> {
    crate::lists::entries(doc, list)
        .iter()
        .filter(|entry| {
            crate::lists::shows(doc, list, &entry.reads)
                .is_none_or(|shown| crate::lists::holds_a_body(doc, &shown))
        })
        .map(crate::lists::Entry::var)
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
            let lists = |read: VarId| doc.through_sources(read).read == body;
            if members.seated().iter().any(|(_, read)| lists(read.read)) {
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
/// as the one drawn body the mate reaches ([`the_one_meant`]), in document
/// order; `body` alone where nothing is mated to it.
fn mated_with(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    space: VarId,
    body: VarId,
    lists: &[RecipeNodeId],
) -> Result<BTreeSet<VarId>, Several> {
    // Each mate in the space with the bodies it holds together, and what
    // of it no click has said.
    let mates: Vec<(BTreeSet<VarId>, Vec<Several>)> =
        doc.placements()
            .into_iter()
            .filter(|&placement| doc.node_space(placement) == Some(space))
            .filter_map(|placement| {
                let own = doc.output(placement, 0)?;
                let mates = doc.node(placement)?.bundle()?.iter();
                let read: BTreeSet<VarId> = mates
                    .filter_map(|c| c.mate())
                    .flat_map(|mate| anchors(doc, mate.to.read))
                    .filter(|&anchor| doc.space_of(anchor) == Some(space))
                    .collect();
                Some(read.into_iter().filter_map(move |anchor| {
                    held_together(doc, standing, [own, anchor], body, lists)
                }))
            })
            .flatten()
            .collect();
    let (together, open) = settled(mates);
    let with = |bodies: BTreeSet<VarId>| -> BTreeSet<VarId> {
        let held = together.iter().filter(|held| !held.is_disjoint(&bodies));
        held.flatten().copied().chain(bodies.clone()).collect()
    };
    let group = match the_one_meant(doc, body, become_of(doc, standing, body), body, lists) {
        Ok(now) => with(now),
        Err(several) => {
            let now: BTreeSet<VarId> = several.now.iter().copied().collect();
            match together.iter().find(|held| now.is_subset(held)) {
                Some(held) => held.clone(),
                None if together.iter().any(|held| !held.is_disjoint(&now))
                    || open.iter().any(|at| at.meets(&now)) =>
                {
                    return Err(several);
                }
                None => return Ok(BTreeSet::from([body])),
            }
        }
    };
    match open.into_iter().find(|at| at.meets(&group)) {
        Some(Open { several, .. }) => Err(several),
        None => Ok(group),
    }
}

/// The bodies in `space` mated to one of those `listed`, at any remove, as
/// their mates read them: not by what a feature made since of one listed.
fn mated_as_listed(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    space: VarId,
    listed: &BTreeSet<VarId>,
) -> BTreeSet<VarId> {
    let sides = |placement: RecipeNodeId| -> Vec<VarId> {
        let own = doc.output(placement, 0);
        let mates = doc
            .node(placement)
            .and_then(Node::bundle)
            .into_iter()
            .flatten();
        let read = mates
            .filter_map(|c| c.mate())
            .flat_map(|mate| anchors(doc, mate.to.read));
        let read: Vec<VarId> = read.filter_map(|var| drawn_as(doc, var)).collect();
        if read.is_empty() {
            return read;
        }
        own.into_iter().chain(read).collect()
    };
    let placements = doc.placements().into_iter();
    let mates: Vec<Vec<VarId>> = placements
        .filter(|&placement| doc.node_space(placement) == Some(space))
        .map(sides)
        .collect();
    let mut found = listed.clone();
    loop {
        let before = found.len();
        for sides in &mates {
            // A body that is listed as what it has become is met by that.
            let met = |side: &VarId| {
                found.contains(side) || !become_of(doc, standing, *side).is_disjoint(&found)
            };
            if sides.iter().any(met) {
                let others = sides.iter().filter(|side| !found.contains(side));
                let others: Vec<VarId> = others
                    .flat_map(|&side| become_of(doc, standing, side))
                    .collect();
                // Not what was made of one that is listed itself.
                let made: BTreeSet<VarId> = listed
                    .iter()
                    .flat_map(|&var| become_of(doc, standing, var))
                    .filter(|var| !listed.contains(var))
                    .collect();
                found.extend(others.into_iter().filter(|var| !made.contains(var)));
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// **A mate that reaches a body that has become several, which nothing
/// says one of.**
struct Open {
    /// The bodies it holds, whichever is meant.
    said: BTreeSet<VarId>,
    /// The question.
    several: Several,
}

impl Open {
    /// Whether it holds one of `bodies`, or may.
    fn meets(&self, bodies: &BTreeSet<VarId>) -> bool {
        !self.said.is_disjoint(bodies) || self.several.now.iter().any(|now| bodies.contains(now))
    }
}

/// **The bodies `mates` hold together, set by set, and the questions that
/// are left.** Which of several bodies a mate reaches is no question where
/// other mates hold all of them together: each answer is the same group.
fn settled(mut mates: Vec<(BTreeSet<VarId>, Vec<Several>)>) -> (Vec<BTreeSet<VarId>>, Vec<Open>) {
    let mut together: Vec<BTreeSet<VarId>> = Vec::new();
    loop {
        for (said, _) in &mates {
            let mut joined = said.clone();
            together.retain(|held| {
                let apart = held.is_disjoint(&joined);
                if !apart {
                    joined.extend(held);
                }
                apart
            });
            if !joined.is_empty() {
                together.push(joined);
            }
        }
        let mut answered = false;
        for (said, unsaid) in &mut mates {
            unsaid.retain(|several| {
                let one = together
                    .iter()
                    .any(|held| several.now.iter().all(|now| held.contains(now)));
                if one {
                    said.extend(&several.now);
                    answered = true;
                }
                !one
            });
        }
        if !answered {
            break;
        }
    }
    let open = mates
        .into_iter()
        .filter_map(|(said, unsaid)| {
            let several = unsaid.into_iter().next()?;
            Some(Open { said, several })
        })
        .collect();
    (together, open)
}

/// **The drawn bodies a mate between the two `sides` holds together, for
/// a click on `clicked`**, and what of them the click does not say.
///
/// A side is what it has become outside the features that took both. A
/// mate with a side that has nothing left there is inside that feature's
/// body, and is `None`. Where that feature took one member of a family,
/// the mate still holds the others: every body the family has become but
/// that feature's, with what the other side reaches, that feature's body
/// among it.
fn held_together(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    sides: [VarId; 2],
    clicked: VarId,
    lists: &[RecipeNodeId],
) -> Option<(BTreeSet<VarId>, Vec<Several>)> {
    let became = sides.map(|side| become_of(doc, standing, side));
    let shared = &became[0] & &became[1];
    // What each side has left of a family the shared body took members of.
    let others = became.each_ref().map(|side| -> BTreeSet<VarId> {
        side.difference(&shared)
            .map(|&body| become_of(doc, standing, body))
            .filter(|now| !now.is_disjoint(&shared))
            .flatten()
            .filter(|now| !shared.contains(now))
            .collect()
    });
    let took_members = others.iter().any(|others| !others.is_empty());
    let mut said = BTreeSet::new();
    let mut unsaid = Vec::new();
    if others.iter().all(|others| !others.is_empty()) {
        said.extend(&shared);
    }
    for ((side, now), others) in sides.into_iter().zip(became).zip(others) {
        let now = if took_members { now } else { &now - &shared };
        if now.is_empty() {
            return None;
        }
        if others.is_empty() {
            match the_one_meant(doc, side, now, clicked, lists) {
                Ok(now) => said.extend(now),
                Err(several) => unsaid.push(several),
            }
        } else {
            said.extend(others);
        }
    }
    Some((said, unsaid))
}

/// **The drawn body a mate on `var` reaches, for a click on `clicked`**,
/// `now` being what `var` has become: the one; where they are several, the
/// one clicked, else those one of the `⊔`s `lists` holds, whose list is
/// the group.
///
/// # Errors
///
/// [`Several`] where neither says which.
fn the_one_meant(
    doc: &Doc<ProfileProgram>,
    var: VarId,
    now: BTreeSet<VarId>,
    clicked: VarId,
    lists: &[RecipeNodeId],
) -> Result<BTreeSet<VarId>, Several> {
    if now.len() < 2 {
        return Ok(now);
    }
    if now.contains(&clicked) {
        return Ok(BTreeSet::from([clicked]));
    }
    let holding: Vec<(RecipeNodeId, BTreeSet<VarId>)> = lists
        .iter()
        .map(|&list| {
            let held = bodies_listed(doc, list)
                .into_iter()
                .filter_map(|var| drawn_as(doc, var))
                .filter(|held| now.contains(held))
                .collect();
            (list, held)
        })
        .filter(|(_, held): &(_, BTreeSet<VarId>)| !held.is_empty())
        .collect();
    let outer = outermost(doc, holding.iter().map(|&(list, _)| list).collect());
    match &outer[..] {
        [one] => Ok(holding
            .into_iter()
            .find_map(|(list, held)| (list == *one).then_some(held))
            .unwrap_or_default()),
        _ => Err(Several {
            was: var,
            now: now.into_iter().collect(),
            listed: None,
        }),
    }
}

/// **The bodies a mate's side stands on**, down the poses and frames it is
/// built from, to the first of each. One that stands on a datum stands on
/// no body.
fn anchors(doc: &Doc<ProfileProgram>, read: VarId) -> BTreeSet<VarId> {
    let mut found = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut next = doc.read_ports(read);
    while let Some((node, port)) = next.pop() {
        if !seen.insert((node, port)) || doc.node(node).is_some_and(Node::is_datum) {
            continue;
        }
        let read = doc.output(node, port).filter(|&var| is_a_body(doc, var));
        let stands = read.or_else(|| {
            doc.outputs(node)
                .into_iter()
                .find(|&var| is_a_body(doc, var))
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

/// **What features made of each member of the family `var`**, each result a
/// family keyed by the member's keys first, and maybe by its own after them
/// (a pattern): the drawn bodies that they have become, and the results. For a
/// click on `clicked`, as [`listed_as`] picks among versions; none where one of
/// `takers`, the features that read any of it, made something else.
///
/// # Errors
///
/// As [`listed_as`].
fn made_of_each(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    (var, clicked): (VarId, VarId),
    takers: Vec<RecipeNodeId>,
    of: (&BTreeSet<RecipeNodeId>, &BTreeSet<u32>),
) -> Result<(BTreeSet<VarId>, Vec<VarId>), Several> {
    let by_member = |&taker: &RecipeNodeId| made_by_member(doc, var, taker);
    if takers.is_empty() || !takers.iter().all(by_member) {
        return Ok(Default::default());
    }
    let became = listed_as(doc, standing, var, clicked, of)?;
    let mut now = BTreeSet::new();
    let mut made = Vec::new();
    for out in takers.into_iter().flat_map(|taker| doc.outputs(taker)) {
        let drawn = become_of(doc, standing, out);
        let drawn: BTreeSet<VarId> = drawn.intersection(&became).copied().collect();
        if is_a_body(doc, out) && !drawn.is_empty() {
            now.extend(drawn);
            made.push(out);
        }
    }
    Ok((now, made))
}

/// What `out`, made of member `at` of `body` or of the one body, has become
/// last for it: the bodies, each with the key of its member.
fn last_versions(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    (body, at): (VarId, u32),
    out: VarId,
) -> Vec<(VarId, Vec<u32>)> {
    let made = become_of(doc, standing, out).into_iter();
    made.flat_map(|made| {
        let count = crate::lists::member_count(doc, made);
        let of = move |of: &u32| {
            let of = material_of(doc, (made, *of));
            of.contains_key(&(body, at))
        };
        let of = (0..count.unwrap_or(1)).filter(of);
        let key = move |at| match count {
            Some(_) => said_key(member_key(doc, made, at).unwrap_or_default()),
            None => Vec::new(),
        };
        of.map(move |at| (made, key(at))).collect::<Vec<_>>()
    })
    .collect()
}

/// `key` as a refusal names a member by it.
fn said_key(key: Vec<i64>) -> Vec<u32> {
    let key = key.into_iter().map(|at| u32::try_from(at).ok());
    key.collect::<Option<_>>().unwrap_or_default()
}

/// Whether `taker` makes something of each member of the family `var`, keyed by
/// the member's keys first: a feature of each, or a pattern of the family.
fn made_by_member(doc: &Doc<ProfileProgram>, var: VarId, taker: RecipeNodeId) -> bool {
    let keys = |node| crate::world::members_of(doc, node);
    let own = doc.operation_of(var).and_then(keys).unwrap_or_default();
    keys(taker).is_some_and(|made| {
        let of_one = |key: &Vec<i64>| {
            let covers = |own: &Vec<i64>| pncad::document::key_covers(own, key, |a, b| a == b);
            own.iter().any(covers)
        };
        made.iter().all(of_one)
    })
}

/// The key of member `at` of the drawn family `body`.
fn member_key(doc: &Doc<ProfileProgram>, body: VarId, at: u32) -> Option<Vec<i64>> {
    let keys = crate::world::members_of(doc, doc.operation_of(body)?)?;
    keys.into_iter().nth(usize::try_from(at).ok()?)
}

/// **What a listed body has become**, for a click on `clicked`: every
/// drawn body made from it, a split's halves and what a feature left of
/// a family among them. Where two features each took the same material,
/// they made two versions of one body: the version clicked. What the features
/// `out` make is none, and of `var` only the
/// `members` that are listed count.
///
/// # Errors
///
/// [`Several`] where the click is on none of the versions.
fn listed_as(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
    clicked: VarId,
    (out, members): (&BTreeSet<RecipeNodeId>, &BTreeSet<u32>),
) -> Result<BTreeSet<VarId>, Several> {
    let mut drawn = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut next = vec![var];
    while let Some(at) = next.pop() {
        if !seen.insert(at) {
            continue;
        }
        let mut takers = takers(doc, standing, at);
        if !takers.iter().any(|(_, only)| only.is_none()) {
            drawn.insert(at);
        }
        takers.retain(|(taker, _)| !out.contains(taker));
        // Each version, by what it has become.
        let versions: Vec<(Option<BTreeSet<MemberAt>>, BTreeSet<VarId>)> = takers
            .into_iter()
            .map(|(taker, only)| {
                let now = doc
                    .outputs(taker)
                    .into_iter()
                    .filter(|&out| is_a_body(doc, out))
                    .flat_map(|out| become_of(doc, standing, out))
                    .collect();
                (only, now)
            })
            .collect();
        for (at_version, (only, now)) in versions.iter().enumerate() {
            let rivals = versions
                .iter()
                .enumerate()
                .filter(|(other, (theirs, made))| {
                    // Of the body listed, only the members that the entry has.
                    let listed =
                        |MemberAt(member): &MemberAt| at != var || members.contains(member);
                    let shared = match (only, theirs) {
                        (Some(only), Some(theirs)) => only.intersection(theirs).any(listed),
                        (Some(only), None) | (None, Some(only)) => only.iter().any(listed),
                        (None, None) => true,
                    };
                    *other != at_version && shared && made != now
                });
            let rivals: Vec<&BTreeSet<VarId>> = rivals.map(|(_, (_, made))| made).collect();
            if rivals.is_empty() || now.contains(&clicked) {
                drawn.extend(now);
            } else if !rivals.iter().any(|made| made.contains(&clicked)) {
                let now: Vec<VarId> = become_of(doc, standing, at).into_iter().collect();
                return Err(Several {
                    was: at,
                    listed: Some(Versions {
                        member: None,
                        now: now.iter().map(|&now| (now, Vec::new())).collect(),
                    }),
                    now,
                });
            }
        }
    }
    Ok(drawn)
}

/// The features in `var`'s space with a value that read it as a body,
/// each with the members it takes where it takes some alone: a pattern
/// among them, whose first member stands where the body does. A `⊔` and
/// any other placement leave the body the one it is.
fn takers(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
) -> Vec<(RecipeNodeId, Option<BTreeSet<MemberAt>>)> {
    let Some((node, port)) = doc.defined_by(var) else {
        return Vec::new();
    };
    let split = matches!(doc.node(node), Some(Node::Split { .. }));
    let family =
        crate::world::members_of(doc, node).and_then(|members| u32::try_from(members.len()).ok());
    doc.ids()
        .into_iter()
        .filter(|&id| !standing.lacks(id) && doc.node_space(id) == doc.space_of(var))
        .filter(|&id| {
            // A mirror's image is a body beside the one it is of.
            let beside = |held: &_| matches!(held, Node::Assemble { .. } | Node::Mirror { .. });
            doc.node(id)
                .is_some_and(|held| !held.makes_a_copy() && !beside(held))
        })
        .flat_map(|id| {
            crate::world::takes(doc, id)
                .into_iter()
                .filter(|&(at, _)| at == node)
                .filter_map(move |(_, covers)| match covers {
                    covers if split => {
                        let taken = crate::world::halves_covered(&covers, port, family)?;
                        Some((id, taken))
                    }
                    covers => {
                        let some = family.filter(|_| covers != Covers::all());
                        // Of a family that is no split's, each body is a member.
                        let members = some
                            .map(|count| covers.within(count).into_iter().map(MemberAt).collect());
                        Some((id, members))
                    }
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
/// holds one, and that one.
fn copy_of_an_earlier_body(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    space: VarId,
    mated: &BTreeSet<VarId>,
) -> Option<(RecipeNodeId, RecipeNodeId)> {
    doc.placements().into_iter().find_map(|copy| {
        if doc.node_space(copy) != Some(VarId::WORLD) {
            return None;
        }
        let was = doc.through_sources(doc.copied_read(copy)?).read;
        if doc.space_of(was) != Some(space) {
            return None;
        }
        // A copy of one member of a family that is what it was is a copy of
        // no earlier body.
        let now = become_of(doc, standing, was)
            .into_iter()
            .find(|now| mated.contains(now) && *now != was)?;
        Some((copy, doc.operation_of(now)?))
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
            pieces.push(Member {
                read,
                of: OfFamily::AllBut(Vec::new()),
            });
        }
    }
    if !pieces.is_empty() {
        return pieces;
    }
    vec![Member {
        read: var,
        of: OfFamily::AllBut(elsewhere_keys(doc, standing, var)),
    }]
}

/// As much of `var` as is `asked` for, as a group lists it: nothing for a
/// member that the family does not have.
fn one_asked(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
    asked: Asked,
) -> Vec<Member> {
    let (Asked::Member(at) | Asked::Shown(at)) = asked else {
        return members_of(doc, standing, var, &[]);
    };
    let family = doc.operation_of(var);
    let keys = family.and_then(|family| crate::world::members_of(doc, family));
    let key = keys.and_then(|keys| keys.into_iter().nth(usize::try_from(at).ok()?));
    let only = |key| Member {
        read: var,
        of: OfFamily::Only(key),
    };
    key.map(only).into_iter().collect()
}

/// **The member of the family `body` that the `⊔` `list` shows, where it
/// shows that one alone**: what an add of one member places, where the family
/// cannot come into the world itself.
fn the_one_member(doc: &Doc<ProfileProgram>, list: RecipeNodeId, body: VarId) -> Option<u32> {
    let entries = crate::lists::entries(doc, list);
    let alone = entries
        .iter()
        .all(|entry| drawn_as(doc, entry.var()) == Some(body));
    let listed = listed_by_list(doc, list, body).filter(|listed| alone && !listed.gone)?;
    match listed.members {
        Some((count, shown)) if count > 1 => match Vec::from_iter(shown)[..] {
            [at] => Some(at),
            _ => None,
        },
        _ => None,
    }
}

/// **The world's copies of single members of the family `var`**, which
/// stands outside the world, each with the member's place
/// ([`crate::lists::member_copied`]).
pub(crate) fn member_copies(doc: &Doc<ProfileProgram>, var: VarId) -> Vec<(VarId, u32)> {
    if doc.space_of(var) == Some(VarId::WORLD) || !crate::lists::is_a_family(doc, var) {
        return Vec::new();
    }
    doc.placements_of_var(var)
        .into_iter()
        .filter_map(|placement| {
            let copy = crate::world::world_copy(doc, placement)?;
            // A pattern of one member is no copy of it alone.
            let of = crate::lists::member_copied(doc, var, placement)?;
            (!crate::lists::is_a_family(doc, copy)).then_some((copy, of))
        })
        .collect()
}

/// **The members of the family `var` that a family of copies in the world has
/// where they stand**, each by its place, with that family and the copy's
/// place in it: a pattern of the family has them, and a pattern of that, at any
/// depth ([`stand_in_for`]). Those that `product` lists, or every one where
/// that is `None`.
pub(crate) fn repeated_in_world(
    doc: &Doc<ProfileProgram>,
    product: Option<&[crate::lists::Entry]>,
    var: VarId,
) -> Vec<(u32, (VarId, u32))> {
    let mut found = Vec::new();
    // Each family of copies on the way, with the members of `var` that its
    // own stand in for.
    let mut next = vec![(var, None::<BTreeMap<u32, u32>>)];
    while let Some((family, of)) = next.pop() {
        for (copy, stand_in) in stand_in_for(doc, family) {
            let of_var: BTreeMap<u32, u32> = stand_in
                .into_iter()
                .filter_map(|(at, member)| match &of {
                    None => Some((at, member)),
                    Some(of) => Some((at, *of.get(&member)?)),
                })
                .collect();
            if doc.space_of(copy) == Some(VarId::WORLD) {
                // How many of its members the product lists, none for a
                // family that it does not list.
                let shown = match product {
                    None => None,
                    Some(product) => {
                        let listed = listed_by(doc, product, copy);
                        Some(
                            listed
                                .and_then(|listed| listed.members)
                                .map(|(_, shown)| shown),
                        )
                    }
                };
                let lists = |at: &u32| match &shown {
                    None => true,
                    Some(shown) => shown.as_ref().is_some_and(|shown| shown.contains(at)),
                };
                let listed = of_var.iter().filter(|(at, _)| lists(at));
                found.extend(listed.map(|(&at, &member)| (member, (copy, at))));
            }
            next.push((copy, Some(of_var)));
        }
    }
    found
}

/// **Each family of copies of the members of the family `var`, with those of
/// its copies that stand in for a member**, by their places: the copy's, and
/// the member's.
///
/// In the space that the members stand in, a copy stands in for one where it
/// stands on it: every number of its placement is zero there, as the first of
/// what the pattern tool writes. One that is mated, or moved by a number typed
/// later, is not known to. In another space every place is new, and the copy
/// that counts is the first of the pattern's own index.
fn stand_in_for(doc: &Doc<ProfileProgram>, var: VarId) -> Vec<(VarId, BTreeMap<u32, u32>)> {
    let Some(family) = (doc.operation_of(doc.through_sources(var).read))
        .filter(|_| crate::lists::is_a_family(doc, var))
    else {
        return Vec::new();
    };
    let rank = |node| doc.node_reach(node).chain().map_or(0, <[VarId]>::len);
    let of_copy = |placement: RecipeNodeId| {
        let copy = doc.output(placement, 0)?;
        let node = doc.node(placement)?;
        let Node::Place { source, .. } = node else {
            return None;
        };
        let through = doc.through_sources(source.read);
        let at = if source.is_indexed() {
            &source.at[..]
        } else {
            &through.at[..]
        };
        let of = crate::world::members_read(doc, placement, family, at)?;
        let here = doc.space_of(copy) == doc.space_of(var);
        let chain = doc.node_reach(placement);
        let chain = chain.chain()?;
        let own = rank(family);
        let counts = |member: &pncad::document::MemberEnv<f64>| {
            if here {
                let bundle = node.bundle().unwrap_or_default();
                bundle.iter().all(|c| is_zero(doc, c, &member.env))
            } else {
                member.at.iter().skip(own).all(|&at| at == 0)
            }
        };
        let members = doc.member_envs::<f64>(chain);
        let stand_in = (0u32..)
            .zip(members)
            .zip(of)
            .filter_map(|((at, member), of)| {
                let member = member.ok()?;
                counts(&member).then_some((at, of))
            });
        Some((copy, stand_in.collect()))
    };
    let placements = doc.placements_of_var(var).into_iter();
    placements
        .filter(|&placement| rank(placement) > 0)
        .filter_map(of_copy)
        .collect()
}

/// Whether the constraint `c` of a placement moves nothing by itself: a value
/// that is zero in `env`, whichever way it slides or spins.
fn is_zero(
    doc: &Doc<ProfileProgram>,
    c: &pncad::document::Constraint,
    env: &pncad::document::VarEnv<f64>,
) -> bool {
    c.value().is_some_and(|value| {
        let dimension = doc.var(value.by).and_then(|by| by.kind().dimension());
        let by =
            dimension.map(|dimension| pncad::document::eval_var::<f64>(value.by, dimension, env));
        matches!(by, Some(Ok(by)) if by == 0.0)
    })
}

/// **A body of the world that is member `at` of the family `body` and
/// nothing else**: a copy of it, or one of a `⊔` that shows it alone. The
/// one that `product` lists, where it lists one.
pub(crate) fn world_body_of_member(
    doc: &Doc<ProfileProgram>,
    product: &[crate::lists::Entry],
    (body, at): (VarId, u32),
) -> Option<VarId> {
    let copies = member_copies(doc, body).into_iter();
    let copies = copies.filter(|&(_, of)| of == at).map(|(copy, _)| copy);
    let space = doc.space_of(body)?;
    let lists = lists_in(doc, space).into_iter();
    let lists = lists.filter(|&list| the_one_member(doc, list, body) == Some(at));
    let of_lists = lists.flat_map(|list| {
        // A copy of a list that lists this one may show more.
        let own = doc.outputs(list).into_iter();
        own.flat_map(|own| doc.placements_of_var(own))
            .filter_map(|copy| crate::world::world_copy(doc, copy))
    });
    let copies: Vec<VarId> = copies.chain(of_lists).collect();
    let listed = |copy: &&VarId| listed_by(doc, product, **copy).is_some();
    copies.iter().find(listed).or(copies.first()).copied()
}

/// **The members of the family `var` that features have taken alone**, by
/// their place in it.
pub(crate) fn members_taken(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
) -> BTreeSet<u32> {
    takers(doc, standing, var)
        .into_iter()
        .filter_map(|(_, only)| only)
        .flatten()
        .map(|MemberAt(member)| member)
        .collect()
}

/// **The members of the family `var` that the product shows, or may, by
/// another body**: those that a feature has taken alone
/// ([`members_taken`]), those that a pattern of the family has in the product
/// ([`repeated_in_world`]), and, of a family outside the world, those with a
/// copy there that the product lists or a feature has taken. An add of the
/// family leaves them out.
pub(crate) fn stand_elsewhere(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
) -> BTreeSet<u32> {
    let mut out = members_taken(doc, standing, var);
    let product = crate::world::product_reads(doc);
    let copies = member_copies(doc, var).into_iter().filter(|&(copy, _)| {
        product
            .iter()
            .any(|&held| crate::world::same_body(doc, held, copy))
            || !takers(doc, standing, copy).is_empty()
    });
    out.extend(copies.map(|(_, at)| at));
    let listed = crate::lists::of_the_product(doc);
    let repeated = repeated_in_world(doc, Some(&listed), var).into_iter();
    out.extend(repeated.map(|(at, _)| at));
    out
}

/// **How lists show a member** ([`Shows`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum How {
    /// By what a feature made of it.
    Made,
    /// Itself: listed, or by a copy of it or a pattern's copy that stands on
    /// it.
    Itself,
}

/// **What lists show of a body, member by member**: the one answer that each
/// door, its words and its advice are read from. The lists are the product's
/// own and each `⊔` that it has a copy of.
pub(crate) struct Shows<'a> {
    doc: &'a Doc<ProfileProgram>,
    standing: &'a RunStanding,
    lists: Vec<(RecipeNodeId, Vec<crate::lists::Entry>)>,
    /// What is shown beside those, member by member, as a group has it.
    members: BTreeSet<(VarId, u32)>,
    /// What is answered already.
    known: RefCell<BTreeMap<VarId, BTreeMap<u32, How>>>,
}

impl<'a> Shows<'a> {
    /// What the product shows, whose entries are `product`: by its own list,
    /// and by every `⊔` that it has a copy of.
    pub(crate) fn by_the_product(
        doc: &'a Doc<ProfileProgram>,
        standing: &'a RunStanding,
        product: &[crate::lists::Entry],
    ) -> Self {
        let own = crate::world::products_own_list(doc);
        let held = |list: RecipeNodeId| {
            let mut copies = copies_in_world(doc, list).into_iter();
            copies.any(|copy| product.iter().any(|entry| entry.var() == copy))
        };
        let groups = doc.ids().into_iter().filter(|&id| {
            let list = matches!(doc.node(id), Some(Node::Assemble { .. }));
            list && Some(id) != own && held(id)
        });
        let groups = groups.map(|list| (list, crate::lists::entries(doc, list)));
        Self {
            doc,
            standing,
            lists: std::iter::once((RecipeNodeId::WORLD, product.to_vec()))
                .chain(groups)
                .collect(),
            members: BTreeSet::new(),
            known: RefCell::default(),
        }
    }

    /// What is shown where `members` are, of drawn bodies.
    fn by_members(
        doc: &'a Doc<ProfileProgram>,
        standing: &'a RunStanding,
        members: &BTreeSet<(VarId, u32)>,
    ) -> Self {
        Self {
            doc,
            standing,
            lists: Vec::new(),
            members: members.clone(),
            known: RefCell::default(),
        }
    }

    /// The members of `var` that these lists show, by their place, and how; of
    /// one body, 0.
    pub(crate) fn of(&self, var: VarId) -> BTreeMap<u32, How> {
        if let Some(shown) = self.known.borrow().get(&var) {
            return shown.clone();
        }
        // Nothing is made of itself: a read met again on the way adds nothing.
        self.known.borrow_mut().insert(var, BTreeMap::new());
        let mut found: BTreeMap<u32, How> = BTreeMap::new();
        for (at, how) in self.found(var) {
            let held = found.entry(at).or_insert(how);
            *held = how.max(*held);
        }
        self.known.borrow_mut().insert(var, found.clone());
        found
    }

    /// The node `at`, as a refusal names it.
    pub(crate) fn spoken(&self, at: RecipeNodeId) -> pncad::document::SpokenNode {
        self.doc.spoken(at)
    }

    /// Whether they show member `at` of `var` itself.
    pub(crate) fn itself(&self, var: VarId, at: u32) -> bool {
        self.of(var).get(&at) == Some(&How::Itself)
    }

    /// [`Self::of`], a member once for each way that it is shown.
    fn found(&self, var: VarId) -> Vec<(u32, How)> {
        let doc = self.doc;
        let count = crate::lists::member_count(doc, var);
        let listed = self.listed(var).into_iter();
        let mut found: Vec<(u32, How)> = listed.map(|at| (at, How::Itself)).collect();
        for (copy, at) in member_copies(doc, var) {
            found.extend(self.of(copy).into_values().map(|how| (at, how)));
        }
        if doc.space_of(var) != Some(VarId::WORLD) {
            for copy in crate::world::world_copies_of_read(doc, &Operand::Var(var)) {
                let shown = self.of(copy);
                if crate::lists::member_count(doc, copy) == count {
                    found.extend(shown);
                } else if count.is_none() {
                    // The first of a pattern of the one body.
                    found.extend(shown.get(&0).map(|&how| (0, how)));
                }
            }
        }
        for (copies, stand_in) in stand_in_for(doc, var) {
            let shown = self.of(copies);
            let on = stand_in.into_iter();
            found.extend(on.filter_map(|(at, member)| Some((member, *shown.get(&at)?))));
        }
        for (taker, only) in takers(doc, self.standing, var) {
            let copies = doc.node(taker).is_some_and(Node::makes_a_copy);
            // The copies of a family are read above, and what is made of all of
            // it as one stands for none of its members.
            if count.is_some() && (copies || only.is_none()) {
                continue;
            }
            for out in bodies_out(doc, taker) {
                let shown = self.of(out);
                if copies {
                    // Of one body, the first copy stands on it.
                    found.extend(shown.get(&0).map(|&how| (0, how)));
                    continue;
                }
                for &at in shown.keys() {
                    let made = members_made_into(doc, (var, only.as_ref()), (out, at));
                    let cut = cut_with(doc, taker, var);
                    let made = made.into_iter().filter(|at| !cut.contains(at));
                    found.extend(made.map(|at| (at, How::Made)));
                }
            }
        }
        found
    }

    /// The members of `var` that an entry of theirs shows, by their place; of
    /// one body, 0.
    fn listed(&self, var: VarId) -> BTreeSet<u32> {
        let doc = self.doc;
        let drawn = drawn_as(doc, var);
        let of_it = self.members.iter().filter(|(of, _)| Some(*of) == drawn);
        let mut found: BTreeSet<u32> = of_it.map(|&(_, at)| at).collect();
        for (list, entries) in &self.lists {
            let is_it = |held| reads_alike(doc, *list, held, var);
            match crate::lists::members_shown(doc, (*list, entries), var, &is_it) {
                Some((_, shown)) => found.extend(shown),
                None if entries.iter().any(|entry| is_it(entry.var())) => {
                    found.insert(0);
                }
                None => {}
            }
        }
        found
    }

    /// The pattern that has a copy that they show and that stands on member
    /// `at` of `var`.
    fn copies_on(&self, var: VarId, at: u32) -> Option<VarId> {
        let stand_in = stand_in_for(self.doc, var).into_iter();
        let mut on = stand_in.filter(|(copies, on)| {
            let shown = self.of(*copies);
            let itself = |copy: &u32| shown.get(copy) == Some(&How::Itself);
            on.iter().any(|(copy, &of)| of == at && itself(copy))
        });
        on.next().map(|(copies, _)| copies)
    }

    /// The node to name for member `at` of `var`, of the lists of the product:
    /// the pattern by which they show it, where no entry of theirs is of it; or
    /// the body of the world that is it and nothing else.
    pub(crate) fn shown_by(&self, var: VarId, at: u32) -> Option<RecipeNodeId> {
        let doc = self.doc;
        let listed = self.listed(var).contains(&at);
        let pattern = self.copies_on(var, at).filter(|_| !listed);
        let alone = || {
            let (_, product) = self.lists.first()?;
            let copy = world_body_of_member(doc, product, (var, at))?;
            let has = product.iter().any(|entry| entry.var() == copy);
            has.then_some(copy)
        };
        doc.operation_of(pattern.or_else(alone)?)
    }

    /// Whether they show a body where member `at` of `var` stands: itself, or
    /// what it is a pattern's copy of and stands on.
    pub(crate) fn stands(&self, var: VarId, at: u32) -> bool {
        if self.itself(var, at) {
            return true;
        }
        stands_on(self.doc, (var, at)).is_some_and(|(of, at)| self.stands(of, at))
    }
}

/// The members of the family `var` that the feature `node` only cuts with: they
/// are in nothing that it makes. 0 for one body.
fn cut_with(doc: &Doc<ProfileProgram>, node: RecipeNodeId, var: VarId) -> BTreeSet<u32> {
    let of = doc.operation_of(var);
    let count = crate::lists::member_count(doc, var).unwrap_or(1);
    let members = |reads: Vec<ReadBody>| -> BTreeSet<u32> {
        let reads = reads.into_iter().filter(|read| Some(read.node) == of);
        let reads: Vec<ReadBody> = reads.collect();
        let has = |at: &u32| {
            let mut reads = reads.iter();
            reads.any(|read| !read.bodies_of(doc, MemberAt(*at)).is_empty())
        };
        (0..count).filter(has).collect()
    };
    let cut = members(crate::world::cut_by(doc, node));
    if cut.is_empty() {
        return cut;
    }
    let kept = members(crate::world::made_of(doc, node));
    cut.difference(&kept).copied().collect()
}

/// The bodies that the feature `node` makes.
fn bodies_out(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<VarId> {
    let outputs = doc.outputs(node).into_iter();
    outputs.filter(|&out| is_a_body(doc, out)).collect()
}

/// The members of `var` that member `at` of `out`, made by a feature that
/// takes `only` of them, was made of: the one, for a feature of each member;
/// else every one that the feature takes. 0 where `var` is one body.
fn members_made_into(
    doc: &Doc<ProfileProgram>,
    (var, only): (VarId, Option<&BTreeSet<MemberAt>>),
    (out, at): (VarId, u32),
) -> BTreeSet<u32> {
    let Some(count) = crate::lists::member_count(doc, var) else {
        return BTreeSet::from([0]);
    };
    let of_one = member_key(doc, out, at).and_then(|key| {
        let own = crate::world::members_of(doc, doc.operation_of(var)?)?;
        let covers = |own: &Vec<i64>| pncad::document::key_covers(own, &key, |a, b| a == b);
        u32::try_from(own.iter().position(covers)?).ok()
    });
    match (of_one, only) {
        (Some(one), _) => BTreeSet::from([one]),
        (None, Some(only)) => only.iter().map(|&MemberAt(at)| at).collect(),
        (None, None) => (0..count).collect(),
    }
}

/// **What has the members of the family `var` that the product shows nothing
/// of**, `shows` being what it shows: those members, and the bodies that
/// features made of them, the last made of each. `None` where the product
/// shows something of each member, or where no feature has one that it does
/// not.
pub(crate) fn used_outside_the_product(shows: &Shows<'_>, var: VarId) -> Option<UsedOutside> {
    let (doc, standing) = (shows.doc, shows.standing);
    let var = drawn_as(doc, var)?;
    let count = crate::lists::member_count(doc, var)?;
    let shown = shows.of(var);
    let mut used: BTreeSet<u32> = BTreeSet::new();
    let mut by: Vec<(VarId, BTreeSet<u32>)> = Vec::new();
    let mut cut: Vec<(VarId, BTreeSet<u32>)> = Vec::new();
    let mut doubles = false;
    let mut stands = false;
    let add = |to: &mut Vec<(VarId, BTreeSet<u32>)>, var: VarId, at: Option<u32>| match to
        .iter_mut()
        .find(|(held, _)| *held == var)
    {
        Some((_, all)) => all.extend(at),
        None => to.push((var, at.into_iter().collect())),
    };
    for at in (0..count).filter(|at| !shown.contains_key(at)) {
        let mut last = last_made_of(doc, standing, var, at);
        if last.is_empty() {
            // By its copy in the world.
            let copies = member_copies(doc, var).into_iter();
            let mut copies = copies.filter(|&(_, of)| of == at);
            let of_copy = copies.find_map(|(copy, _)| {
                let last = last_made_of(doc, standing, copy, 0);
                (!last.is_empty()).then_some(last)
            });
            let of_copy = of_copy.into_iter().flatten();
            last.extend(of_copy.map(|(out, made, _)| (out, made, BTreeSet::from([at]))));
        }
        if last.is_empty() {
            let tool = takers(doc, standing, var).into_iter().map(|(node, _)| node);
            let tool = { tool }.find(|&node| cut_with(doc, node, var).contains(&at));
            if let Some(out) = tool.and_then(|node| bodies_out(doc, node).into_iter().next()) {
                add(&mut cut, out, Some(at));
            }
            continue;
        }
        used.insert(at);
        stands |= shows.stands(var, at);
        for (out, made, with) in last {
            let mut with = with.iter();
            doubles |= with.any(|&with| shown.contains_key(&with) || shows.stands(var, with));
            add(&mut by, out, made);
        }
    }
    if by.is_empty() && cut.is_empty() {
        return None;
    }
    let whole = |var: VarId, some: &BTreeSet<u32>| {
        crate::lists::member_count(doc, var)
            .is_none_or(|count| (0..count).all(|at| some.contains(&at)))
    };
    let keys_of = |var: VarId, some: &BTreeSet<u32>| -> Vec<Vec<u32>> {
        let key = |&at: &u32| {
            let key = member_key(doc, var, at)?.into_iter();
            key.map(|at| u32::try_from(at).ok()).collect()
        };
        some.iter().filter_map(key).collect()
    };
    let keys = |var: VarId, some: &BTreeSet<u32>| {
        let some = Some(some).filter(|some| !whole(var, some));
        some.map_or_else(Vec::new, |some| keys_of(var, some))
    };
    let made = by.iter().map(|(out, made)| (*out, keys(*out, made)));
    Some(UsedOutside {
        family: var,
        members: keys(var, &used),
        by: made.collect(),
        doubles,
        stands,
        cut: cut
            .iter()
            .map(|(out, of)| (*out, keys_of(var, of)))
            .collect(),
    })
}

/// [`used_outside_the_product`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedOutside {
    /// The family.
    pub family: VarId,
    /// The members that something is made of, by their index values; none for
    /// every one.
    pub members: Vec<Vec<u32>>,
    /// The bodies made of them, and which members of each; none for all of it.
    pub by: Vec<(VarId, Vec<Vec<u32>>)>,
    /// Whether one of those has a member too that the product shows, so that
    /// an add of it has that one there twice.
    pub doubles: bool,
    /// Whether one of the members stands on a body that the product shows, as
    /// the first copies of a pattern do: an add of that member has it there
    /// twice too.
    pub stands: bool,
    /// The members that are in nothing made of them, by what they only cut.
    pub cut: Vec<(VarId, Vec<Vec<u32>>)>,
}

/// The bodies that features made last of member `at` of the family `var`, or of
/// the one body `var`: each with its member, and with the members of `var` that
/// it has. Of two features that each have it, the first.
fn last_made_of(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
    at: u32,
) -> Vec<(VarId, Option<u32>, BTreeSet<u32>)> {
    let family = crate::lists::is_a_family(doc, var);
    let all = takers(doc, standing, var);
    let took = all.clone().into_iter().find(|(taker, only)| {
        let has = (only.as_ref()).map_or(!family, |only| only.contains(&MemberAt(at)));
        let cut = cut_with(doc, *taker, var).contains(&at);
        has && !cut && !doc.node(*taker).is_some_and(Node::makes_a_copy)
    });
    let Some((taker, _)) = took else {
        return Vec::new();
    };
    // Each member that it takes, by any of its seats.
    let seats = all.into_iter().filter(|(other, _)| *other == taker);
    let cut = cut_with(doc, taker, var);
    let only: BTreeSet<MemberAt> = seats
        .filter_map(|(_, only)| only)
        .flatten()
        .filter(|MemberAt(at)| !cut.contains(at))
        .collect();
    let only = family.then_some(only);
    let mut found = Vec::new();
    for out in bodies_out(doc, taker) {
        let members = match crate::lists::member_count(doc, out) {
            Some(count) => (0..count).map(Some).collect(),
            None => vec![None],
        };
        for made in members {
            let with = members_made_into(doc, (var, only.as_ref()), (out, made.unwrap_or(0)));
            if with.contains(&at) {
                let last = last_made_of(doc, standing, out, made.unwrap_or(0));
                if last.is_empty() {
                    found.push((out, made, with));
                } else {
                    let of_these = last.into_iter();
                    found.extend(of_these.map(|(out, made, _)| (out, made, with.clone())));
                }
            }
        }
    }
    found
}

/// [`stand_elsewhere`], by their index values: what a list that shows the
/// family leaves out.
pub(crate) fn elsewhere_keys(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    var: VarId,
) -> Vec<Vec<i64>> {
    let taken = stand_elsewhere(doc, standing, var);
    let members = doc
        .operation_of(var)
        .filter(|_| !taken.is_empty())
        .and_then(|family| crate::world::members_of(doc, family));
    (0u32..)
        .zip(members.unwrap_or_default())
        .filter(|(at, _)| taken.contains(at))
        .map(|(_, values)| values)
        .collect()
}

/// Whether `var` holds a body or a family of them.
fn is_a_body(doc: &Doc<ProfileProgram>, var: VarId) -> bool {
    doc.var(var)
        .is_some_and(|held| matches!(held.kind(), VarKind::Body | VarKind::Bodies))
}
