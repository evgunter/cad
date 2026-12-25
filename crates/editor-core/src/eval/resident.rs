//! **A document's results, kept for its next runs** ([`KeptResults`]): the
//! evaluator's half of [`kept`]. What a result is, what its keys leave out,
//! and what it weighs.
//!
//! **An equal key is an equal result, its record with it.** A node's keys
//! hold everything its operation read but for these, which each kept result
//! is held to beside them ([`Over::ask`]):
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
//!
//! A run whose steps cannot run at once (a symbolic session, a shape report)
//! takes and leaves nothing: what it decides is written where it decides.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use geom_core::{Decide, WorkAllowance};

use super::kept::{self, Asked, Kept, RunOf, Wake};
use super::parts::{Carried, PartValue};
use super::{
    ContentKey, EvalOptions, FamilyResult, NamingKey, NodeResult, PriorRefusal, PriorSeat,
    ValuePayload,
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

/// A result, with what its keys leave out.
enum Made<T: topo::AtRestPolicy + Decide> {
    Node {
        result: NodeResult<T>,
        /// The build of the part it copies.
        over: Option<Arc<super::parts::Refusals>>,
        allowance: WorkAllowance,
        remedies: bool,
    },
    Part(PartValue<T>),
}

type Results<T> = Kept<Place, Keys, Made<T>>;

/// How many bytes a store holds, unless what never goes is more: about as
/// [`Made::holds`] weighs them.
///
/// Less in a browser's page, whose whole memory is 4 GB of addresses at the
/// most and which ends where the browser gives it no more: the last state
/// shown and the last committed one have to fit beside the picture there,
/// and the states before them are a comfort.
const MOST: usize = if cfg!(target_family = "wasm") {
    1 << 27
} else {
    1 << 30
};

/// About how many bytes one face, edge or vertex of a held body comes to,
/// with its name.
const CELL: usize = 2048;

struct Store<T: topo::AtRestPolicy + Decide> {
    /// What its first run was of.
    seat: OnceLock<PriorSeat>,
    results: Results<T>,
    /// What each part charges a run ([`super::parts::PartStore`]).
    charges: Mutex<Carried<T>>,
}

/// **The results of one document's runs**, held past the run that made
/// each and handed to those after it ([`super::evaluate_kept`]). A clone is
/// the same store.
///
/// It is of the document and the options of its first run; a run of another
/// document, or at options that change what an operation makes, is served
/// nothing, and says so ([`super::Evaluation::prior_refused`]).
pub struct KeptResults<T: topo::AtRestPolicy + Decide>(Arc<Store<T>>);

impl<T: topo::AtRestPolicy + Decide> Clone for KeptResults<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: topo::AtRestPolicy + Decide> Default for KeptResults<T> {
    fn default() -> Self {
        Self(Arc::new(Store {
            seat: OnceLock::new(),
            results: Kept::holding(MOST, Made::holds),
            charges: Mutex::new(Carried::none()),
        }))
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
    ) -> Result<Over<T>, PriorRefusal> {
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
        Ok(Over {
            store: self.clone(),
            charges: charges.clone(),
            run: self.0.results.run(state),
            allowance: opts.allowance,
            remedies: opts.remedies,
            #[cfg(any(test, feature = "test-support"))]
            before: (opts.rehearsal.as_ref()).and_then(|rehearsal| rehearsal.before.clone()),
        })
    }
}

/// **One run over a document's kept results.**
pub(crate) struct Over<T: topo::AtRestPolicy + Decide> {
    store: KeptResults<T>,
    charges: Carried<T>,
    run: kept::Run<Place, Keys, Made<T>>,
    allowance: WorkAllowance,
    remedies: bool,
    #[cfg(any(test, feature = "test-support"))]
    before: Option<Arc<dyn Fn(RecipeNodeId) + Send + Sync>>,
}

/// **A node this run works out**, or a part it builds: dropped with nothing
/// published, another run may start it.
pub(crate) struct Claim<T: topo::AtRestPolicy + Decide> {
    claim: kept::Claim<Place, Keys, Made<T>>,
    over: Option<Arc<super::parts::Refusals>>,
    allowance: WorkAllowance,
    remedies: bool,
}

/// What a step is told of a result ([`Asked`]).
pub(crate) enum Answer<R, T: topo::AtRestPolicy + Decide> {
    Held(R),
    Start(Claim<T>),
    Wait(kept::Working),
}

impl<T: topo::AtRestPolicy + Decide> Over<T> {
    /// What is known of the parts' charges.
    pub(super) fn charges(&self) -> &Carried<T> {
        &self.charges
    }

    /// `charges`, for the runs after this one.
    pub(super) fn charged(&self, charges: &Carried<T>) {
        let mut held = (self.store.0.charges.lock()).unwrap_or_else(PoisonError::into_inner);
        held.charged(charges);
    }

    fn claims(
        &self,
        claim: kept::Claim<Place, Keys, Made<T>>,
        over: Option<Arc<super::parts::Refusals>>,
    ) -> Claim<T> {
        Claim {
            claim,
            over,
            allowance: self.allowance,
            remedies: self.remedies,
        }
    }

    /// **The result of `id` at `at` under its keys**, over the part build
    /// `over` where it copies one, `serves` holding a value to what else its
    /// keys leave out.
    pub(super) fn ask(
        &self,
        (id, at): (RecipeNodeId, &[(VarId, i64)]),
        keys: (ContentKey, NamingKey),
        over: Option<Arc<super::parts::Refusals>>,
        serves: impl Fn(&super::NodeValue<T>) -> bool,
        wake: &Arc<dyn Wake>,
    ) -> Answer<NodeResult<T>, T> {
        let asked = self.run.ask(
            &Place::Node(id, at.to_vec()),
            Some(keys),
            |made| match made {
                Made::Node {
                    result,
                    over: theirs,
                    allowance,
                    remedies,
                } => {
                    let same_part = match (&over, theirs) {
                        (None, None) => true,
                        (Some(ours), Some(theirs)) => Arc::ptr_eq(ours, theirs),
                        _ => false,
                    };
                    same_part
                        && match result {
                            NodeResult::Ok(value) => serves(value),
                            _ => (*allowance, *remedies) == (self.allowance, self.remedies),
                        }
                }
                Made::Part(_) => false,
            },
            wake,
        );
        match asked {
            Asked::Held(made) => match &*made {
                Made::Node { result, .. } => Answer::Held(result.clone()),
                Made::Part(_) => unreachable!("a node's place holds no part"),
            },
            Asked::Start(claim) => {
                #[cfg(any(test, feature = "test-support"))]
                if let Some(before) = &self.before {
                    before(id);
                }
                Answer::Start(self.claims(claim, over))
            }
            Asked::Wait(on) => Answer::Wait(on),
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
        let held = self
            .run
            .or_hold(&Place::Node(id, Vec::new()), keys, || Made::Node {
                result: NodeResult::Members(Arc::clone(&made)),
                over: None,
                allowance: self.allowance,
                remedies: self.remedies,
            });
        match &*held {
            Made::Node {
                result: NodeResult::Members(family),
                ..
            } if family.members.over == made.members.over => Arc::clone(family),
            _ => made,
        }
    }

    /// **The build of `part`.** One that holds refusals beside its product
    /// serves a run at the same allowance alone, as a prior's does
    /// ([`super::parts::PartStore::enter`]).
    pub(super) fn part(&self, part: DocRef, wake: &Arc<dyn Wake>) -> Answer<PartValue<T>, T> {
        let asked = self.run.ask(
            &Place::Part(part),
            None,
            |made| match made {
                Made::Part(row) => row.serves(self.allowance),
                Made::Node { .. } => false,
            },
            wake,
        );
        match asked {
            Asked::Held(made) => match &*made {
                Made::Part(row) => Answer::Held(row.clone()),
                Made::Node { .. } => unreachable!("a part's place holds no node"),
            },
            Asked::Start(claim) => Answer::Start(self.claims(claim, None)),
            Asked::Wait(on) => Answer::Wait(on),
        }
    }

    /// The run finished, with nothing left out.
    pub(super) fn finish(self) {
        self.run.finish();
    }
}

impl<T: topo::AtRestPolicy + Decide> Claim<T> {
    /// Keeps what the step made of the node.
    pub(super) fn settle(self, result: &NodeResult<T>) {
        match result {
            NodeResult::Ok(_) | NodeResult::Failed(_) => {
                self.claim.publish(Arc::new(Made::Node {
                    result: result.clone(),
                    over: self.over,
                    allowance: self.allowance,
                    remedies: self.remedies,
                }));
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

impl<T: topo::AtRestPolicy + Decide> Made<T> {
    /// What it holds, and about how many bytes each is ([`MOST`]): the logs
    /// of its decisions, which for a boolean outgrow the body, as they go
    /// by the pairs it compared; and its bodies, by their cells.
    fn holds(&self) -> Vec<(usize, usize)> {
        fn log<V>(log: &Arc<Vec<V>>) -> (usize, usize) {
            (Arc::as_ptr(log).addr(), size_of_val(log.as_slice()))
        }
        let mut holds = vec![(std::ptr::from_ref(self).addr(), size_of::<Self>())];
        let mut body = |body: &super::Framed<T>| {
            let body = body.body();
            let cells = body.faces().count() + body.edges().count() + body.vertices().count();
            holds.push((std::ptr::from_ref(body).addr(), cells * CELL));
        };
        match self {
            Self::Part(row) => body(&row.body),
            Self::Node {
                result: NodeResult::Ok(value),
                ..
            } => {
                match &value.payload {
                    ValuePayload::Split { .. } => {
                        for half in 0..2 {
                            if let Ok(half) = value.payload.output_body(half) {
                                body(half);
                            }
                        }
                    }
                    payload => {
                        if let Some(Some(one)) = payload.one_body() {
                            body(one);
                        }
                    }
                }
                holds.extend([
                    log(&value.verdicts),
                    log(&value.escalations),
                    log(&value.marks),
                ]);
            }
            Self::Node {
                result: NodeResult::Failed(error),
                ..
            } => holds.extend([
                log(&error.verdicts),
                log(&error.escalations),
                log(&error.marks),
            ]),
            // A family's members are each a result of their own.
            Self::Node { .. } => {}
        }
        holds
    }
}
