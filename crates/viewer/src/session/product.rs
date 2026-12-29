//! **The product's door**: how a body comes into what the document
//! makes, how it is taken out, and whether an act that answers a
//! failure clears it.
//!
//! Every act here is staged on a scratch copy of the committed document
//! before it is recorded ([`Bench::staged`]), so the control that
//! offers one asks the act itself whether it lands
//! ([`DocSession::lands`]) and what it leaves ([`DocSession::clears`]).
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::borrow::Cow;
use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

use pncad::document::{
    Bodies, BodyRead, CancelToken, Doc, DocEdit, EditError, EvalOptions, Evaluation, Formula,
    KeptResults, Moved, Node, NodeErrorKind, Operand, OperandSlot, PathSweepRefusal,
    ProductErrorKind, ProfileProgram, RecipeNodeId, Recorded, Recording, SlotId, Speaker, VarDef,
    VarId, product_recorded,
};
use pncad::geom_core::Tol;
use pncad::prelude::{RoleSeg, StableName};
use pncad::select::{Level, ReadIn};

use super::{
    Current, DocSession, OpOutcome, PlaceTarget, Refusal, Relation, SessionOp, Takeover, retarget,
    select,
};
use crate::evalseam::{Trial, TrialRequest, TrialService};
use crate::generation::{Moment, RunMemo};
use crate::group::{
    self, Asked, Brings, Group, InWorld, Listed, NoOnePress, Replaced, Rewrite, Shows,
};
use crate::lists::{self, Entry};
use crate::loftmatch::{self, Blames, Refused};
use crate::nodes::{Settled, Waits};
use crate::recourse::{
    Answered, Answers, Bend, BendAsked, BendLeaves, BodyAsked, Found, ProductAct, Question,
    bend_label,
};
use crate::world::{self, RunStanding};

/// **An act staged on a scratch document**, not yet recorded.
pub(super) struct Staged {
    pub(super) recorded: Recorded<ProfileProgram>,
    moved: Moved,
    seed: Option<pncad::document::Answered>,
}

/// Where along its path a sweep is refused, as the drawn leg: the arc that
/// bends too tightly, or the leg that a corner leads into.
fn refused_leg(kind: &NodeErrorKind) -> Option<usize> {
    match kind {
        NodeErrorKind::PathSweep(PathSweepRefusal::Corner { after, .. }) => Some(after + 1),
        NodeErrorKind::PathSweep(PathSweepRefusal::Bend { leg, .. }) => Some(*leg),
        _ => None,
    }
}

/// **The failures a person sees in a document and its run**: each node's
/// own, the product's, and the bodies nothing uses. Every act tried before
/// it is offered is judged by this one list ([`Bench::leaves_clear`],
/// [`DocSession::raised`]).
pub(super) struct Faults {
    nodes: BTreeSet<RecipeNodeId>,
    product: Option<ProductErrorKind>,
    unused: BTreeSet<RecipeNodeId>,
}

impl Faults {
    /// Those of a scratch document `ev` answers, its product gathered to
    /// ask.
    pub(super) fn of(doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>, tol: Tol) -> Self {
        // standing-read: admitted — a scratch run's product, asked for its kind of refusal
        // alone and drawn nowhere.
        let product = product_recorded(doc, ev, tol).err().map(|e| e.kind());
        Self::landed(doc, ev, product)
    }

    /// Those of a landed document, `product` being how its gather failed.
    pub(super) fn landed(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        product: Option<ProductErrorKind>,
    ) -> Self {
        Self {
            nodes: doc
                .ids()
                .into_iter()
                // failure-read: admitted — asks only which nodes of a run fail of themselves,
                // and says none of their failures.
                .filter(|&id| crate::nodes::own_error(id, ev).is_some())
                .collect(),
            product,
            unused: doc
                .unused()
                .operations
                .into_iter()
                // An emptied space a person made draws nothing.
                .filter(|&id| world::body_read(doc, id, Some(0)).is_some())
                .collect(),
        }
    }

    /// Whether the product fails on a node it reads.
    fn product_reads_a_failure(&self) -> bool {
        matches!(
            self.product,
            Some(ProductErrorKind::ReadFailed | ProductErrorKind::ReadPoisoned)
        )
    }

    /// The failures here that `was` does not have. A product that failed
    /// before and now reads a node that fails raises none: that node's
    /// failure is the one.
    pub(super) fn raised_since(&self, was: &Self) -> crate::placement::Raised {
        let explained = was.product.is_some() && self.product_reads_a_failure();
        crate::placement::Raised {
            nodes: self.nodes.difference(&was.nodes).copied().collect(),
            product: self.product.is_some() && self.product != was.product && !explained,
            unused: self.unused.difference(&was.unused).copied().collect(),
        }
    }
}

/// **Which branch of the product door a body takes**
/// (`crates/viewer/README.md`, *A body reaches the product through one
/// door*).
#[derive(Debug)]
enum Door {
    /// A body in the world, or the copy of it standing there already:
    /// added to the slot as it is.
    Add(VarId),
    /// A placement's copy in another space that nothing there reads
    /// ([`world::movable_into_world`]): its placement re-targeted into
    /// the world.
    IntoWorld {
        /// The placement.
        placement: RecipeNodeId,
        /// Its copy.
        copy: VarId,
    },
    /// A body mated to others: the group as one body, placed once.
    Group(Box<Group>),
    /// Any other body: placed into the world by the identity bundle.
    Place(VarId),
    /// One member of a family: an entry of that member, once the placement
    /// that makes the family is in the world.
    Member {
        /// The family.
        family: VarId,
        /// The member's place.
        at: u32,
        /// The placement to move there, for a family outside the world.
        moves: Option<RecipeNodeId>,
    },
}

impl Door {
    /// The branch the body `read` names takes in `doc`, `product` what
    /// the product lists.
    ///
    /// **It is of what is `asked` for**: one member of a family, or all of
    /// it that nothing else shows, and what it answers brings that.
    ///
    /// **A body joins the product once.** Where the product reads it in
    /// the world, or a world copy of it, the door refuses
    /// [`Refusal::InTheProduct`] naming that copy. A read of it from
    /// outside the world is what the branch replaces. Where the world
    /// holds a copy of it the product does not read, that copy is added
    /// rather than another stacked on it.
    fn of(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        product: &[Entry],
        asked: (VarId, Asked),
    ) -> Result<Self, Refusal> {
        Self::of_listed(doc, standing, product, asked, false)
    }

    /// [`Self::of`]; or, where `listed`, for a press whose list has what is
    /// asked for already, as [`brought_back`] wrote it: the branch that brings
    /// the group in as it is then.
    fn of_listed(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        product: &[Entry],
        (read, asked): (VarId, Asked),
        listed: bool,
    ) -> Result<Self, Refusal> {
        let not_a_body = || Refusal::NotABodyRead {
            read: Box::new(Operand::Var(read)),
        };
        let through = doc.through_sources(read);
        let body = if through.is_member() {
            read
        } else {
            through.read
        };
        let node = doc.operation_of(body).ok_or_else(not_a_body)?;
        let reads = reads_of(product);
        // By an entry of its own, and not by a group's.
        let in_product = |var: VarId| {
            group::listed_by(doc, product, var).is_some_and(|listed| listed.group().is_none())
        };
        let shows = Shows::by_the_product(doc, standing, product);
        let already = |node| Err(there(&shows, (read, asked), node));
        let member = match asked {
            Asked::Member(at) if lists::is_a_family(doc, body) => Some(at),
            _ => None,
        };
        // Of a family there is nothing to add where the product shows
        // something of each member, and none to add as it is where features
        // have every one.
        let every = |some: &dyn Fn(&u32) -> bool| {
            let count = lists::member_count(doc, body).filter(|_| asked == Asked::Whole);
            count.is_some_and(|count| (0..count).all(|at| some(&at)))
        };
        let there_now = shows.of(body);
        if every(&|at| there_now.contains_key(at)) {
            return already(node);
        }
        let elsewhere = group::stand_elsewhere(doc, standing, body);
        let used_up = every(&|at| elsewhere.contains(at));
        // A copy that stands on a member the product shows is that member.
        if !listed && member.is_some_and(|at| shows.stands(body, at)) {
            return already(node);
        }
        if doc.space_of(body) == Some(VarId::WORLD) {
            if used_up {
                return already(node);
            }
            if !in_product(body) {
                return Ok(member.map_or(Self::Add(body), |at| Self::Member {
                    family: body,
                    at,
                    moves: None,
                }));
            }
            // A copy of a body others are mated to since: they join it.
            let placement = group::drawn_as(doc, body).and_then(|drawn| doc.operation_of(drawn));
            let source = placement
                .and_then(|placement| doc.copied_read(placement))
                .map(|read| doc.through_sources(read).read);
            if let Some(source) = source
                && let Some(placement) = placement
            {
                match Group::of(
                    doc,
                    standing,
                    (source, Asked::AsListed),
                    &reads,
                    Some(placement),
                ) {
                    Ok(Some(group)) if group.in_world == InWorld::OfOneMember(placement) => {
                        has_values(doc, standing, &group)?;
                        return Ok(Self::Group(Box::new(group)));
                    }
                    Err(several @ NoOnePress::Several(_)) => return Err(no_press(doc, several)),
                    // In the product already, as it stands.
                    Ok(_)
                    | Err(
                        NoOnePress::Apart(_)
                        | NoOnePress::OfOneMemberTwice(_)
                        | NoOnePress::OfAnEarlierBody { .. },
                    ) => {}
                }
            }
            return already(node);
        }
        let group = match Group::of(doc, standing, (read, asked), &reads, None) {
            // What has its members is said of it, ahead of which is meant.
            Err(NoOnePress::Several(_)) if used_up => return already(node),
            // One of the versions is there: the body that is listed stays beside it.
            Err(NoOnePress::Several(several)) if several.has_one(&shows) => return already(node),
            group => group.map_err(|held| no_press(doc, held))?,
        };
        // With no list that has it, and so what features made of it, a family used up
        // brings nothing, and what is mated to it does not come without it.
        let group = group.filter(|group| !used_up || group.has_listed(doc, body));
        if let Some(group) = group {
            has_values(doc, standing, &group)?;
            if asked == Asked::AsListed && group.doubles(doc, standing, (product, body)) {
                return already(node);
            }
            return match &group.in_world {
                InWorld::Copies { one, .. }
                    if group.is_written() && !reads.iter().any(|&held| group.holds(doc, held)) =>
                {
                    if in_product(*one) {
                        already(doc.operation_of(*one).unwrap_or(node))
                    } else {
                        Ok(Self::Group(Box::new(group)))
                    }
                }
                InWorld::Nowhere | InWorld::Copies { .. } | InWorld::OfOneMember(_) => {
                    Ok(Self::Group(Box::new(group)))
                }
            };
        }
        if used_up {
            return already(node);
        }
        let shown = match asked {
            Asked::Shown(at) => Some(at),
            _ => member,
        };
        if let Some(at) = shown
            && let Some(copy) = group::world_body_of_member(doc, product, (body, at))
        {
            return if in_product(copy) {
                already(doc.operation_of(copy).unwrap_or(node))
            } else {
                Ok(Self::Add(copy))
            };
        }
        // A pattern of a family has more than an add of it asks for.
        let count = lists::member_count(doc, body);
        let mut world_copies = world::world_copies_of_read(doc, &Operand::Var(body));
        world_copies.retain(|&copy| count.is_none() || lists::member_count(doc, copy) == count);
        if let Some(at) = member
            && let Some((_, (family, at))) = group::repeated_in_world(doc, None, body)
                .into_iter()
                .find(|(of, (copy, _))| *of == at && world_copies.contains(copy))
        {
            return Ok(Self::Member {
                family,
                at,
                moves: None,
            });
        }
        if let Some(&copy) = world_copies.iter().find(|&&copy| in_product(copy)) {
            return if in_product(read) {
                Ok(Self::Add(copy))
            } else {
                already(doc.operation_of(copy).unwrap_or(node))
            };
        }
        if let Some(&copy) = world_copies.first() {
            return Ok(Self::Add(copy));
        }
        let placement = group::drawn_as(doc, body).and_then(|drawn| doc.operation_of(drawn));
        // A family stays where it is while the world has a copy of one of its
        // members, which would stand where that member does.
        if let Some(placement) = placement
            && group::member_copies(doc, body).is_empty()
            && let Some(copy) = world::movable_into_world(doc, placement)
        {
            return Ok(match member {
                Some(at) => Self::Member {
                    family: copy,
                    at,
                    moves: Some(placement),
                },
                None => Self::IntoWorld { placement, copy },
            });
        }
        super::repeatable(doc, &Operand::Var(body))?;
        Ok(Self::Place(body))
    }

