//! **A document's results, kept for its next runs** ([`KeptResults`]): the
//! evaluator's half of [`kept`], which says what stays. Here is what a
//! result is, and what its keys leave out.
//!
//! **An equal key is an equal result, its record with it.** A node's keys
//! hold everything its operation read but for these, which each kept result
//! is held to beside them ([`KeptRun::ask`]):
//!
//! - **The options an operation reads and no key hashes**, and the document:
//!   a store is of one of each ([`PriorSeat`]), and a run of another is
//!   served nothing.
//! - **The build of the part that an instance copies**, which its keys name
//!   by reference alone. It is kept with its instance's result, and that is
//!   served over that same build.
//! - **What a clearance read of the `f64` rebuild** (`rebuild_read`).
//! - **For a refusal, the work it was allowed and whether it looked for what
//!   builds in its place.** An answer serves a run at any.
//! - **The members that a family gathers.** It is served where they are the
//!   very ones that the run was handed ([`KeptRun::family`]).
//!
//! A run whose steps cannot run at once (a symbolic session, a shape report)
//! takes and leaves nothing: what it decides is written where it decides.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use geom_core::{Decide, WorkAllowance};

use super::kept::{self, Asked, RunOf, Versions, Wake};
use super::parts::{Carried, PartValue};
use super::{
    ContentKey, EvalOptions, FamilyResult, NamingKey, NodeResult, PriorRefusal, PriorSeat,
};
use crate::doc::Doc;
use crate::{DocRef, ProfileProgram, RecipeNodeId, VarId};

/// What a kept result is of.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    /// A node, at the index values of one member where it is a family's.
    Node(RecipeNodeId, Vec<(VarId, i64)>),
    /// A part, built.
    Part(DocRef),
}

/// A node's two keys; a part, whose reference is its content, has none.
type Keys = Option<(ContentKey, NamingKey)>;

/// What a node's keys leave out of what its result was made from.
struct Terms {
    /// The build of the part it copies.
    copies: Option<Arc<super::parts::Refusals>>,
    allowance: WorkAllowance<'static>,
    remedies: bool,
}

/// A result.
enum Made<T: topo::AtRestPolicy + Decide> {
    Node(NodeResult<T>, Terms),
    Part(PartValue<T>),
}

type Results<T> = Versions<Place, Keys, Made<T>>;
type Claim<T> = kept::Claim<Place, Keys, Made<T>>;
type Stay<T> = kept::Stay<Place, Keys, Made<T>>;

struct Store<T: topo::AtRestPolicy + Decide> {
    /// What its first run was of.
    seat: OnceLock<PriorSeat>,
    results: Results<T>,
    /// What each part charges a run ([`super::parts::PartStore`]).
    charges: Mutex<Carried<T>>,
    /// [`KeptResults::rehearsing`].
    #[cfg(any(test, feature = "test-support"))]
    before: Option<Before>,
}

/// [`super::Rehearsal::before`].
#[cfg(any(test, feature = "test-support"))]
type Before = Arc<dyn Fn(RecipeNodeId) + Send + Sync>;

/// **The results of one document's runs**, held past the run that made
/// each and handed to those after it ([`super::evaluate_kept`]). A clone is
/// the same store.
///
/// It is of the document and the options of its first run; a run of another
/// document, or at options that change what an operation makes, is served
/// nothing, and says so ([`super::Evaluation::prior_refused`]).
///
/// What the runs of trials ([`super::RunOf::Trial`]) used stays while the
/// handle that they ran over is held, or a clone of it, where it is one of
/// [`Self::trying`]'s. Over any other it goes as the trial ends.
pub struct KeptResults<T: topo::AtRestPolicy + Decide>(Arc<Store<T>>, Option<Arc<Stay<T>>>);

impl<T: topo::AtRestPolicy + Decide> Clone for KeptResults<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0), self.1.clone())
    }
}

impl<T: topo::AtRestPolicy + Decide> Default for KeptResults<T> {
    fn default() -> Self {
        Self(
            Arc::new(Store {
                seat: OnceLock::new(),
                results: Versions::default(),
                charges: Mutex::new(Carried::none()),
                #[cfg(any(test, feature = "test-support"))]
                before: None,
            }),
            None,
        )
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: topo::AtRestPolicy + Decide> KeptResults<T> {
    /// An empty store whose runs call `before` as
    /// [`super::Rehearsal::before`] says, where a caller has no hand on
    /// their options.
    pub fn rehearsing(before: impl Fn(RecipeNodeId) + Send + Sync + 'static) -> Self {
        Self(
            Arc::new(Store {
                seat: OnceLock::new(),
                results: Versions::default(),
                charges: Mutex::new(Carried::none()),
                before: Some(Arc::new(before)),
            }),
            None,
        )
    }
}

/// It says how much it holds, and no result.
impl<T: topo::AtRestPolicy + Decide> core::fmt::Debug for KeptResults<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("KeptResults")
            .field("held", &self.0.results.held())
            .finish_non_exhaustive()
    }
}

