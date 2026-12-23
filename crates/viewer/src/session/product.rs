//! **The product's door**: how a body comes into what the document
//! makes, how it is taken out, and whether an act that answers a
//! failure clears it.
//!
//! Every act here is staged on a scratch copy of the committed document
//! before it is recorded ([`DocSession::staged`]), so the control that
//! offers one asks the act itself whether it lands
//! ([`DocSession::lands`]) and what it leaves ([`DocSession::clears`]).
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::collections::BTreeSet;

use pncad::document::{
    Bodies, BodyRead, CancelToken, Doc, DocEdit, EditError, Evaluation, Moved, Node, Operand,
    OperandSlot, ProductErrorKind, ProfileProgram, RecipeNodeId, Recorded, Recording, SlotId,
    SlotValue, Speaker, VarDef, VarId, product_recorded,
};
use pncad::prelude::{RoleSeg, StableName};

use super::{
    Current, DocSession, OpOutcome, PlaceTarget, Refusal, SessionOp, Takeover, retarget, select,
};
use crate::generation::Settled;
use crate::group::{self, Group, InWorld, Replaced, Rewrite, Several};
use crate::recourse::Answers;
use crate::world::{self, RunStanding};

/// **The product door on one body**, as its control says it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductAct {
    /// The control's label, naming every body the act brings.
    pub label: String,
    /// Whether it brings more to a body the product has: to a group that
    /// has its `⊔`, or to the copy of a body others are mated to since.
    pub joins: bool,
    /// Why the act does not land, in the words of its own refusal.
    pub held: Option<String>,
}

/// **An act staged on a scratch document**, not yet recorded.
pub(super) struct Staged {
    pub(super) recorded: Recorded<ProfileProgram>,
    moved: Moved,
    seed: Option<crate::evalseam::Seed>,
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
}

impl Door {
    /// The branch the body `read` names takes in `doc`, `product` what
    /// the product reads.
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
        product: &[VarId],
        read: VarId,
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
        let in_product = |copy: VarId| {
            product
                .iter()
                .any(|&held| world::same_body(doc, held, copy))
        };
        let already = |node| {
            Err(Refusal::InTheProduct {
                copy: doc.spoken(node),
            })
        };
        if doc.space_of(body) == Some(VarId::WORLD) {
            if !in_product(body) {
                return Ok(Self::Add(body));
            }
            // A copy of a body others are mated to since: they join it.
            let placement = group::drawn_as(doc, body).and_then(|drawn| doc.operation_of(drawn));
            let source = placement
                .and_then(|placement| doc.copied_read(placement))
                .map(|read| doc.through_sources(read).read);
            if let Some(source) = source
                && let Some(group) =
                    Group::of(doc, standing, source, product, placement).map_err(which)?
                && placement.is_some_and(|at| group.in_world == InWorld::OfOneMember(at))
            {
                has_values(doc, standing, &group)?;
                return Ok(Self::Group(Box::new(group)));
            }
            return already(node);
        }
        let group = Group::of(doc, standing, read, product, None).map_err(which)?;
        if let Some(group) = group {
            has_values(doc, standing, &group)?;
            return match &group.in_world {
                InWorld::Apart(copies) => Err(Refusal::GroupApart {
                    copies: copies.iter().map(|&copy| doc.spoken(copy)).collect(),
                }),
                InWorld::OfOneMemberTwice(copies) => Err(Refusal::WhichCopy {
                    copies: copies.iter().map(|&copy| doc.spoken(copy)).collect(),
                }),
                InWorld::OfAnEarlierBody { copy, now } => Err(Refusal::CopiesAnEarlierBody {
                    copy: doc.spoken(*copy),
                    now: doc.spoken(*now),
                }),
                InWorld::Copies(copies)
                    if group.is_written()
                        && !product.iter().any(|&held| group.holds(doc, held)) =>
                {
                    match copies.iter().find(|&&copy| in_product(copy)) {
                        Some(&copy) => already(doc.operation_of(copy).unwrap_or(node)),
                        None => Ok(Self::Group(Box::new(group))),
                    }
                }
                InWorld::Nowhere | InWorld::Copies(_) | InWorld::OfOneMember(_) => {
                    Ok(Self::Group(Box::new(group)))
                }
            };
        }
        let world_copies = world::world_copies_of_read(doc, &Operand::Var(body));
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
        if let Some(placement) = placement
            && let Some(copy) = world::movable_into_world(doc, placement)
        {
            return Ok(Self::IntoWorld { placement, copy });
        }
        super::placeable(doc, &Operand::Var(body))?;
        Ok(Self::Place(body))
    }

    /// What the act does, by name: the bodies it brings that the product
    /// does not hold, and each member it replaces with what that has
    /// become; `read` is the body it was asked of.
    fn says(&self, doc: &Doc<ProfileProgram>, read: VarId) -> String {
        let Self::Group(group) = self else {
            return format!("Add {} to the product", group::named(doc, &[read]));
        };
        let product = world::product_reads(doc);
        let held = matches!(&group.in_world, InWorld::Copies(copies)
            if copies.iter().any(|copy| product.contains(copy)));
        let added = if held {
            group::named(doc, &group.arriving())
        } else {
            group.said(doc)
        };
        let swapped: Vec<String> = group
            .swapped()
            .map(|Replaced { was, now }| {
                format!(
                    "{} with {}",
                    group::named(doc, &[*was]),
                    group::named(doc, now)
                )
            })
            .collect();
        let swapped = swapped.join(" and ");
        let changed = group.placements_changed(doc);
        match (added.is_empty(), swapped.is_empty()) {
            (true, false) => format!("Replace {swapped} in the product{changed}"),
            (false, false) => {
                format!("Add {added} to the product{changed}, replacing {swapped}")
            }
            (true, true) => format!("Add {} to the product", group.said(doc)),
            (false, true) => {
                format!("Add {added} to the product{changed}")
            }
        }
    }
}