    /// This door, where it would place a family: no one placement copies
    /// that, so a `⊔` of it comes in as a group.
    fn of_one_body(self, doc: &Doc<ProfileProgram>, standing: &RunStanding, asked: Asked) -> Self {
        match self {
            Self::Place(body) if lists::is_a_family(doc, body) => {
                Group::of_one(doc, standing, body, asked)
                    .map_or(Self::Place(body), |group| Self::Group(Box::new(group)))
            }
            door => door,
        }
    }

    /// **What the act writes into the world**: the copy it moves there, or
    /// each body it places there. None for a body that stands there.
    fn relations(&self, doc: &Doc<ProfileProgram>) -> Vec<Relation> {
        let placed = match self {
            Self::Add(_) | Self::Member { moves: None, .. } => Vec::new(),
            Self::IntoWorld { placement, .. }
            | Self::Member {
                moves: Some(placement),
                ..
            } => {
                return vec![Relation::Move {
                    placement: *placement,
                    into: VarId::WORLD,
                }];
            }
            Self::Place(body) => vec![*body],
            Self::Group(group) => group.entering(doc),
        };
        placed
            .into_iter()
            .map(|body| Relation::Place {
                body: BodyRead::plain(Operand::Var(body)),
                into: VarId::WORLD,
            })
            .collect()
    }

    /// What the act does, by name: what it writes into the world
    /// ([`Self::relations`]), in the words a combine's commit has for that
    /// ([`crate::combine::into_words`]), the bodies it brings that the
    /// product does not hold, and each member it replaces with what that
    /// has become; `read` is the body it was asked of.
    ///
    /// `rest` where the family comes without the members that others stand for.
    fn says(
        &self,
        doc: &Doc<ProfileProgram>,
        (read, body): (VarId, Option<u32>),
        rest: bool,
    ) -> String {
        let of_the_rest = || format!("the rest of {}", group::named(doc, &[read]));
        let member = group::member_said(doc, read, body).or_else(|| rest.then(of_the_rest));
        let then = match self {
            Self::Add(_) | Self::Member { .. } => {
                let of = member.unwrap_or_else(|| group::named(doc, &[read]));
                format!("add {of} to the product")
            }
            Self::IntoWorld { .. } | Self::Place(_) => match member {
                Some(member) => format!("add {member} to the product"),
                None => "add to the product".to_owned(),
            },
            Self::Group(group) => added_as_one(doc, group),
        };
        let relations = self.relations(doc);
        match self {
            Self::Group(group) => {
                // What the world holds of the group already is not placed.
                let placed = group.comes(matches!(group.in_world, InWorld::Copies { .. }));
                let named = |of: &BodyRead<Formula>| match world::read_var(doc, &of.read) {
                    Some(var) => group::said(doc, &[var], &placed),
                    None => crate::nodes::said_in(doc, &crate::combine::operand_said(doc, of)),
                };
                // What follows "A but A[1] and" reads as left out too.
                let mut relations = relations;
                relations.sort_by_key(|relation| match relation {
                    Relation::Place { body, .. } => named(body).contains(" but "),
                    Relation::Move { .. } => false,
                });
                let all = group::said(doc, &group.entering(doc), &placed);
                let then = named_once(&then, &all);
                crate::combine::into_words_naming(doc, &relations, &then, &named)
            }
            Self::Add(_) | Self::IntoWorld { .. } | Self::Place(_) | Self::Member { .. } => {
                crate::combine::into_words(doc, &relations, &then)
            }
        }
    }
}

/// `then`, what follows "Place `placed` into the world and", with "those" for
/// `placed` where it says that again and it names several members.
fn named_once(then: &str, placed: &str) -> String {
    if placed.matches('[').count() < 2 {
        return then.to_owned();
    }
    let mut then = then.to_owned();
    for before in ["with ", "add ", "and "] {
        then = then.replace(&format!("{before}{placed}"), &format!("{before}those"));
    }
    then
}

/// The refusal of an add of `asked` of what `read` reads where there is nothing
/// to add: the product has it, by the node `at`; or of a whole family, which
/// bodies have the members that the product shows nothing of, where some do.
fn there(shows: &Shows<'_>, (read, asked): (VarId, Asked), at: RecipeNodeId) -> Refusal {
    let used = match asked {
        Asked::Whole | Asked::AsListed => group::used_outside_the_product(shows, read),
        Asked::Member(_) | Asked::Shown(_) | Asked::AsItIs => None,
    };
    let by = match asked {
        Asked::Member(at) | Asked::Shown(at) => shows.shown_by(read, at),
        Asked::Whole | Asked::AsListed | Asked::AsItIs => None,
    };
    match used {
        Some(used) => Refusal::UsedUp(Box::new(used)),
        None => Refusal::InTheProduct {
            copy: shows.spoken(by.unwrap_or(at)),
        },
    }
}

/// The variables `product` reads, one for each entry.
fn reads_of(product: &[Entry]) -> Vec<VarId> {
    product.iter().map(Entry::var).collect()
}

/// `product` with each entry that `of` answers to, the read of one member
/// of a family, placed into the world and that copy in its place: the
/// family's copy would bring in the members nothing listed.
fn members_placed(
    run: &mut Recording<'_, ProfileProgram>,
    product: Vec<Entry>,
    of: impl Fn(&Entry) -> bool,
) -> Result<Vec<Entry>, Refusal> {
    product
        .into_iter()
        .map(|entry| {
            if !of(&entry) {
                return Ok(entry);
            }
            let member = entry.written.afresh.read().clone();
            let copy = super::placed_in_world(run, member).map_err(refused)?;
            Ok(Entry::of(run.doc(), copy))
        })
        .collect()
}

/// What a press on `group` does to the product, once its bodies are in the
/// world.
fn added_as_one(doc: &Doc<ProfileProgram>, group: &Group) -> String {
    let product = world::product_reads(doc);
    let held = matches!(&group.in_world, InWorld::Copies { one, .. }
        if product.contains(one));
    let (comes, shown) = (group.comes(held), group.comes(false));
    // What goes from the product is said, also where the rest of a family
    // stays; of a group that comes in, only what its list has no more.
    let swapped: Vec<(String, Vec<VarId>)> = (group.replaced.iter())
        .filter_map(|Replaced { was, now: becomes }| {
            let (goes, stays) = group.goes(doc, *was)?;
            let by = |body: &VarId| {
                let body = group::drawn_as(doc, *body);
                body != Some(*was) && becomes.iter().any(|&by| Some(by) == body)
            };
            // By what comes, or where that is there already, by that.
            let mut now = group.bodies_of(doc, &comes);
            now.retain(by);
            if now.is_empty() {
                now = group.bodies_of(doc, &shown);
                now.retain(by);
            }
            (held || !stays).then_some((goes, now))
        })
        .collect();
    let mut added = group.bodies_of(doc, &comes);
    added.retain(|var| !held || !swapped.iter().any(|(_, now)| now.contains(var)));
    let swapped: Vec<String> = swapped
        .into_iter()
        .map(|(goes, now)| {
            // What is there already is not what comes.
            let new = now.iter().filter_map(|&body| group::drawn_as(doc, body));
            let new = { new }.any(|body| comes.iter().any(|&(var, _)| var == body));
            let of = if new { &comes } else { &shown };
            format!("{goes} with {}", group::said(doc, &now, of))
        })
        .collect();
    let swapped = swapped.join(" and ");
    let changed = group.placements_changed(doc);
    if added.is_empty() && !swapped.is_empty() {
        return format!("replace {swapped} in the product{changed}");
    }
    let placed = group.comes(matches!(group.in_world, InWorld::Copies { .. }));
    let mut words = if added == group.entering(doc) && (placed == comes) {
        format!("add to the product{changed}")
    } else {
        let added = group::said(doc, &added, &comes);
        format!("add {added} to the product{changed}")
    };
    if !swapped.is_empty() {
        words += &format!(", replacing {swapped}");
    }
    words
}