impl<T: topo::AtRestPolicy + Decide> KeptResults<T> {
    /// **Another store that holds what this one does by now**, for a test
    /// that runs one request twice.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn forked(&self) -> Self {
        let charges = self
            .0
            .charges
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let forked = Store {
            seat: self.0.seat.clone(),
            results: self.0.results.forked(),
            charges: Mutex::new(charges.clone()),
            before: self.0.before.clone(),
        };
        Self(Arc::new(forked), None)
    }

    /// **The same store, holding on to what trials over this handle use**,
    /// until it and its clones are dropped: who offers what was tried holds it
    /// beside the offer, so the act is pressed for nothing while that stands.
    #[must_use]
    pub fn trying(&self) -> Self {
        Self(Arc::clone(&self.0), Some(Arc::new(self.0.results.stay())))
    }

    /// A run of `doc` at `opts` over this store.
    ///
    /// # Errors
    ///
    /// Why it takes nothing from it.
    pub(super) fn run(
        &self,
        doc: &Doc<ProfileProgram>,
        opts: &EvalOptions,
        state: RunOf,
    ) -> Result<KeptRun<T>, PriorRefusal> {
        let seat = PriorSeat::of(doc, opts, None);
        // A refusal is held to its allowance where it is served.
        let seat = PriorSeat {
            refused_at: None,
            ..seat
        };
        let of = self.0.seat.get_or_init(|| seat);
        if let Some(refused) = PriorRefusal::of(doc, of, opts) {
            return Err(refused);
        }
        let charges = self
            .0
            .charges
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Ok(KeptRun {
            store: self.clone(),
            charges: charges.clone(),
            run: self.0.results.run(state, self.1.as_deref()),
            allowance: opts.allowance,
            remedies: opts.remedies,
            #[cfg(any(test, feature = "test-support"))]
            before: (opts.rehearsal.as_ref())
                .and_then(|rehearsal| rehearsal.before.clone())
                .or_else(|| self.0.before.clone()),
        })
    }
}

/// **One run over a document's kept results.**
pub(crate) struct KeptRun<T: topo::AtRestPolicy + Decide> {
    store: KeptResults<T>,
    charges: Carried<T>,
    run: kept::Run<Place, Keys, Made<T>>,
    allowance: WorkAllowance<'static>,
    remedies: bool,
    #[cfg(any(test, feature = "test-support"))]
    before: Option<Before>,
}

/// **A step whose result is kept once it is made.** Dropped without one,
/// another run may start it.
pub(crate) struct Start<T: topo::AtRestPolicy + Decide> {
    claim: Claim<T>,
    terms: Terms,
}

impl<T: topo::AtRestPolicy + Decide> KeptRun<T> {
    /// What is known of the parts' charges.
    pub(super) fn charges(&self) -> &Carried<T> {
        &self.charges
    }

    /// `charges`, for the runs after this one.
    pub(super) fn charged(&self, charges: &Carried<T>) {
        let mut held = (self.store.0.charges.lock()).unwrap_or_else(PoisonError::into_inner);
        held.charged(charges);
    }

    /// What this run's node is made on, which copies the part build `copies`
    /// where it copies one.
    fn terms(&self, copies: Option<Arc<super::parts::Refusals>>) -> Terms {
        Terms {
            copies,
            allowance: self.allowance,
            remedies: self.remedies,
        }
    }

    /// [`kept::Run::ask`], or, where the step `looks` alone,
    /// [`kept::Run::look`], which answers `Start(None)`.
    fn asks(
        &self,
        (looks, wake): (bool, &Arc<dyn Wake>),
        place: &Place,
        keys: Keys,
        serves: impl Fn(&Made<T>) -> bool,
    ) -> Asked<Arc<Made<T>>, Option<Claim<T>>> {
        if looks {
            match self.run.look(place, &keys, serves, wake) {
                Asked::Start(()) => Asked::Start(None),
                Asked::Held(made) => Asked::Held(made),
                Asked::Wait(on) => Asked::Wait(on),
            }
        } else {
            match self.run.ask(place, keys, serves, wake) {
                Asked::Start(claim) => Asked::Start(Some(claim)),
                Asked::Held(made) => Asked::Held(made),
                Asked::Wait(on) => Asked::Wait(on),
            }
        }
    }