impl DocSession {
    /// **An act a failure offers, staged** on a scratch copy of the
    /// committed document and recorded nowhere: `None` where it writes
    /// nothing. `held` says which drawn copies a pick outside the
    /// document holds a name on.
    ///
    /// # Errors
    ///
    /// The act's own refusal.
    pub(super) fn staged(
        &self,
        op: &SessionOp,
        held: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Result<Option<Staged>, Refusal> {
        let doc = self.committed_doc();
        match op {
            SessionOp::AddToProduct { node, body } => {
                if self.run_standing().lacks(*node) {
                    return Err(Refusal::NoValue {
                        node: doc.spoken(*node),
                    });
                }
                let mut read = Some(read_of(doc, *node, *body)?);
                self.staged_doors(held, |_, _| read.take())
            }
            SessionOp::ProductIntoWorld => self.staged_doors(held, |doc, product| {
                world::strays_of(doc, product).first().copied()
            }),
            SessionOp::TakeFromProduct { node, body } => {
                let var = read_of(doc, *node, *body)?;
                self.staged_edits(|run| taken_out(run, *node, var))
            }
            SessionOp::IntoOwnSpace { placement } => {
                super::target_change_held(doc, *placement, PlaceTarget::NewSpace)?;
                self.staged_edits(|run| {
                    retarget(run, *placement, &PlaceTarget::NewSpace).map_err(refused)
                })
            }
            SessionOp::EditProfile {
                node,
                base,
                loops,
                ids,
            } => match self.set_program_of(*node, base, loops.clone(), ids.clone())? {
                Some(edit) => self.staged_edits(|run| apply(run, edit)),
                None => Ok(None),
            },
            SessionOp::AssertQuieting { quieting } => {
                self.staged_creation(self.assert_quieting(quieting.clone())?)
            }
            SessionOp::EachMember(each) => self.staged_creation(self.each_member(each.clone())?),
            SessionOp::AcceptPartVersion { id } => {
                let edits = self.accepted_version(*id)?;
                self.staged_edits(|run| edits.into_iter().try_for_each(|edit| apply(run, edit)))
            }
            _ => unreachable!("no failure offers this act: {op:?}"),
        }
    }

    /// The product door on each body `next` names, given the document and
    /// what the product reads as each act leaves them, one action. The
    /// slot is written once, after the last: a `⊔` over bodies in two
    /// spaces is never written on the way.
    fn staged_doors(
        &self,
        held: &dyn Fn(RecipeNodeId) -> bool,
        mut next: impl FnMut(&Doc<ProfileProgram>, &[VarId]) -> Option<VarId>,
    ) -> Result<Option<Staged>, Refusal> {
        let standing = self.run_standing();
        let mut moved = Moved::default();
        let mut seed = None;
        let staged = self.staged_edits(|run| {
            let was = world::product_reads(run.doc());
            let mut product = was.clone();
            while let Some(read) = next(run.doc(), &product) {
                let door = Door::of(run.doc(), &standing, &product, read)?;
                product =
                    self.write_door(run, door, read, product, held, (&mut moved, &mut seed))?;
                assert!(
                    !world::strays_of(run.doc(), &product).contains(&read),
                    "the product door brings the body it is asked for into the world"
                );
            }
            if product == was {
                return Ok(());
            }
            let bodies: Vec<Operand> = product.into_iter().map(Operand::Var).collect();
            super::write_product(run, &bodies).map_err(refused)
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
        let mut run = Recording::start(self.committed_doc(), self.tol);
        action(&mut run)?;
        let recorded = run.finish().map_err(refused)?;
        Ok((!recorded.edits.is_empty()).then_some(Staged {
            recorded,
            moved: Moved::default(),
            seed: None,
        }))
    }

    /// A creation's run, recorded nowhere.
    fn staged_creation(&self, creating: super::Creating) -> Result<Option<Staged>, Refusal> {
        self.staged_edits(|run| creating(run, &|_| false).map(drop).map_err(refused))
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
        match self.staged(op, &|node| held.contains(&node)) {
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

    /// `door` written on `run`: what the product `was` reads after it,
    /// what the door brings where it read the body `read` names, or after
    /// the rest.
    fn write_door(
        &self,
        run: &mut Recording<'_, ProfileProgram>,
        door: Door,
        read: VarId,
        was: Vec<VarId>,
        held: &dyn Fn(RecipeNodeId) -> bool,
        (moved, seed): (&mut Moved, &mut Option<crate::evalseam::Seed>),
    ) -> Result<Vec<VarId>, Refusal> {
        let doc = run.doc();
        let replaced: Vec<VarId> = was
            .iter()
            .copied()
            .filter(|&at| match &door {
                Door::Group(group) => group.holds(doc, at),
                Door::Add(_) | Door::IntoWorld { .. } | Door::Place(_) => {
                    world::same_body(doc, at, read)
                }
            })
            .collect();
        let copy = match door {
            Door::Add(copy) => copy,
            Door::IntoWorld { placement, copy } => {
                self.write_into_world(run, placement)?;
                // The product goes on reading the copy, or the piece of
                // it, where it stands now.
                if !replaced.is_empty() {
                    return Ok(was);
                }
                copy
            }
            Door::Place(body) => {
                super::placed_in_world(run, Operand::Var(body)).map_err(refused)?
            }
            Door::Group(group) => self.write_group(run, &group, &was, held, (moved, seed))?,
        };
        let mut product: Vec<VarId> = Vec::new();
        for at in was {
            let now = if replaced.contains(&at) { copy } else { at };
            if !product.contains(&now) {
                product.push(now);
            }
        }
        if !product.contains(&copy) {
            product.push(copy);
        }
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
            .filter(|&space| doc.node(space).is_some_and(crate::graph::is_new_space))
            .filter(|&space| self.minted_for(space, placement));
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

    /// **`group` as one body in the world**: its `⊔`, written or added
    /// to, and the world's copy of that, placed by the identity bundle
    /// or, where one member has a copy there, that copy re-pointed onto
    /// the `⊔`. No member is touched.
    fn write_group(
        &self,
        run: &mut Recording<'_, ProfileProgram>,
        group: &Group,
        product: &[VarId],
        held: &dyn Fn(RecipeNodeId) -> bool,
        (moved, seed): (&mut Moved, &mut Option<crate::evalseam::Seed>),
    ) -> Result<VarId, Refusal> {
        let doc = run.doc();
        for replaced in &group.replaced {
            let is_it = |read: VarId| group::drawn_as(doc, read) == Some(replaced.was);
            if let Some(pick) = piece_picked(doc, &is_it)
                && let Some(node) = doc.operation_of(replaced.was)
            {
                return Err(Refusal::PieceRead {
                    node: doc.spoken(node),
                    pick: doc.spoken_var(pick),
                });
            }
        }
        let joining = group.joining.iter().flat_map(|member| member.entries(doc));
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
                    let members = Bodies::Spelled(entries);
                    apply(
                        run,
                        DocEdit::SetMembers {
                            node: list,
                            members,
                        },
                    )?;
                }
                node
            }
            None => {
                let members = Bodies::Spelled(joining.collect());
                run.insert(Node::Assemble { members }).map_err(refused)?
            }
        };
        assert!(
            group::lists_each_body_once(run.doc(), &self.run_standing(), list),
            "a group's `⊔` lists each body once, as the latest body it has become"
        );
        let place = match &group.in_world {
            InWorld::Copies(copies) => {
                let copy = copies
                    .iter()
                    .find(|copy| product.contains(copy))
                    .or(copies.first());
                let Some(&copy) = copy else {
                    unreachable!("a group in the world has a copy there")
                };
                return Ok(copy);
            }
            InWorld::Nowhere => {
                return super::placed_in_world(run, Operand::Node(list)).map_err(refused);
            }
            InWorld::OfOneMember(place) => *place,
            InWorld::Apart(_) | InWorld::OfOneMemberTwice(_) | InWorld::OfAnEarlierBody { .. } => {
                unreachable!("the door refuses a group no one placement answers for")
            }
        };
        let source = own_source(run, place)?;
        let Some(copy) = run.doc().output(place, 0) else {
            unreachable!("a placement defines its copy")
        };
        Takeover::source(run.doc(), source).stranded_pick(run.doc())?;
        let mut taken = run
            .take_over(
                &[source],
                &Operand::Node(list),
                &[],
                (&self.eval_options(), &CancelToken::new()),
                self.memo().as_deref(),
                held,
            )
            .map_err(refused)?;
        moved.0.append(&mut taken.moved.0);
        *seed = taken.evaluation.take().map(crate::evalseam::Seed::of);
        Ok(copy)
    }

    /// **The product door on the body `node` draws**, as its control
    /// says it: the label naming every body one press brings, and the
    /// act's own refusal where it does not land. `None` for a node with
    /// no body. Read once per moment and body.
    pub fn product_act(
        &self,
        node: RecipeNodeId,
        body: Option<u32>,
    ) -> Settled<Option<ProductAct>> {
        self.off_the_run(&self.product_acts, &(node, body), || {
            let doc = self.committed_doc();
            let read = read_of(doc, node, body).ok()?;
            let door = Door::of(doc, &self.run_standing(), &world::product_reads(doc), read);
            let label = match &door {
                Ok(door @ Door::Group(_)) => door.says(doc, read),
                _ => crate::recourse::ADD_TO_THE_PRODUCT.to_owned(),
            };
            let joins = matches!(&door, Ok(Door::Group(group))
                if (group.list.is_some() && !group.is_written())
                    || doc.space_of(read) == Some(VarId::WORLD));
            let held = door
                .and_then(|_| self.recordable(&SessionOp::AddToProduct { node, body }))
                .err()
                .map(|refusal| self.words(&refusal));
            Some(ProductAct { label, joins, held })
        })
    }

    /// `refusal`, in the committed document's words.
    fn words(&self, refusal: &Refusal) -> String {
        let by = Speaker::of(self.committed_doc());
        crate::tree::said(&refusal.said(by, None))
    }

    /// Whether `op`, an act a failure offers, lands on the committed
    /// document. Asked once per landed document; a part's new version is
    /// asked of its plan alone, its edits not applied.
    pub fn lands(&self, op: &SessionOp) -> bool {
        // Read off the folder's last read as well as the document, so
        // asked each time, of the plan alone.
        if let SessionOp::AcceptPartVersion { id } = op {
            return self
                .accepted_version(*id)
                .is_ok_and(|edits| !edits.is_empty());
        }
        self.asked(op, None, || {
            self.recordable(op).is_ok_and(|staged| staged.is_some())
        })
    }

    /// **Whether one press of `op` answers the failure `answers`**: it
    /// lands, that failure is gone, and it raises no other. Judged on a
    /// scratch document: `op` staged on the committed one, that
    /// evaluated from the landed run, and the failures of the two
    /// compared: each node's own, the product's, and the bodies nothing
    /// uses. Asked once per landed document, and `false` while the run
    /// is not the committed document's.
    pub fn clears(&self, answers: Answers, op: &SessionOp) -> bool {
        self.current().is_some_and(|current| {
            self.asked(op, Some(answers), || {
                self.leaves_clear(current.run, answers, op)
            })
        })
    }

    fn asked(
        &self,
        op: &SessionOp,
        answers: Option<Answers>,
        derive: impl FnOnce() -> bool,
    ) -> bool {
        self.asked
            .get_or(self.moment(), &(op.clone(), answers), derive)
    }

    /// `op` staged, where the history would record it: every check the
    /// commit makes passes, the shared validator's included.
    fn recordable(&self, op: &SessionOp) -> Result<Option<Staged>, Refusal> {
        let staged = self.staged(op, &|_| false)?;
        if let Some(staged) = &staged {
            pncad::workspace::Version::of(&staged.recorded.doc, self.tol)?;
        }
        Ok(staged)
    }

    fn leaves_clear(&self, run: &super::LandedRun, answers: Answers, op: &SessionOp) -> bool {
        let Ok(Some(staged)) = self.recordable(op) else {
            return false;
        };
        let doc = &staged.recorded.doc;
        let after: Evaluation<f64> = pncad::document::evaluate(
            doc,
            Some(&run.evaluation),
            &CancelToken::new(),
            &self.eval_options(),
            self.tol,
        );
        let failed = |doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>| -> BTreeSet<RecipeNodeId> {
            doc.ids()
                .into_iter()
                // failure-read: admitted — asks only which nodes of a scratch run failed, and
                // says none of them.
                .filter(|&id| crate::tree::own_error(id, ev).is_some())
                .collect()
        };
        let (was, now) = (failed(&run.doc, &run.evaluation), failed(doc, &after));
        if !now.is_subset(&was) {
            return false;
        }
        let unused = |doc: &Doc<ProfileProgram>| -> BTreeSet<RecipeNodeId> {
            doc.unused()
                .operations
                .into_iter()
                // An emptied space a person made draws nothing.
                .filter(|&id| world::body_read(doc, id, Some(0)).is_some())
                .collect()
        };
        let idle = unused(doc);
        if !idle.is_subset(&unused(&run.doc)) {
            return false;
        }
        // The product makes a body, or fails on a node that had failed:
        // that node's own failure is what is left to answer.
        // standing-read: admitted — a scratch run's product, asked for its kind of refusal
        // alone and drawn nowhere.
        let gather = product_recorded(doc, &after, self.tol)
            .err()
            .map(|e| e.kind());
        let before = run.gather.as_ref().err().map(|e| e.kind());
        let reads_a_failure = matches!(
            gather,
            Some(ProductErrorKind::ReadFailed | ProductErrorKind::ReadPoisoned)
        );
        let gathers = match answers {
            Answers::Product => {
                let own = world::products_own_list(doc).is_some_and(|list| now.contains(&list));
                gather.is_none() || (reads_a_failure && world::strays(doc).is_empty() && !own)
            }
            Answers::Node(_) | Answers::Unused(_) | Answers::Probe => {
                gather.is_none() || gather == before || (before.is_some() && reads_a_failure)
            }
        };
        let answered = match answers {
            Answers::Node(node) => !now.contains(&node),
            Answers::Unused(node) => !idle.contains(&node),
            Answers::Product | Answers::Probe => true,
        };
        gathers && answered
    }

    /// **Why a copy in the world has no "Into a space of its own"**, and
    /// the steps to it: `None` where one press gives it one and raises no
    /// failure. Read once per moment and placement.
    pub fn own_space_held(&self, placement: RecipeNodeId) -> Settled<Option<&'static str>> {
        self.off_the_run(&self.own_spaces, &placement, || {
            self.own_space_asked(placement)
        })
    }

    fn own_space_asked(&self, placement: RecipeNodeId) -> Option<&'static str> {
        let op = SessionOp::IntoOwnSpace { placement };
        if self.clears(Answers::Probe, &op) {
            return None;
        }
        let doc = self.committed_doc();
        Some(
            if super::target_change_held(doc, placement, PlaceTarget::NewSpace).is_err() {
                "Its own mates or values read the world, so it cannot leave alone: edit the placement \
                 and strike or re-pick them first"
            } else if doc
                .output(placement, 0)
                .is_some_and(|copy| world::product_read_of(doc, copy).is_some())
            {
                "The product reads it, so take it out of the product first, then give it a space \
                 of its own"
            } else {
                "Another body reads it where it stands: strike or re-pick what reads it first"
            },
        )
    }
}

impl Current<'_> {
    /// [`DocSession::clears`] on this run's document.
    pub(crate) fn clears(self, answers: Answers, op: &SessionOp) -> bool {
        self.session.clears(answers, op)
    }