/// **What an act is tried on**: the committed document and the run it is
/// read off, held apart from the session so that a worker can try one
/// ([`crate::evalseam::TrialService`]). Every act is staged here, for a
/// trial and for the press alike.
#[derive(Debug)]
pub(super) struct Bench {
    doc: Arc<Doc<ProfileProgram>>,
    standing: RunStanding,
    evaluation: Option<Arc<Evaluation<f64>>>,
    /// What is evaluated here is evaluated over them ([`DocSession::kept`]).
    kept: KeptResults<f64>,
    /// The kind of the run's gather refusal, where it refused.
    gather: Option<ProductErrorKind>,
    options: EvalOptions,
    tol: Tol,
    /// The copies whose space was minted for them
    /// ([`DocSession::minted_for`]).
    minted: BTreeSet<RecipeNodeId>,
}

/// **Who stages an act**: `held` says which drawn copies a pick outside
/// the document holds a name on, and `cancel` stops the runs the staging
/// takes.
#[derive(Clone, Copy)]
pub(super) struct Press<'a> {
    held: &'a dyn Fn(RecipeNodeId) -> bool,
    cancel: &'a CancelToken,
}

/// **What an act tried on a [`Bench`] left** ([`Bench::tried`]).
struct Tried {
    doc: Doc<ProfileProgram>,
    after: Evaluation<f64>,
    now: Faults,
    /// The failures the act raised.
    raised: crate::placement::Raised,
}

impl Bench {
    /// **An act a failure offers, staged** on a scratch copy of the
    /// committed document and recorded nowhere: `None` where it writes
    /// nothing.
    ///
    /// # Errors
    ///
    /// The act's own refusal.
    pub(super) fn staged(
        &self,
        op: &SessionOp,
        press: Press<'_>,
    ) -> Result<Option<Staged>, Refusal> {
        let doc = &*self.doc;
        match op {
            SessionOp::AddToProduct { node, body } => {
                if self.standing.lacks(*node) {
                    return Err(Refusal::NoValue {
                        node: doc.spoken(*node),
                    });
                }
                let read = read_of(doc, *node, *body)?;
                match Way::of(doc, &self.standing, read, *body) {
                    Way::Back(listed, asked, members) => {
                        self.staged_edits(|run| put_back(run, read, &listed, asked, &members))
                    }
                    Way::There(at) => {
                        let product = lists::of_the_product(doc);
                        let shows = Shows::by_the_product(doc, &self.standing, &product);
                        Err(there(&shows, (read, Asked::Whole), at))
                    }
                    Way::Door(asked) => {
                        let mut next = Some(read);
                        self.staged_doors(press, asked, |_, _| next.take())
                    }
                }
            }
            SessionOp::ProductIntoWorld => {
                self.staged_doors(press, Asked::AsListed, |doc, product| {
                    world::strays_of(doc, product).first().copied()
                })
            }
            SessionOp::TakeFromProduct { node, body } => {
                let var = read_of(doc, *node, *body)?;
                self.staged_edits(|run| taken_out(run, &self.standing, (*node, *body), var))
            }
            SessionOp::IntoOwnSpace { placement } => {
                super::target_change_held(doc, *placement, PlaceTarget::NewSpace)?;
                self.staged_edits(|run| {
                    retarget(run, *placement, &PlaceTarget::NewSpace).map_err(refused)
                })
            }
            SessionOp::EditSteps {
                node,
                base,
                loops,
                ids,
            } => match super::set_program_of(doc, *node, base, loops.clone(), ids.clone())? {
                Some(edit) => self.staged_edits(|run| apply(run, edit)),
                None => Ok(None),
            },
            SessionOp::AssertQuieting { quieting } => {
                let creating = super::assert_quieting(doc, quieting.clone())?;
                self.staged_edits(|run| creating(run, &|_| false).map(drop).map_err(refused))
            }
            SessionOp::Recount { recount } => {
                let edit = super::recounted(doc, recount)?;
                self.staged_edits(|run| apply(run, edit))
            }
            SessionOp::SetVariable { var, value } => {
                let edit = super::value_edit(doc, *var, *value);
                self.staged_edits(|run| apply(run, edit))
            }
            _ => unreachable!("no failure offers this act: {op:?}"),
        }
    }

    /// The product door on each body `next` names, given the document and
    /// what the product reads as each act leaves them, one action, `asked`
    /// for as much of each. The slot is written once, after the last: a `⊔`
    /// over bodies in two spaces is never written on the way.
    fn staged_doors(
        &self,
        press: Press<'_>,
        asked: Asked,
        mut next: impl FnMut(&Doc<ProfileProgram>, &[VarId]) -> Option<VarId>,
    ) -> Result<Option<Staged>, Refusal> {
        let mut moved = Moved::default();
        let mut seed = None;
        let staged = self.staged_edits(|run| {
            let was = lists::of_the_product(run.doc());
            let mut product = was.clone();
            // The one member asked for, which only a list reads.
            let mut alone = None;
            while let Some(read) = next(run.doc(), &reads_of(&product)) {
                let mut door = Door::of(run.doc(), &self.standing, &product, (read, asked))?;
                // The members a group's list is to have of the family go in
                // it, and then the group comes in as it is written.
                if let Door::Group(group) = &door
                    && let Some(brings) = &group.brings
                {
                    brought_back(run, brings, asked)?;
                    let as_listed = (read, asked_of_the_list(asked));
                    door = Door::of_listed(run.doc(), &self.standing, &product, as_listed, true)?;
                }
                let places = matches!(door, Door::Add(_) | Door::Place(_));
                let of_members = |entry: &Entry| entry.var() == read && entry.is_member();
                if let Door::Member { family, at, moves } = door {
                    if let Some(placement) = moves {
                        self.write_into_world(run, placement)?;
                    }
                    let entry = lists::member_alone(run.doc(), family, at);
                    alone = Some(entry.ok_or(Refusal::NotBroughtIn { body: read })?);
                    continue;
                }
                // A row of it comes in as the same row of the family's copy,
                // and its single members with it.
                let rows = |entry: &Entry| entry.var() == read && entry.is_row();
                product = if places && product.iter().any(of_members) && !product.iter().any(rows) {
                    members_placed(run, product, of_members)?
                } else {
                    let door = door.of_one_body(run.doc(), &self.standing, asked);
                    self.write_door(
                        run,
                        door,
                        (read, asked),
                        product,
                        press,
                        (&mut moved, &mut seed),
                    )?
                };
                if world::strays_of(run.doc(), &reads_of(&product)).contains(&read) {
                    return Err(Refusal::NotBroughtIn { body: read });
                }
            }
            if product == was && alone.is_none() {
                return Ok(());
            }
            let list = product.into_iter().map(|entry| entry.written);
            lists::write_product(run, list.chain(alone).collect()).map_err(refused)
        })?;
        Ok(staged.map(|staged| Staged {
            moved,
            seed,
            ..staged
        }))
    }

    /// `action`'s edits on the committed document, recorded nowhere.
    fn staged_edits(
        &self,
        action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<(), Refusal>,
    ) -> Result<Option<Staged>, Refusal> {
        let mut run = Recording::start(&self.doc, self.tol);
        action(&mut run)?;
        let recorded = run.finish().map_err(refused)?;
        Ok((!recorded.edits.is_empty()).then_some(Staged {
            recorded,
            moved: Moved::default(),
            seed: None,
        }))
    }

    /// `door` written on `run`: what the product `was` reads after it,
    /// what the door brings where it read the body `read` names, or after
    /// the rest.
    fn write_door(
        &self,
        run: &mut Recording<'_, ProfileProgram>,
        door: Door,
        (read, asked): (VarId, Asked),
        was: Vec<Entry>,
        press: Press<'_>,
        (moved, seed): (&mut Moved, &mut Option<pncad::document::Answered>),
    ) -> Result<Vec<Entry>, Refusal> {
        let doc = run.doc();
        let replaced: Vec<VarId> = reads_of(&was)
            .into_iter()
            .filter(|&at| match &door {
                Door::Group(group) => group.holds(doc, at),
                Door::Add(_) | Door::IntoWorld { .. } | Door::Place(_) | Door::Member { .. } => {
                    world::same_body(doc, at, read)
                }
            })
            .collect();
        let mut taken = Vec::new();
        let copy = match door {
            Door::Add(copy) => copy,
            Door::IntoWorld { placement, copy } => {
                // What has members of it here is read before it moves.
                taken = group::elsewhere_keys(doc, &self.standing, copy);
                self.write_into_world(run, placement)?;
                // The product goes on reading the copy, or the piece of
                // it, where it stands now.
                if !replaced.is_empty() {
                    return Ok(was);
                }
                copy
            }
            Door::Place(body) => {
                super::placed_in_world(run, BodyRead::plain(Operand::Var(body))).map_err(refused)?
            }
            Door::Group(group) => {
                self.write_group(run, (&group, read, asked), press, (moved, seed))?
            }
            Door::Member { .. } => unreachable!("a member is an entry, and no body of its own"),
        };
        // One entry of the copy, where the first replaced stood.
        let of_copy = Entry::of(run.doc(), copy);
        let mut brought = Some(of_copy.clone());
        let mut product: Vec<Entry> = Vec::new();
        for entry in was {
            let of_the_copy = entry.var() == copy && !entry.is_member();
            if replaced.contains(&entry.var()) || of_the_copy {
                // Each row or member of a family is the copy's own.
                let first = brought.take();
                let some = entry.reads.read().is_indexed() && of_copy.reads.is_splice();
                let copy = first.or_else(|| some.then(|| of_copy.clone()));
                product.extend(copy.map(|copy| copy.of_the_members_of(run.doc(), &entry)));
            } else {
                product.push(entry);
            }
        }
        // One the product did not hold leaves out what features took of it
        // before it came.
        product.extend(brought.map(|mut entry| {
            taken.extend(group::elsewhere_keys(run.doc(), &self.standing, copy));
            taken.sort();
            taken.dedup();
            entry.written = entry.written.leaving_out(&taken);
            entry
        }));
        Ok(product)
    }