    /// **The result of `id` at `at` under its keys**, over the part build
    /// `copies` where it copies one, `serves` holding a value to what else its
    /// keys leave out; the step to work it out is `None` where this one
    /// `looks` alone.
    pub(super) fn ask(
        &self,
        (id, at): (RecipeNodeId, &[(VarId, i64)]),
        keys: (ContentKey, NamingKey),
        copies: Option<Arc<super::parts::Refusals>>,
        serves: impl Fn(&super::NodeValue<T>) -> bool,
        (looks, wake): (bool, &Arc<dyn Wake>),
    ) -> Asked<NodeResult<T>, Option<Start<T>>> {
        let terms = self.terms(copies);
        let asked = self.asks(
            (looks, wake),
            &Place::Node(id, at.to_vec()),
            Some(keys),
            |made| match made {
                Made::Node(NodeResult::Ok(value), theirs) => {
                    terms.copies_as(theirs) && serves(value)
                }
                // Nothing else is read before an operation refuses: what a
                // clearance reads of the rebuild, it says in its value.
                Made::Node(_, theirs) => {
                    terms.copies_as(theirs)
                        && (terms.allowance, terms.remedies) == (theirs.allowance, theirs.remedies)
                }
                Made::Part(_) => false,
            },
        );
        match asked {
            Asked::Held(made) => match &*made {
                Made::Node(result, _) => Asked::Held(result.clone()),
                Made::Part(_) => unreachable!("a node's place holds no part"),
            },
            Asked::Start(None) => Asked::Start(None),
            Asked::Start(Some(claim)) => {
                #[cfg(any(test, feature = "test-support"))]
                if let Some(before) = &self.before {
                    before(id);
                }
                Asked::Start(Some(Start { claim, terms }))
            }
            Asked::Wait(on) => Asked::Wait(on),
        }
    }

    /// **The family of `id`'s members under their keys**, the one kept or
    /// `made`, whose names and gathers are then the ones kept: its members
    /// are each worked out as a result of their own.
    pub(super) fn family(
        &self,
        id: RecipeNodeId,
        made: Arc<FamilyResult<T>>,
    ) -> Arc<FamilyResult<T>> {
        let keys = Some((made.content_key, made.naming_key));
        // Equal keys do not say that a member served each run alike: an
        // instance is held to the build of its part, and a clearance to the
        // rebuild that it read. So the family kept is the one of these very
        // members.
        let of_these = |held: &Made<T>| match held {
            Made::Node(NodeResult::Members(family), _) => family.members.are(&made.members),
            _ => false,
        };
        let held = (self.run).or_hold(&Place::Node(id, Vec::new()), keys, of_these, || {
            Made::Node(NodeResult::Members(Arc::clone(&made)), self.terms(None))
        });
        match &*held {
            Made::Node(NodeResult::Members(family), _) => Arc::clone(family),
            _ => unreachable!("a family's place holds families"),
        }
    }

    /// **The build of `part`.** One that holds refusals beside its product
    /// serves a run at the same allowance alone, as a prior's does
    /// ([`super::parts::PartStore::enter`]).
    pub(super) fn part(
        &self,
        part: DocRef,
        (looks, wake): (bool, &Arc<dyn Wake>),
    ) -> Asked<PartValue<T>, Option<Start<T>>> {
        let asked = self.asks((looks, wake), &Place::Part(part), None, |made| match made {
            Made::Part(row) => row.serves(self.allowance),
            Made::Node(..) => false,
        });
        match asked {
            Asked::Held(made) => match &*made {
                Made::Part(row) => Asked::Held(row.clone()),
                Made::Node(..) => unreachable!("a part's place holds no node"),
            },
            Asked::Start(claim) => Asked::Start(claim.map(|claim| Start {
                claim,
                terms: self.terms(None),
            })),
            Asked::Wait(on) => Asked::Wait(on),
        }
    }

    /// The run came to its own end, and was not stopped.
    pub(super) fn finish(self) {
        self.run.finish();
    }
}

impl Terms {
    /// Whether both copy one build of a part, or none.
    fn copies_as(&self, theirs: &Self) -> bool {
        match (&self.copies, &theirs.copies) {
            (None, None) => true,
            (Some(ours), Some(theirs)) => Arc::ptr_eq(ours, theirs),
            _ => false,
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> Start<T> {
    /// Keeps what the step made of the node.
    pub(super) fn settle(self, result: &NodeResult<T>) {
        match result {
            NodeResult::Ok(_) | NodeResult::Failed(_) => {
                let made = Made::Node(result.clone(), self.terms);
                self.claim.publish(Arc::new(made));
            }
            NodeResult::Members(_) | NodeResult::Poisoned { .. } => {
                unreachable!("a step that ran a node's operation makes a value or a refusal")
            }
        }
    }

    /// Keeps the part it built.
    pub(super) fn built(self, row: PartValue<T>) {
        self.claim.publish(Arc::new(Made::Part(row)));
    }
}