    /// [`DocSession::lands`] on this run's document.
    pub(crate) fn lands(self, op: &SessionOp) -> bool {
        self.session.lands(op)
    }

    /// [`DocSession::product_act`]'s label for the body `node` draws, on
    /// the row that names it.
    pub(crate) fn unused_label(self, node: RecipeNodeId) -> Option<String> {
        self.session
            .product_act(node, None)
            .answer
            .map(|act| act.label)
    }

    /// The label of the product door on the body `node` draws, every
    /// body it brings named.
    pub(crate) fn add_label(self, node: RecipeNodeId) -> Option<String> {
        let doc = self.doc();
        let read = read_of(doc, node, None).ok()?;
        let door = Door::of(doc, self.run_standing(), &world::product_reads(doc), read).ok()?;
        Some(door.says(doc, read))
    }

    /// **What one press brings into the world for a product reading
    /// bodies outside it**, as its control names it, or the refusal in
    /// words where a body has no way there.
    pub(crate) fn into_world_label(self) -> Result<String, String> {
        let doc = self.doc();
        let strays = world::strays(doc);
        let mut brought: Vec<VarId> = Vec::new();
        let mut places = String::new();
        let mut moves = true;
        for &stray in &strays {
            let door = Door::of(doc, self.run_standing(), &world::product_reads(doc), stray)
                .map_err(|refusal| self.session.words(&refusal))?;
            moves &= matches!(door, Door::IntoWorld { .. });
            let bodies: Vec<VarId> = match &door {
                Door::Group(group) => group.members().collect(),
                Door::Add(_) | Door::IntoWorld { .. } | Door::Place(_) => vec![stray],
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

/// The click the door asks for, where a body has become several.
fn which(several: Several) -> Refusal {
    Refusal::WhichBody {
        was: several.was,
        now: several.now,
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

/// **The source `placement` alone reads**: the one it has, or, where
/// another placement reads that too, one of its own of the same body, so
/// that re-pointing it moves nothing else.
fn own_source(
    run: &mut Recording<'_, ProfileProgram>,
    placement: RecipeNodeId,
) -> Result<VarId, Refusal> {
    let source = |doc: &Doc<ProfileProgram>| {
        doc.copied_read(placement)
            .and_then(|read| Some(doc.source_steps(read).last()?.0))
            .unwrap_or_else(|| unreachable!("a placement copies its body through a source"))
    };
    let doc = run.doc();
    let shared = source(doc);
    if doc.plain_copies_of(shared) == [placement] {
        return Ok(shared);
    }
    let body = BodyRead::plain(Operand::Var(doc.through_sources(shared).read));
    apply(
        run,
        DocEdit::SetParam {
            node: placement,
            slot: SlotId::Operand(OperandSlot::Source),
            value: SlotValue::Read(Operand::Source(Box::new(body))),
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

/// What the `⊔` `list` lists, as authored.
fn listed(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
) -> Vec<pncad::document::Spell<pncad::document::BodyRead<pncad::document::Formula>>> {
    match doc.node(list).map(|node| node.authored(doc)) {
        Some(Node::Assemble { members }) => match members {
            Bodies::Spelled(members) => members,
            Bodies::Family(read) => vec![pncad::document::Spell::All(read)],
        },
        _ => unreachable!("a group's list is a `⊔`"),
    }
}

/// **The body `var` taken out of the product**: its read dropped from
/// the slot, or, for a member of a group the product holds, its entry
/// from the `⊔`'s list. The group's copy and its placement stay for the
/// members left, a last one included; the last taken out takes the copy
/// out of the slot.
fn taken_out(
    run: &mut Recording<'_, ProfileProgram>,
    node: RecipeNodeId,
    var: VarId,
) -> Result<(), Refusal> {
    let doc = run.doc();
    let without = |read: VarId| world::product_without(doc, read);
    if let Some(read) = world::product_read_of(doc, var) {
        return super::write_product(run, &without(read)).map_err(refused);
    }
    // A `⊔` left with nothing goes out of the one that lists it.
    let mut out = var;
    let (list, left) = loop {
        let Some((list, copy)) = group::listed_in_product(doc, out) else {
            return Err(Refusal::NotInTheProduct {
                node: doc.spoken(node),
            });
        };
        let body = group::drawn_as(doc, out);
        let mut left = listed(doc, list);
        left.retain(|entry| {
            !world::read_var(doc, &entry.read().read)
                .is_some_and(|read| group::drawn_as(doc, read) == body)
        });
        if !left.is_empty() {
            break (list, left);
        }
        match doc.output(list, 0) {
            Some(whole) if group::listed_in_product(doc, whole).is_some() => out = whole,
            _ => return super::write_product(run, &without(copy)).map_err(refused),
        }
    };
    let body = group::drawn_as(doc, var);
    if let Some(pick) = piece_picked(doc, &|read| group::drawn_as(doc, read) == body) {
        return Err(Refusal::PieceRead {
            node: doc.spoken(node),
            pick: doc.spoken_var(pick),
        });
    }
    apply(
        run,
        DocEdit::SetMembers {
            node: list,
            members: Bodies::Spelled(left),
        },
    )
}

/// The pick or selection that names a piece some `⊔` holds by a read
/// `is_it` answers to.
fn piece_picked(doc: &Doc<ProfileProgram>, is_it: &dyn Fn(VarId) -> bool) -> Option<VarId> {
    doc.vars().iter().find_map(|(&var, held)| match held.def() {
        VarDef::Pick(pick) => pick.of.iter().any(|&read| is_it(read)).then_some(var),
        VarDef::Select(select) => select
            .names
            .iter()
            .any(|name| of_a_piece(doc, name, is_it))
            .then_some(var),
        _ => None,
    })
}

/// Whether `name` is an entity of a piece a `⊔` holds by a read `is_it`
/// answers to, under whatever `⊔` lists that one.
fn of_a_piece(doc: &Doc<ProfileProgram>, name: &StableName, is_it: &dyn Fn(VarId) -> bool) -> bool {
    let list = matches!(doc.node(name.node), Some(Node::Assemble { .. }));
    name.path.iter().any(|seg| match seg {
        RoleSeg::From { read, of } => (list && is_it(*read)) || of_a_piece(doc, of, is_it),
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