    /// `placement` re-targeted into the world, and the space it leaves
    /// deleted where a gesture minted it for this copy and nothing else
    /// is in it.
    fn write_into_world(
        &self,
        run: &mut Recording<'_, ProfileProgram>,
        placement: RecipeNodeId,
    ) -> Result<(), Refusal> {
        let doc = run.doc();
        let minted = doc
            .node_space(placement)
            .and_then(|space| doc.operation_of(space))
            .filter(|&space| {
                doc.node(space)
                    .is_some_and(pncad::document::Node::is_new_space)
            })
            .filter(|_| self.minted.contains(&placement));
        retarget(run, placement, &PlaceTarget::space(VarId::WORLD)).map_err(refused)?;
        let emptied = minted.filter(|&id| {
            run.doc()
                .output(id, 0)
                .is_some_and(|space| !run.doc().reader_counts().contains_key(&space))
        });
        match emptied {
            Some(id) => apply(run, DocEdit::DeleteNode { id }),
            None => Ok(()),
        }
    }

    /// **`group` as one body in the world**: its `⊔`, written or added
    /// to, and the world's copy of that, placed by the identity bundle
    /// or, where one member has a copy there, that copy re-pointed onto
    /// the `⊔`. No member is touched.
    fn write_group(
        &self,
        run: &mut Recording<'_, ProfileProgram>,
        (group, read, asked): (&Group, VarId, Asked),
        press: Press<'_>,
        (moved, seed): (&mut Moved, &mut Option<pncad::document::Answered>),
    ) -> Result<VarId, Refusal> {
        let doc = run.doc();
        for replaced in &group.replaced {
            let is_it = |read: VarId, _: Option<&StableName>| {
                group::drawn_as(doc, read) == Some(replaced.was)
            };
            let lists: Vec<RecipeNodeId> =
                group.rewrites.iter().map(|rewrite| rewrite.list).collect();
            if let Some(pick) = piece_picked(doc, &lists, &is_it)
                && let Some(node) = doc.operation_of(replaced.was)
            {
                return Err(Refusal::PieceRead {
                    node: doc.spoken(node),
                    pick: doc.spoken_var(pick),
                });
            }
        }
        let joining = group.joining.iter().map(|member| member.entry(doc));
        let mut rewrites = group.rewrites.clone();
        let list = match group.list {
            Some(node) => {
                let mut joining = joining.peekable();
                if joining.peek().is_some() {
                    match rewrites.iter_mut().find(|rewrite| rewrite.list == node) {
                        Some(rewrite) => rewrite.entries.extend(joining),
                        None => rewrites.push(Rewrite {
                            list: node,
                            entries: listed(doc, node).into_iter().chain(joining).collect(),
                        }),
                    }
                }
                for Rewrite { list, entries } in rewrites {
                    lists::set_list(run, list, entries).map_err(refused)?;
                }
                node
            }
            None => {
                let members = Bodies::Spelled(joining.collect());
                run.insert(Node::Assemble { members }).map_err(refused)?
            }
        };
        // The list as written holds each body once, as the latest it has
        // become, or the press is none.
        let body = group::drawn_as(run.doc(), read).unwrap_or(read);
        // A family on its own is asked for as it is, beside what features
        // made of it.
        let asked = match (group.list, &group.joining[..], asked) {
            (None, [_], Asked::Whole) => Asked::AsItIs,
            _ => asked,
        };
        if !group.is_listed(run.doc(), &self.standing, list, (body, asked)) {
            return Err(Refusal::NotBroughtIn { body: read });
        }
        let place = match &group.in_world {
            InWorld::Copies { one, .. } => return Ok(*one),
            InWorld::Nowhere => {
                return super::placed_in_world(run, BodyRead::plain(Operand::Node(list)))
                    .map_err(refused);
            }
            InWorld::OfOneMember(place) => *place,
        };
        let source = own_source(run, place)?;
        let Some(copy) = run.doc().output(place, 0) else {
            unreachable!("a placement defines its copy")
        };
        Takeover::source(source).stranded_pick(run.doc())?;
        let mut taken = run
            .take_over(
                &[source],
                &Operand::Node(list),
                &[],
                (&self.options, press.cancel),
                Some(&self.kept),
                press.held,
            )
            .map_err(refused)?;
        moved.0.append(&mut taken.moved.0);
        *seed = taken.evaluation.take();
        Ok(copy)
    }

    /// **`question`, answered** by trying what it asks of.
    fn answered(&self, question: Question, cancel: &CancelToken) -> Answered {
        let press = Press {
            held: &|_| false,
            cancel,
        };
        match question {
            Question::Door(asked) => Answered::Door(asked, self.door(asked, press)),
            Question::OwnSpace(placement) => {
                Answered::OwnSpace(placement, self.own_space(placement, press))
            }
            Question::IntoWorld => Answered::IntoWorld(self.world_label()),
            Question::Act(asked) => {
                let does = self.does(&asked.0, asked.1, press);
                Answered::Act(asked, does)
            }
            Question::Loft(op) => {
                let tried = self
                    .loft(&op, press)
                    .unwrap_or_else(|refusal| loftmatch::Tried {
                        planes: Vec::new(),
                        struts: Vec::new(),
                        refused: Some(Refused::Unreached(self.words(&refusal).into())),
                    });
                Answered::Loft(op, tried)
            }
            Question::Bend(asked) => Answered::Bend(asked, self.bend(asked, press)),
        }
    }

    /// The document and `group` as they are once a list has taken back what
    /// the group [`group::Group::brings`]; `None` where it brings nothing back.
    fn with_what_it_brings(
        &self,
        group: &Group,
        (read, asked): (VarId, Asked),
    ) -> Option<(Doc<ProfileProgram>, Group)> {
        let brings = group.brings.as_ref()?;
        let mut run = Recording::start(&self.doc, self.tol);
        brought_back(&mut run, brings, asked).ok()?;
        let doc = run.doc();
        let product = lists::of_the_product(doc);
        let as_listed = (read, asked_of_the_list(asked));
        match Door::of_listed(doc, &self.standing, &product, as_listed, true).ok()? {
            Door::Group(after) => Some((doc.clone(), after.pressed_on(group))),
            _ => None,
        }
    }

    /// **The product door on the body `node` draws**, as its controls
    /// say it, and the act's own refusal where it does not land. `None`
    /// for a node with no body.
    fn door(&self, (node, body): BodyAsked, press: Press<'_>) -> Option<ProductAct> {
        let doc = &*self.doc;
        let read = read_of(doc, node, body).ok()?;
        let held = |act: Result<Option<Staged>, Refusal>| {
            let refused = act.err();
            refused.map(|refusal| self.words(&refusal))
        };
        let press = || self.recordable(&SessionOp::AddToProduct { node, body }, press);
        let way = Way::of(doc, &self.standing, read, body);
        // What is listed already is not what the press adds.
        let beside = match way {
            Way::Back(..) | Way::Door(Asked::Member(_) | Asked::Whole) => {
                Some(group::beside_what_took(doc, &self.standing, read, body))
            }
            Way::Door(_) | Way::There(_) => None,
        };
        if let Way::There(_) = &way {
            let label = crate::recourse::ADD_TO_THE_PRODUCT.to_owned();
            return Some(ProductAct {
                named: label.clone(),
                label,
                joins: false,
                held: held(press()),
            });
        }
        if let Way::Back(listed, ..) = &way {
            let of = group::member_said(doc, read, body).unwrap_or_else(|| {
                let family = group::named(doc, &[read]);
                // Of a family used up, the list names it and shows none.
                if listed.shows_none() {
                    family
                } else {
                    format!("the rest of {family}")
                }
            });
            let beside = beside.unwrap_or_default();
            let label = format!("Add {of} to the product{beside}");
            return Some(ProductAct {
                named: label.clone(),
                label,
                joins: true,
                held: held(press()),
            });
        }
        let asked = match way {
            Way::Door(asked) => asked,
            Way::Back(..) | Way::There(_) => Asked::AsListed,
        };
        let door = Door::of(
            doc,
            &self.standing,
            &lists::of_the_product(doc),
            (read, asked),
        )
        .map(|door| door.of_one_body(doc, &self.standing, asked));
        // A list that takes members back is written first, and what comes then
        // is what the button says.
        let written = match &door {
            Ok(Door::Group(group)) => self.with_what_it_brings(group, (read, asked)),
            _ => None,
        };
        let beside = match &door {
            Ok(Door::Group(group)) => {
                let group = written.as_ref().map_or(&**group, |(_, group)| group);
                let member = body.and_then(|body| lists::member_at(doc, read, body));
                let stands = group.shows_after(doc, read, member);
                beside.filter(|_| stands)
            }
            _ => beside,
        };
        let mut named = match &door {
            Ok(_) if written.is_some() => written.map_or_else(String::new, |(doc, group)| {
                Door::Group(Box::new(group)).says(&doc, (read, body), false)
            }),
            Ok(door) => {
                let rest = asked == Asked::Whole
                    && lists::is_a_family(doc, read)
                    && !group::elsewhere_keys(doc, &self.standing, read).is_empty();
                door.says(doc, (read, body), rest)
            }
            Err(_) => crate::recourse::ADD_TO_THE_PRODUCT.to_owned(),
        };
        named += &beside.unwrap_or_default();
        // One of a family is named, and so is the family: which of the two
        // the press is of is what a person cannot see.
        let of_a_family = lists::is_a_family(doc, read);
        let label = match &door {
            Ok(Door::Group(_) | Door::IntoWorld { .. } | Door::Place(_) | Door::Member { .. }) => {
                named.clone()
            }
            Ok(Door::Add(_)) if of_a_family => named.clone(),
            Ok(Door::Add(_)) | Err(_) => crate::recourse::ADD_TO_THE_PRODUCT.to_owned(),
        };
        let joins = matches!(&door, Ok(Door::Group(group))
            if (group.list.is_some() && !group.is_written())
                || doc.space_of(read) == Some(VarId::WORLD));
        let held = held(door.and_then(|_| press()));
        Some(ProductAct {
            label,
            named,
            joins,
            held,
        })
    }

    /// **The loft `op` makes, or matches again, tried**: written on a
    /// scratch document and run as every act tried is ([`super::try_out`]),
    /// so that what the run makes serves the commit. A run that stopped is
    /// read for the loft alone.
    ///
    /// # Errors
    ///
    /// Why it could not be: the edit door's refusal, a document the
    /// history cannot hold, or a run that stopped before the loft.
    fn loft(&self, op: &SessionOp, press: Press<'_>) -> Result<loftmatch::Tried, Refusal> {
        let mut run = Recording::start(&self.doc, self.tol);
        let node = match op {
            SessionOp::AddLoft {
                first,
                then,
                matching,
                v_degree,
            } => {
                let node =
                    super::loft_node(*first, then.clone(), matching.clone(), v_degree.clone());
                run.insert(node).map_err(refused)?
            }
            SessionOp::SetLoftMatch { node, matching } => {
                let edit = super::loft_match_edit(&self.doc, *node, matching.clone())?;
                apply(&mut run, edit)?;
                *node
            }
            _ => unreachable!("no loft is tried by this act: {op:?}"),
        };
        let doc = run.finish().map_err(refused)?.doc;
        super::savable(&doc, self.tol)?;
        let judged = (&self.options, press.cancel);
        let ran = match super::try_out(&doc, &self.kept, judged, self.tol) {
            Ok(whole) => whole,
            Err(run) if run.owed(node).is_none() => run.reads_settled().into_evaluation(),
            // It stopped before the loft: that is tried with what it reads
            // alone.
            Err(_) => editor_core::eval::evaluate_reads(
                &doc,
                &[node],
                self.evaluation.as_deref().map(|ran| ran as _),
                press.cancel,
                &self.options,
                self.tol,
            )
            .map_err(super::stopped)?
            .into_evaluation(),
        };
        // failure-read: admitted — a loft tried and drawn nowhere: its own failure, said by the
        // match row that offers it.
        let failed = ran.node_error(node);
        // standing-read: admitted — what the run just tried says of the loft, which no tree draws.
        let refused = match (failed, ran.usable(node)) {
            (Some(error), _) => Some(Refused::Failed(
                Box::new(error.failure(&doc, Speaker::of(&doc).within(&ran))),
                Blames::of(node, error),
            )),
            (None, Err(standing)) => Some(Refused::Unreached(standing.spoken(&doc))),
            (None, Ok(_)) => None,
        };
        Ok(loftmatch::Tried {
            planes: editor_core::eval::loft_section_planes(&doc, node).unwrap_or_default(),
            struts: editor_core::eval::loft_struts(&doc, &ran, node),
            refused,
        })
    }

    /// `refusal`, in the document's words.
    fn words(&self, refusal: &Refusal) -> String {
        crate::nodes::said_in(&self.doc, &refusal.said(Speaker::of(&self.doc), None))
    }

    /// Whether `op` lands on the document, and answers `answers`.
    fn does(&self, op: &SessionOp, answers: Option<Answers>, press: Press<'_>) -> bool {
        match answers {
            // One that could not be tried is not offered, and is given no
            // reason.
            Some(answers) => self.leaves_clear(answers, op, press).unwrap_or(false),
            None => self
                .recordable(op, press)
                .is_ok_and(|staged| staged.is_some()),
        }
    }

    /// `op` staged, where the history would record it: every check the
    /// commit makes passes, the shared validator's included.
    fn recordable(&self, op: &SessionOp, press: Press<'_>) -> Result<Option<Staged>, Refusal> {
        let staged = self.staged(op, press)?;
        if let Some(staged) = &staged {
            pncad::workspace::Version::of(&staged.recorded.doc, self.tol)?;
        }
        Ok(staged)
    }

    /// `op` staged and evaluated over the document's kept results: the
    /// document, its run, and the failures there and in the landed run, each
    /// node's own, the product's, and the bodies nothing uses. `None` where it
    /// does not land.
    ///
    /// # Errors
    ///
    /// Why it could not be tried, so that nothing is known of what it
    /// leaves: the history cannot hold the document, or its run left a
    /// node owed.
    fn tried(&self, op: &SessionOp, press: Press<'_>) -> Result<Option<Tried>, Refusal> {
        let (Some(ran), Ok(Some(staged))) = (&self.evaluation, self.staged(op, press)) else {
            return Ok(None);
        };
        let doc = staged.recorded.doc;
        let judged = (&self.options, press.cancel);
        super::savable(&doc, self.tol)?;
        let after = super::try_out(&doc, &self.kept, judged, self.tol).map_err(super::stopped)?;
        let was = Faults::landed(&self.doc, ran, self.gather);
        let now = Faults::of(&doc, &after, self.tol);
        let raised = now.raised_since(&was);
        Ok(Some(Tried {
            doc,
            after,
            now,
            raised,
        }))
    }

    /// Whether `op` answers `answers` and raises no other failure.
    ///
    /// # Errors
    ///
    /// [`Self::tried`]'s.
    fn leaves_clear(
        &self,
        answers: Answers,
        op: &SessionOp,
        press: Press<'_>,
    ) -> Result<bool, Refusal> {
        let Some(tried) = self.tried(op, press)? else {
            return Ok(false);
        };
        let Tried {
            doc, now, raised, ..
        } = &tried;
        Ok(match answers {
            Answers::Node(node) => raised.is_empty() && !now.nodes.contains(&node),
            Answers::Unused(node) => raised.is_empty() && !now.unused.contains(&node),
            Answers::Probe => raised.is_empty(),
            // The product makes a body, or fails on a node that had
            // failed: that node's own failure is what is left to answer.
            Answers::Product => {
                let own =
                    world::products_own_list(doc).is_some_and(|list| now.nodes.contains(&list));
                raised.nodes.is_empty()
                    && raised.unused.is_empty()
                    && (now.product.is_none()
                        || (now.product_reads_a_failure() && world::strays(doc).is_empty() && !own))
            }
        })
    }

    /// **What a press bends at a swept path's refused corner**: every arc
    /// from it on that leaves a leg at a corner ([`crate::sketch::corner_arcs`]),
    /// as drawn. Where the sweep then finds one too tight, that one is
    /// widened, and where it is wide already, it and those after it keep the
    /// steps they are written in. Where the press raises another failure, or
    /// one that names no place on the path, the last arc does. So each try
    /// widens one or drops one, and a later arc that nothing helps takes no
    /// bend from those before it. An arc that keeps its step keeps the point
    /// it ends at, and its shape changes where its start has moved. `None`
    /// where the first cannot be bent.
    fn bend(&self, (sweep, after, notation): BendAsked, press: Press<'_>) -> Option<Bend> {
        let ran = self.evaluation.as_deref()?;
        let corner = (sweep, after);
        let arcs = crate::sketch::corner_arcs(&self.doc, ran, corner, notation, self.tol)?;
        // One for each arc that the try bends: the first of them, by its length.
        let mut wide = vec![false; arcs.arcs.len()];
        while !wide.is_empty() {
            let op = arcs.bent(&wide)?;
            let tried = self.tried(&op, press).ok()??;
            if !tried.raised.is_empty() {
                wide.pop();
                continue;
            }
            // failure-read: admitted — judges what a trial leaves refused by its place, and draws no
            // words of it
            let left = tried.after.node_error(sweep);
            let leaves = match left.map(|error| refused_leg(&error.kind)) {
                None => None,
                Some(None) => {
                    wide.pop();
                    continue;
                }
                Some(Some(leg)) => {
                    let ours = (arcs.arcs.iter().take(wide.len())).position(|arc| arc.leg == leg);
                    match ours {
                        Some(at) if arcs.arcs[at].widens() && !wide[at] => {
                            wide[at] = true;
                            continue;
                        }
                        Some(at) => {
                            wide.truncate(at);
                            continue;
                        }
                        None => {
                            let was = (leg.checked_sub(1)).is_some_and(|after| {
                                crate::sketch::refused_at_corner(&self.doc, ran, (sweep, after))
                            });
                            Some(if was {
                                BendLeaves::Corner
                            } else {
                                BendLeaves::Leg(leg)
                            })
                        }
                    }
                }
            };
            let wider = wide.iter().filter(|wide| **wide).count();
            return Some(Bend {
                label: bend_label(wide.len(), (wider, &arcs.wide()), leaves),
                op,
            });
        }
        None
    }

    /// Why `placement`'s copy has no space of its own to go to, and the
    /// steps to one; or that giving it one could not be tried.
    fn own_space(&self, placement: RecipeNodeId, press: Press<'_>) -> Option<Cow<'static, str>> {
        let op = SessionOp::IntoOwnSpace { placement };
        match self.leaves_clear(Answers::Probe, &op, press) {
            Ok(true) => return None,
            Ok(false) => {}
            Err(untried) => return Some(self.words(&untried).into()),
        }
        let doc = &*self.doc;
        let why = if super::target_change_held(doc, placement, PlaceTarget::NewSpace).is_err() {
            "Its own mates or values read the world, so it cannot leave alone: edit the placement \
                 and remove or re-pick them first"
        } else if doc
            .output(placement, 0)
            .is_some_and(|copy| world::product_read_of(doc, copy).is_some())
        {
            "The product reads it, so take it out of the product first, then give it a space \
                 of its own"
        } else {
            "Another body reads it where it stands: remove or re-pick what reads it first"
        };
        Some(why.into())
    }

    /// **What one press brings into the world for a product reading
    /// bodies outside it**, as its control names it, or the refusal in
    /// words where a body has no way there.
    fn world_label(&self) -> Result<String, String> {
        let doc = &*self.doc;
        let strays = world::strays(doc);
        let mut brought: Vec<VarId> = Vec::new();
        let mut places = String::new();
        let mut moves = true;
        for &stray in &strays {
            let product = lists::of_the_product(doc);
            let door = Door::of(doc, &self.standing, &product, (stray, Asked::AsListed))
                .map_err(|refusal| self.words(&refusal))?;
            moves &= matches!(door, Door::IntoWorld { .. });
            let bodies: Vec<VarId> = match &door {
                Door::Group(group) => group.members().collect(),
                Door::Add(_) | Door::IntoWorld { .. } | Door::Place(_) | Door::Member { .. } => {
                    vec![stray]
                }
            };
            if let Door::Group(group) = &door {
                places += &group.placements_changed(doc);
            }
            for body in bodies {
                if !brought.contains(&body) {
                    brought.push(body);
                }
            }
        }
        let verb = if moves { "Move" } else { "Bring" };
        Ok(format!(
            "{verb} {} into the world{places}",
            group::named(doc, &brought)
        ))
    }
}

impl Trial for Bench {
    fn answer(&self, question: Question, cancel: &CancelToken) -> Answered {
        self.answered(question, cancel)
    }
}

/// The most questions about findings one job takes: few, so that a body
/// selected meanwhile is answered next.
const FINDINGS_AT_ONCE: usize = 4;

/// **The questions the panes have asked and no trial has answered**: what
/// the selected body's controls ask, the newest first, before what every
/// finding's offers ask.
#[derive(Debug, Default)]
pub(super) struct Unanswered {
    /// When they were asked: a later moment asks its own.
    at: Option<Moment>,
    selected: VecDeque<Question>,
    findings: VecDeque<Question>,
    /// The ones the worker holds.
    out: Vec<Question>,
}

impl Unanswered {
    fn since(&mut self, moment: Moment) -> &mut Self {
        if self.at != Some(moment) {
            *self = Self {
                at: Some(moment),
                ..Self::default()
            };
        }
        self
    }

    fn ask(&mut self, moment: Moment, question: Question, selected: bool) {
        let held = self.since(moment);
        if held.out.contains(&question) || held.selected.contains(&question) {
            return;
        }
        let waiting = held.findings.iter().position(|asked| *asked == question);
        match (selected, waiting) {
            (true, at) => {
                if let Some(at) = at {
                    held.findings.remove(at);
                }
                held.selected.push_front(question);
            }
            (false, Some(_)) => {}
            (false, None) => held.findings.push_back(question),
        }
    }

    /// The next job's questions, taken.
    fn next(&mut self, moment: Moment) -> Vec<Question> {
        let held = self.since(moment);
        held.out = if held.selected.is_empty() {
            let few = held.findings.len().min(FINDINGS_AT_ONCE);
            held.findings.drain(..few).collect()
        } else {
            held.selected.drain(..).collect()
        };
        held.out.clone()
    }
}

impl DocSession {
    /// This session with its acts tried through `trials`, in place of the
    /// inline seam [`DocSession::new`] gives it, which tries them inside
    /// [`DocSession::pump`]. Taken before the first pump: a job the
    /// replaced seam holds is dropped with it.
    #[must_use]
    pub fn with_trials(mut self, trials: Box<dyn TrialService>) -> Self {
        self.trials = trials;
        self
    }

    /// The committed document, and what the landed run says of it, for an
    /// act to be tried on.
    fn bench(&self, doc: Arc<Doc<ProfileProgram>>) -> Bench {
        let minted = doc
            .placements()
            .into_iter()
            .filter(|&placement| world::movable_into_world(&doc, placement).is_some())
            .filter(|&placement| {
                doc.node_space(placement)
                    .and_then(|space| doc.operation_of(space))
                    .is_some_and(|space| self.minted_for(space, placement))
            })
            .collect();
        let run = self.derived.landed.as_ref();
        Bench {
            standing: self.run_standing(),
            evaluation: self.memo(),
            kept: self.trying.clone(),
            gather: run.and_then(|run| Some(run.product_fault()?.kind())),
            options: self.eval_options(),
            tol: self.tol,
            minted,
            doc,
        }
    }

    /// **Whether one history step on the path to the cursor, between
    /// states this session holds, inserted the space `space` and stood
    /// `placement` in it** — a gesture's own provenance, so the product
    /// door deletes only a space made for the copy it moves, never one a
    /// person or a script made. The walk stops at the first state the
    /// session has not loaded, so it reads nothing from the store: the
    /// path past the state a reopen attached at is read only once undo
    /// has reached it, and a document opened with both already in it
    /// shows no such step until then.
    fn minted_for(&self, space: RecipeNodeId, placement: RecipeNodeId) -> bool {
        let path = self.history.path();
        path.windows(2)
            .rev()
            .map_while(|step| {
                Some((
                    self.history.entry(step[0]).doc()?,
                    self.history.entry(step[1]).doc()?,
                ))
            })
            .any(|(before, after)| {
                before.node(space).is_none()
                    && after.output(space, 0).is_some()
                    && after.node_space(placement) == after.output(space, 0)
            })
    }

    /// **An act of the product's door, performed**: staged, recorded as
    /// one undo, and every pick held outside the document followed where
    /// it moved a name.
    pub(super) fn product_act_done(
        &mut self,
        op: &SessionOp,
        outside: &mut dyn select::Holds,
    ) -> OpOutcome {
        let mut held = BTreeSet::new();
        select::held_on(&mut self.derived.selection, &mut held);
        select::held_on(outside, &mut held);
        let bench = self.bench(Arc::clone(self.history.doc_shared()));
        let press = Press {
            held: &|node| held.contains(&node),
            cancel: &CancelToken::new(),
        };
        match bench.staged(op, press) {
            Ok(Some(Staged {
                recorded,
                moved,
                seed,
            })) => {
                let outcome = self.record_run(recorded, seed);
                if outcome.refusal.is_none() {
                    self.follow(&moved, outside);
                }
                outcome
            }
            Ok(None) => OpOutcome::default(),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **Hands the worker what the panes have asked, and keeps what it
    /// has answered** of the document and run at hand.
    pub(super) fn try_acts(&mut self) {
        self.keep_answers();
        // An act is judged by the failures it adds to the landed ones,
        // the product's among them, so it is tried once those are in.
        if self.trials.busy() || self.whole_run().is_none() || self.checking() {
            return;
        }
        let moment = self.moment();
        let questions = self
            .unanswered
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .next(moment);
        if questions.is_empty() {
            return;
        }
        let bench = match &self.trial_bench {
            Some((at, bench)) if *at == moment => Arc::clone(bench),
            _ => {
                let Some(run) = &self.derived.landed else {
                    return;
                };
                let bench: Arc<dyn Trial> = Arc::new(self.bench(Arc::clone(&run.doc)));
                self.trial_bench = Some((moment, Arc::clone(&bench)));
                bench
            }
        };
        self.trials.submit(TrialRequest {
            moment,
            on: bench,
            questions,
        });
        self.keep_answers();
    }

    /// **What `ask` reads once every act it asks after has been tried**:
    /// asked and pumped until nothing is left to try, as a pane asks each
    /// frame.
    #[cfg(any(test, feature = "test-support"))]
    pub fn tried_out<T>(&mut self, ask: impl Fn(&Self) -> T) -> T {
        loop {
            let read = ask(self);
            if !self.trying() {
                return read;
            }
            self.pump();
            std::thread::yield_now();
        }
    }

    fn keep_answers(&mut self) {
        while let Some(done) = self.trials.poll() {
            let moment = done.moment;
            if moment != self.moment() {
                continue;
            }
            for answered in done.answers {
                match answered {
                    Answered::Door(asked, act) => self.product_acts.keep(moment, asked, act),
                    Answered::OwnSpace(copy, held) => self.own_spaces.keep(moment, copy, held),
                    Answered::IntoWorld(said) => self.into_world.keep(moment, (), said),
                    Answered::Act(asked, does) => self.asked.keep(moment, asked, does),
                    Answered::Loft(op, tried) => self.lofts.keep(moment, op, tried),
                    Answered::Bend(asked, bend) => self.bends.keep(moment, asked, bend),
                }
            }
            self.unanswered().since(moment).out.clear();
        }
    }

    fn unanswered(&self) -> std::sync::MutexGuard<'_, Unanswered> {
        self.unanswered
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// **Whether an act is being tried**, or waits to be: its controls
    /// are greyed until [`DocSession::pump`] takes the answer.
    pub fn trying(&self) -> bool {
        self.whole_run().is_some() && {
            let moment = self.moment();
            let mut unanswered = self.unanswered();
            let held = unanswered.since(moment);
            !(held.selected.is_empty() && held.findings.is_empty() && held.out.is_empty())
        }
    }

    /// **The answer kept in `memo` for `key`**, and the last there was
    /// while this moment's is not in: nothing is asked while the run is
    /// not the committed document's, a gesture's preview included, and
    /// else `question` is, `selected` where the pane's subject asks.
    fn trial_of<K: PartialEq + Clone, V: Clone>(
        &self,
        memo: &RunMemo<K, V>,
        key: &K,
        question: impl FnOnce() -> Question,
        selected: bool,
    ) -> Settled<Option<V>> {
        let waits = if let Some(waits) = self.whole_waits() {
            waits
        } else if let Some(answer) = memo.at(self.moment(), key) {
            return Settled {
                answer: Some(answer),
                waits: None,
            };
        } else {
            self.unanswered().ask(self.moment(), question(), selected);
            Waits::Trial
        };
        Settled {
            answer: memo.last(key),
            waits: Some(waits),
        }
    }

    /// **The product door on the body `node` draws**, as its control says
    /// it: `None` for a node with no body, and the plain label, greyed,
    /// until its first trial answers.
    pub fn product_act(
        &self,
        node: RecipeNodeId,
        body: Option<u32>,
    ) -> Settled<Option<ProductAct>> {
        self.door_said((node, body), true)
    }

    /// [`DocSession::product_act`], `selected` where the pane's subject
    /// asks.
    fn door_said(&self, asked: BodyAsked, selected: bool) -> Settled<Option<ProductAct>> {
        if read_of(self.committed_doc(), asked.0, asked.1).is_err() {
            return Settled {
                answer: None,
                waits: None,
            };
        }
        let Settled { answer, waits } = self.trial_of(
            &self.product_acts,
            &asked,
            || Question::Door(asked),
            selected,
        );
        Settled {
            answer: answer.unwrap_or_else(|| {
                let label = crate::recourse::ADD_TO_THE_PRODUCT.to_owned();
                Some(ProductAct {
                    named: label.clone(),
                    label,
                    joins: false,
                    held: None,
                })
            }),
            waits,
        }
    }

    /// Whether `op`, an act a failure offers, lands on the committed
    /// document: tried once per moment. A part's new version is asked of
    /// its plan alone, its edits not applied.
    pub fn lands(&self, op: &SessionOp) -> Found {
        // Asked each time, of the plan alone. The press reads the folder
        // again, so what the last read refuses (a part with no product)
        // is the press's to say; what the document refuses of the head
        // that read holds is not offered.
        if let SessionOp::AcceptPartVersion { id } = op {
            let behind = self.store.pin_of(*id).map_or(true, |head| {
                self.moved_onto(*id, head)
                    .is_ok_and(|edits| !edits.is_empty())
            });
            return if behind { Found::Does } else { Found::DoesNot };
        }
        self.found(op, None)
    }

    /// **Whether one press of `op` answers the failure `answers`**: it
    /// lands, that failure is gone, and it raises no other. Judged on a
    /// scratch document: `op` staged on the committed one, that
    /// evaluated over the document's kept results, and the failures of the two
    /// compared: each node's own, the product's, and the bodies nothing
    /// uses. Tried once per moment, and it does not while the run is not
    /// the committed document's.
    pub fn clears(&self, answers: Answers, op: &SessionOp) -> Found {
        if self.whole_run().is_none() {
            return Found::DoesNot;
        }
        self.found(op, Some(answers))
    }

    /// What the trial of `op` found. One the last run's trial found not
    /// to do it stays undrawn until this one's says otherwise.
    fn found(&self, op: &SessionOp, answers: Option<Answers>) -> Found {
        let asked = (Box::new(op.clone()), answers);
        let question = || Question::Act(asked.clone());
        match self.trial_of(&self.asked, &asked, question, false) {
            Settled {
                answer: Some(false),
                waits,
            } => waits.map_or(Found::DoesNot, |_| Found::DidNot),
            Settled { waits: Some(_), .. } => Found::Checking,
            Settled { waits: None, .. } => Found::Does,
        }
    }

    /// **What trying the loft of `op` said**, a [`SessionOp::AddLoft`] or
    /// a [`SessionOp::SetLoftMatch`]: tried once per moment, as an act a
    /// failure offers is ([`Self::clears`]), and the last answer while
    /// this moment's is on its way.
    pub fn loft_tried(&self, op: &SessionOp) -> Settled<Option<loftmatch::Tried>> {
        let op = Box::new(op.clone());
        self.trial_of(&self.lofts, &op, || Question::Loft(op.clone()), true)
    }

    /// **Why a copy in the world has no "Into a space of its own"**, and
    /// the steps to it: `None` where one press gives it one and raises no
    /// failure.
    pub fn own_space_held(&self, placement: RecipeNodeId) -> Settled<Option<Cow<'static, str>>> {
        let question = || Question::OwnSpace(placement);
        let Settled { answer, waits } = self.trial_of(&self.own_spaces, &placement, question, true);
        Settled {
            answer: answer.flatten(),
            waits,
        }
    }
}

impl Current<'_> {
    /// [`DocSession::clears`] on this run's document.
    pub(crate) fn clears(self, answers: Answers, op: &SessionOp) -> Found {
        self.session.clears(answers, op)
    }

    /// [`DocSession::lands`] on this run's document.
    pub(crate) fn lands(self, op: &SessionOp) -> Found {
        self.session.lands(op)
    }

    /// [`DocSession::product_act`] on this run's document, as a finding's
    /// offer asks it.
    pub(crate) fn product_act(self, node: RecipeNodeId) -> Settled<Option<ProductAct>> {
        self.session.door_said((node, None), false)
    }

    /// **What a press bends at `corner`**, a sweep and the drawn leg before
    /// its refused corner ([`Bench::bend`]); no answer until its trial has
    /// given one.
    pub(crate) fn bend(
        self,
        (sweep, after): (RecipeNodeId, usize),
    ) -> Settled<Option<Option<Bend>>> {
        let asked = (sweep, after, self.session.notation());
        let memo = &self.session.bends;
        (self.session).trial_of(memo, &asked, || Question::Bend(asked), false)
    }

    /// Whether the arc at `corner` is one that a bend can take the place of
    /// ([`crate::sketch::corner_arcs`]).
    pub(crate) fn bends_there(self, corner: (RecipeNodeId, usize)) -> bool {
        let (notation, tol) = (self.session.notation(), self.session.tol());
        crate::sketch::corner_arcs(self.doc(), &self.run.evaluation, corner, notation, tol)
            .is_some()
    }

    /// The control that brings the product into the world, or the steps in
    /// words where a body has no way there; no answer until its trial has
    /// given one.
    pub(crate) fn into_world_label(self) -> Settled<Option<Result<String, String>>> {
        let memo = &self.session.into_world;
        self.session
            .trial_of(memo, &(), || Question::IntoWorld, false)
    }
}

/// The refusal that says why no one press brings a group together, and so
/// what to click or change.
fn no_press(doc: &Doc<ProfileProgram>, held: NoOnePress) -> Refusal {
    let spoken =
        |copies: Vec<RecipeNodeId>| copies.into_iter().map(|copy| doc.spoken(copy)).collect();
    match held {
        NoOnePress::Several(several) => match several.listed {
            Some(versions) => Refusal::WhichVersion {
                was: several.was,
                versions,
            },
            None => Refusal::WhichBody {
                was: several.was,
                now: several.now,
            },
        },
        NoOnePress::Apart(copies) => Refusal::GroupApart {
            copies: spoken(copies),
        },
        NoOnePress::OfOneMemberTwice(copies) => Refusal::WhichCopy {
            copies: spoken(copies),
        },
        NoOnePress::OfAnEarlierBody { copy, now } => Refusal::CopiesAnEarlierBody {
            copy: doc.spoken(copy),
            now: doc.spoken(now),
        },
    }
}

/// Every body of `group` has a value, or the first that has none refuses.
fn has_values(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    group: &Group,
) -> Result<(), Refusal> {
    let failed = group
        .members()
        .filter_map(|member| doc.operation_of(member))
        .find(|&member| standing.lacks(member));
    match failed {
        Some(failed) => Err(Refusal::NoValue {
            node: doc.spoken(failed),
        }),
        None => Ok(()),
    }
}

/// **The source `placement` alone reads, whole**: the one it has, or, where
/// another placement reads that too or this one reads one member of it, one
/// of its own of the same body, so that re-pointing it moves nothing else.
fn own_source(
    run: &mut Recording<'_, ProfileProgram>,
    placement: RecipeNodeId,
) -> Result<VarId, Refusal> {
    let read = |doc: &Doc<ProfileProgram>| match doc.node(placement) {
        Some(Node::Place { source, .. }) => source.clone(),
        _ => unreachable!("a placement copies its body"),
    };
    let source = |doc: &Doc<ProfileProgram>| {
        (doc.source_steps(read(doc).read).last())
            .map(|&(source, _)| source)
            .unwrap_or_else(|| unreachable!("a placement copies its body through a source"))
    };
    let doc = run.doc();
    let (held, shared) = (read(doc), source(doc));
    if !held.is_indexed() && doc.plain_copies_of(shared) == [placement] {
        return Ok(shared);
    }
    // One member, by the index the placement or a source of it reads it at.
    let through = doc.through_sources(held.read);
    let of = match held.is_indexed() {
        true => &held,
        false => &through,
    };
    let body = doc.written_body(of, Operand::Var(through.read));
    apply(
        run,
        DocEdit::SetParam {
            node: placement,
            slot: SlotId::Operand(OperandSlot::Source),
            value: Operand::source(body).into(),
            fresh: Vec::new(),
        },
    )?;
    Ok(source(run.doc()))
}

/// The body `node` draws, `body` naming which of several.
fn read_of(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: Option<u32>,
) -> Result<VarId, Refusal> {
    world::body_read(doc, node, body)
        .and_then(|read| world::read_var(doc, &read))
        .ok_or_else(|| Refusal::NotABodyRead {
            read: Box::new(Operand::Node(node)),
        })
}

/// **How an add of the body asked for goes**: asked once, for the button and
/// for the press.
enum Way {
    /// These members of the family go back into the list that has an entry
    /// of it.
    Back(Listed, Asked, BTreeSet<u32>),
    /// There is nothing to add of the family of this node: features have every
    /// member that a group's list does not show.
    There(RecipeNodeId),
    /// By the door ([`Door::of`]).
    Door(Asked),
}

impl Way {
    fn of(
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        read: VarId,
        body: Option<u32>,
    ) -> Self {
        let member = body.and_then(|body| lists::member_at(doc, read, body));
        let asked = member.map_or(Asked::Whole, Asked::Member);
        let product = lists::of_the_product(doc);
        let Some(listed) = group::listed_for(doc, &product, (read, member)) else {
            return Self::Door(asked);
        };
        let shows = Shows::by_the_product(doc, standing, &product);
        let absent = listed.absent(&shows, asked);
        // Where the group shows what those were made of, that gives way.
        // An add of the whole feature is of the list that has it.
        let only = listed.group().filter(|_| asked == Asked::Whole);
        if listed.group().is_some()
            && let Some(made) = group::drawn_as(doc, read)
            && group::takes_a_place(&shows, only, (made, &absent))
        {
            return Self::Door(asked);
        }
        if !absent.is_empty() {
            return Self::Back(listed, asked, absent);
        }
        match (doc.operation_of(read), member) {
            // One that is there by a body that it stands on is as it was asked.
            (_, Some(at)) if listed.shows_member(at) => Self::Door(Asked::Shown(at)),
            (_, Some(_)) => Self::Door(asked),
            (Some(node), None) if listed.group().is_some() && listed.shows_none() => {
                Self::There(node)
            }
            (_, None) => Self::Door(Asked::AsListed),
        }
    }
}

/// `edit` applied to what the list `list` has, the world for the product's
/// own: each entry that reads the body `read` is one that `edit` is told of.
fn relisted(
    run: &mut Recording<'_, ProfileProgram>,
    list: RecipeNodeId,
    read: VarId,
    edit: impl FnOnce(
        &Doc<ProfileProgram>,
        Vec<Entry>,
        &dyn Fn(VarId) -> bool,
    ) -> Result<Vec<lists::Rewritten>, Refusal>,
) -> Result<(), Refusal> {
    let doc = run.doc();
    let is_it = |held| group::reads_alike(doc, list, held, read);
    if list == RecipeNodeId::WORLD {
        let product = edit(doc, lists::of_the_product(doc), &is_it)?;
        return lists::write_product(run, product).map_err(refused);
    }
    let entries = edit(doc, lists::entries(doc, list), &is_it)?;
    let entries = entries.into_iter().map(|entry| entry.kept).collect();
    lists::set_list(run, list, entries).map_err(refused)
}

/// The members at `members` of the family `read` written into the list that
/// has an entry of it again: the one `asked` for by itself, or the family as
/// one entry, which follows its count.
fn put_back(
    run: &mut Recording<'_, ProfileProgram>,
    read: VarId,
    listed: &Listed,
    asked: Asked,
    members: &BTreeSet<u32>,
) -> Result<(), Refusal> {
    let list = listed.list;
    relisted(run, list, read, |doc, entries, is_it| {
        let entries = (list, entries);
        let back = match asked {
            Asked::Member(at) | Asked::Shown(at) => {
                lists::with_member(doc, entries, (read, at), is_it)
            }
            Asked::Whole | Asked::AsItIs | Asked::AsListed => {
                let less = listed.left_out_after(members);
                lists::with_the_family(doc, entries, (read, &less), is_it)
            }
        };
        back.ok_or(Refusal::NotBroughtIn { body: read })
    })
}

/// What is asked of the list once [`brought_back`] wrote it for an add of
/// `asked`: it has every member then, and what is left is what they were made
/// of.
fn asked_of_the_list(asked: Asked) -> Asked {
    match asked {
        Asked::Whole => Asked::AsListed,
        of_one => of_one,
    }
}

/// [`put_back`], for a group that the product does not hold yet.
fn brought_back(
    run: &mut Recording<'_, ProfileProgram>,
    brings: &Brings,
    asked: Asked,
) -> Result<(), Refusal> {
    let Brings {
        family,
        list,
        members,
    } = brings;
    let listed = group::listed_by_list(run.doc(), *list, *family)
        .ok_or(Refusal::NotBroughtIn { body: *family })?;
    put_back(run, *family, &listed, asked, members)
}

/// What the `⊔` `list` lists, as it takes it back.
fn listed(doc: &Doc<ProfileProgram>, list: RecipeNodeId) -> Vec<lists::Written> {
    lists::entries(doc, list)
        .into_iter()
        .map(|entry| entry.written.kept)
        .collect()
}

/// `list` written as the product's.
fn product_written(
    run: &mut Recording<'_, ProfileProgram>,
    list: impl IntoIterator<Item = Entry>,
) -> Result<(), Refusal> {
    let list = list.into_iter().map(|entry| entry.written).collect();
    lists::write_product(run, list).map_err(refused)
}

/// **The body `var` taken out of the product**: its read dropped from
/// the slot, or, for a member of a group the product holds, its entry
/// from the `⊔`'s list. The group's copy and its placement stay for the
/// members left, a last one included; the last taken out takes the copy
/// out of the slot. Where `body` is a member of a family, that member
/// alone, and the family where the body asked of is all of it.
fn taken_out(
    run: &mut Recording<'_, ProfileProgram>,
    standing: &RunStanding,
    (node, body): BodyAsked,
    var: VarId,
) -> Result<(), Refusal> {
    let doc = run.doc();
    let not_there = || Refusal::NotInTheProduct {
        node: doc.spoken(node),
    };
    let without = |read: VarId| {
        let mut product = lists::of_the_product(doc);
        product.retain(|entry| entry.var() != read);
        product
    };
    let listed = group::in_product_for(doc, var, body)
        .filter(|listed| listed.shows(doc, body))
        .ok_or_else(not_there)?;
    let member = body.and_then(|body| lists::member_at(doc, var, body));
    if let Some(at) = member {
        let list = listed.list;
        let used = !group::members_taken(doc, standing, var).is_empty();
        let is_it = |held| group::reads_alike(doc, list, held, var);
        let entries = match listed.group() {
            Some(list) => lists::entries(doc, list),
            None => lists::of_the_product(doc),
        };
        let left = lists::without_member(doc, (list, entries), (at, used), &is_it)
            .ok_or_else(not_there)?;
        if listed.group().is_none() {
            return lists::write_product(run, left).map_err(refused);
        }
        if !left.is_empty() {
            let left: Vec<lists::Written> = left.into_iter().map(|entry| entry.kept).collect();
            // A pick of the family is of the members that stay, as long as
            // an entry of it does; a name is of one member.
            let stays = left
                .iter()
                .any(|entry| world::read_var(doc, &entry.read().read).is_some_and(is_it));
            let named = |held, name: Option<&StableName>| {
                is_it(held)
                    && match name {
                        Some(name) => {
                            group::member_named(doc, held, name).is_none_or(|named| named == at)
                        }
                        None => !stays,
                    }
            };
            if let Some(pick) = piece_picked(doc, &[list], &named) {
                return Err(Refusal::PieceRead {
                    node: doc.spoken(node),
                    pick: doc.spoken_var(pick),
                });
            }
            return lists::set_list(run, list, left).map_err(refused);
        }
    }
    let Some(_) = listed.group() else {
        return product_written(run, without(listed.read));
    };
    // A `⊔` left with nothing goes out of the one that lists it.
    let mut out = (var, listed);
    let (list, left) = loop {
        let (body, listed) = &out;
        let is_it = |held| group::reads_alike(doc, listed.list, held, *body);
        let mut left = self::listed(doc, listed.list);
        left.retain(|entry| !world::read_var(doc, &entry.read().read).is_some_and(is_it));
        if !left.is_empty() {
            break (listed.list, left);
        }
        let whole = doc.output(listed.list, 0);
        let within = whole.and_then(|whole| Some((whole, group::in_product(doc, whole)?)));
        match within {
            Some(within) if within.1.group().is_some() => out = within,
            _ => return product_written(run, without(listed.read)),
        }
    };
    let is_it =
        |held, _: Option<&StableName>| group::drawn_as(doc, held) == group::drawn_as(doc, var);
    if let Some(pick) = piece_picked(doc, &[list], &is_it) {
        return Err(Refusal::PieceRead {
            node: doc.spoken(node),
            pick: doc.spoken_var(pick),
        });
    }
    lists::set_list(run, list, left).map_err(refused)
}

/// The pick or selection that names a piece one of the `⊔`s `lists` holds
/// by a read `is_it` answers to, told the piece's own name where one is held,
/// whatever `⊔` lists that one.
fn piece_picked(
    doc: &Doc<ProfileProgram>,
    lists: &[RecipeNodeId],
    is_it: &dyn Fn(VarId, Option<&StableName>) -> bool,
) -> Option<VarId> {
    doc.vars().iter().find_map(|(&var, held)| match held.def() {
        VarDef::Pick(pick) => {
            let mut at = doc
                .operation_of(pick.placement)
                .and_then(|copy| group::list_copied(doc, copy));
            pick.of
                .iter()
                .any(|&read| {
                    let held = at.is_some_and(|list| lists.contains(&list)) && is_it(read, None);
                    at = group::drawn_as(doc, read).and_then(|body| doc.operation_of(body));
                    held
                })
                .then_some(var)
        }
        VarDef::Select(select) => select
            .names
            .iter()
            .any(|name| of_a_piece(doc.read_in(select.body.read), name, lists, is_it))
            .then_some(var),
        _ => None,
    })
}

/// Whether `name` is an entity of a piece one of the `⊔`s `lists` holds by
/// a read `is_it` answers to, under whatever `⊔` lists that one. `read` is
/// where the name is read: a part's own `⊔`, brought in by an instance's
/// copy, is none of this document's.
fn of_a_piece(
    read: ReadIn<'_, ProfileProgram>,
    name: &StableName,
    lists: &[RecipeNodeId],
    is_it: &dyn Fn(VarId, Option<&StableName>) -> bool,
) -> bool {
    if read.parts(name) {
        return false;
    }
    let list = lists.contains(&name.node);
    name.path.iter().any(|seg| match seg {
        RoleSeg::From { read: member, of } => {
            let within = read.within(Level {
                at: name.node,
                read: Some(*member),
                piece: false,
                name: of,
            });
            (list && is_it(*member, Some(of))) || of_a_piece(within, of, lists, is_it)
        }
        _ => false,
    })
}

fn apply(
    run: &mut Recording<'_, ProfileProgram>,
    edit: DocEdit<ProfileProgram>,
) -> Result<(), Refusal> {
    run.apply(edit).map(drop).map_err(refused)
}

fn refused(error: EditError) -> Refusal {
    Refusal::Edit(Box::new(error))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::test_support::{inserted, len, row_of_copies, square};
    use pncad::document::{TargetAxis, VarDecl, VarName, apply as applied, stand, straight};
    use pncad::geom_core::Tol;

    /// **The source written for one placement reads the member it read**,
    /// where two share a source `one = xs[1]`, and where the placement reads
    /// `xs[1]` by an index of its own. The placement then reads it whole, and
    /// nothing else reads it.
    ///
    /// *Breaks if* the new source reads the family: the door refuses it.
    #[test]
    fn a_source_of_a_placements_own_reads_the_same_member() {
        let tol = Tol::witness();
        let doc = Doc::<ProfileProgram>::empty_derived("own-source", tol);
        let (doc, profile) = inserted(&doc, square(0.01), tol);
        let block = Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: straight(),
        };
        let (doc, block) = inserted(&doc, block, tol);
        let (doc, row) = row_of_copies(&doc, block, 2, (TargetAxis::X, 0.03), tol);
        let xs = doc.output(row, 0).expect("the row");
        let member = || BodyRead::member(Operand::Var(xs), &[1]);
        let one = VarName::from_static("one");
        let declare = DocEdit::DeclareVar {
            name: one.clone(),
            def: VarDecl::Source(member()),
        };
        let doc = applied(&doc, &declare, tol).expect("a source").doc;
        let place = |doc: &Doc<ProfileProgram>, read: BodyRead<Formula>| {
            let node = Node::place(read, Operand::Var(VarId::WORLD), stand().bundle());
            inserted(doc, node, tol)
        };
        let (doc, shared) = place(&doc, Operand::Name(one.clone()).into());
        let (doc, _) = place(&doc, Operand::Name(one).into());
        let (doc, indexed) = place(&doc, member());
        for placement in [shared, indexed] {
            let mut run = Recording::start(&doc, tol);
            let own = own_source(&mut run, placement).expect("a source of its own");
            let after = run.doc();
            assert_eq!(after.plain_copies_of(own), [placement]);
            let Some(Node::Place { source, .. }) = after.node(placement) else {
                panic!("the placement stays")
            };
            assert!(!source.is_indexed(), "it reads the source whole");
            let read = after.source(own).expect("a source");
            let at = after.written_body(read, Operand::Var(read.read)).at;
            assert_eq!((read.read, at), (xs, vec![Formula::count(1)]));
        }
    }
}
