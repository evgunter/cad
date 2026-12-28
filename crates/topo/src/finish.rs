//! **The finished body** (`docs/DESIGN.md` `[topology.tiers]`, the
//! at-rest row of `[one-way.places]`): the scalar's
//! [`AtRestPolicy::finish`], the one place a body's verdict is derived,
//! the two types it constructs, and its refusal. A finished body moved
//! by an isometry stays finished ([`FinishedBody::moved`]): the move
//! carries its verdict, asks only the session box again, and derives
//! again the rows its map does not carry.
//!
//! Each scalar names its finished type ([`AtRestPolicy::Finished`]),
//! the way [`geom_core::Real::Carries`] names what an edge carries. At
//! the scalars with certification rights (`f64`, `Probe`, `Interval`,
//! `Sym`) it is [`AtRestBody`], which only a certifying scalar can
//! construct. At a dual no body is finished: it is the pair
//! ([`crate::OverBase`]), the base scalar's finished body of the dual
//! body's copy, beside the dual body (DUAL-DESIGN DL3).
//!
//! The refusal is [`NotFinished`]: every finding the gate made, none
//! folded into another, each read through its family's one text and
//! recourse ([`FindingFamily`]).
//!
//! A sweep door's result is the scalar's **leaf**
//! ([`AtRestPolicy::Leaf`], [`LeafBody`]): its finished body wherever
//! the switch at [`AtRestPolicy::leaf`] finishes it, a [`Replay`]
//! (tier 2 alone) at the box scalars, where a consumer that takes a
//! finished body finishes it ([`take`]), and the base's leaf beside the
//! dual body at a dual.

use core::fmt;
use core::ops::Deref;
use std::sync::Arc;

use geom_core::{Real, Tol};

use crate::body::Body;
use crate::boolean::ContactRecords;
use crate::props::AtRestPolicy;
use crate::validate::{AtRestBody, ValidationError};

/// **What a door hands the gate** ([`AtRestPolicy::finish`]): the body
/// it built and the contact records it decided for it, in the body's
/// keys: those it wrote and those it carried from its operands through
/// its lineage (`[topology.records]`). The gate confirms each record
/// where it lies and refuses one it does not confirm. It searches a
/// body for no meeting its records do not state, so a body handed with
/// none is finished at tier 3 and no census reads it
/// (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).
#[derive(Clone, Debug)]
pub struct Built<T: Real> {
    pub(crate) body: Body<T>,
    pub(crate) records: ContactRecords,
    pub(crate) operands: Vec<crate::FinishedOperand<T>>,
}

impl<T: Real> Built<T> {
    /// `body` with no record: its door decided no contact of it.
    #[must_use]
    pub fn of(body: Body<T>) -> Self {
        Self {
            body,
            records: ContactRecords::default(),
            operands: Vec::new(),
        }
    }

    /// **This body, built from `operands`**: the finished bodies its door
    /// read. The finish keeps the embedding fact of each face pair it
    /// finds unchanged in one of them and asks the rest
    /// (`[topology.tiers]`, [`crate::FinishedOperand`]); an operand whose scalar
    /// keeps no fact hands none.
    #[must_use]
    pub fn built_from<'a, F>(self, operands: impl IntoIterator<Item = &'a F>) -> Self
    where
        F: FinishedBody<Scalar = T>,
        T: AtRestPolicy,
    {
        self.handed(operands.into_iter().filter_map(FinishedBody::operand))
    }

    /// [`Self::built_from`] for a door that holds its operands' facts
    /// apart from the bodies (the Boolean's glue, a split's flattened
    /// operand): the one place a finish is handed them.
    #[must_use]
    pub(crate) fn handed(
        mut self,
        operands: impl IntoIterator<Item = crate::FinishedOperand<T>>,
    ) -> Self {
        self.operands.extend(operands);
        self
    }

    /// This body, the image under an isometry of `source`, every key
    /// kept: its finish keeps every fact `source` holds, its faces read by
    /// key ([`crate::FinishedOperand::image_of`]). Its one caller is
    /// [`LeafBody::moved_by`].
    #[must_use]
    pub(crate) fn image_of(self, source: Option<crate::FinishedOperand<T>>) -> Self {
        self.handed(source.map(crate::FinishedOperand::image_of))
    }

    /// This body with `records` beside those it holds already, the
    /// contacts its door decided.
    #[must_use]
    pub fn recording(mut self, records: ContactRecords) -> Self {
        self.records.extend(records.rows().iter().cloned());
        self
    }

    /// The body and the records, apart: what the completing finish
    /// ([`AtRestPolicy::finish`], [`AtRestPolicy::leaf`]) takes this
    /// apart into, the body to complete and the records to hand on
    /// beside the [`Completed`] body.
    pub(crate) fn into_parts(self) -> (Body<T>, ContactRecords, Vec<crate::FinishedOperand<T>>) {
        (self.body, self.records, self.operands)
    }

    /// A completed body with the records handed beside it, as the gate
    /// reads them: what a scalar's `finish_completed` / `leaf_completed`
    /// hands its constructor.
    ///
    /// Completion cannot have moved a record off its cells. A record
    /// names faces, edges and vertices ([`crate::Cell`]); completion
    /// writes only the pcurve and joint rows, which are keyed by
    /// half-edge and held beside the cells (`Body::drop_rows`,
    /// `write_row`, `write_joint` are its three writes), and adds,
    /// removes, merges or re-keys no cell.
    pub(crate) fn completed(body: Completed<T>, records: ContactRecords) -> Self {
        let Completed { body, operands, .. } = body;
        Self {
            body,
            records,
            operands,
        }
    }
}

/// **What a `⊔` hands the gate** ([`AtRestPolicy::finish_assembled`]):
/// the graft of its arrivals, the records they hold re-keyed through
/// the graft, and which arrival each solid came by. A record enters it
/// only off an arrival it grafts ([`Self::graft_finished`],
/// [`Self::graft_leaf`]): no door hands it a list. The census inside
/// the gate is this door's deciding operation (`[assertions]`): it
/// records each touch between two arrivals and reports the rest; a
/// record an arrival carried in that it does not confirm refuses.
///
/// No constructor or method takes records: `new` takes nothing (below),
/// and a census of this type's `pub fn`s over the source goes red on
/// one whose signature names a record
/// (`the_gate_confirms_every_record::no_pub_fn_of_assembled_in_finish_rs_names_a_record_type`,
/// which says what it does not see).
///
/// ```compile_fail,E0061
/// let body: topo::Body<f64> = topo::Body::new();
/// let _ = topo::Assembled::<f64>::new(body, topo::ContactRecords::default());
/// ```
#[derive(Clone, Debug)]
pub struct Assembled<T: AtRestPolicy> {
    pub(crate) body: Body<T>,
    pub(crate) carried: ContactRecords,
    pub(crate) arrivals: Arrivals<T>,
}

/// **What a `⊔` knows of its arrivals, about its body**: which arrival
/// each solid came by, and what tier 3 kept of them, in the body's keys
/// and frame. An [`Assembled`] holds it beside the graft it is about; a
/// `⊔`'s replay ([`Replay`]) holds it, unread, for its taker's gate
/// ([`Replay::gate`]), and moves it with its body
/// ([`Self::moved`]).
#[derive(Clone)]
pub(crate) struct Arrivals<T: AtRestPolicy> {
    pub(crate) by_solid: Arc<std::collections::BTreeMap<crate::SolidKey, u32>>,
    /// Which arrivals are copies of one part.
    pub(crate) parts: Parts<T>,
    pub(crate) kept: KeptArrivals<T>,
    /// The solids grafted from an arrival finished at the gate (a finished
    /// arrival, or a leaf that is one): an arrival's image under a motion,
    /// whose every embedding fact its finish carries
    /// ([`crate::FinishedOperand`]), so the gate asks none of their pairs.
    pub(crate) whole: std::collections::BTreeSet<crate::SolidKey>,
}

/// **What tier 3 kept of a graft's arrivals** ([`Assembled::keep`]).
#[derive(Clone)]
pub(crate) enum KeptArrivals<T: AtRestPolicy> {
    /// No arrival yet.
    Empty,
    /// Every arrival so far came finished: their verdicts, each moved
    /// through its arrival's motion and re-keyed through its graft's key
    /// bridge, as one verdict of the graft. Its certificate holds the runs
    /// in the order the arrivals came, which the gate puts in arena order.
    Kept(KeptTier3<T>),
    /// An arrival came that holds no verdict, so the gate derives.
    Derived,
}

/// **Which arrivals of a graft are copies of one part**, so that its
/// census reads the part's own pairs once ([`crate::census::OwnPairs`]):
/// the arrivals that brought one finished body, known by the verdict its
/// one finish kept, which its clones share and nothing else does.
///
/// Read at a scalar that keeps no record of what it did not have to
/// decide ([`Self::shared`]); elsewhere every arrival is a part of its
/// own.
///
/// Whether the part's own pairs are clean is each gate's reading, and is
/// not kept beside the part's verdict: what a gate then read, and counted,
/// would turn on which thread's gate asked first.
#[derive(Clone)]
pub(crate) struct Parts<T: AtRestPolicy> {
    /// By arrival, the first arrival of the same part.
    first: Vec<u32>,
    /// Each part that came finished: its kept facts, held so that no
    /// other body's can take their place, and its first arrival.
    seen: Vec<(Arc<crate::Tier3Facts<T>>, u32)>,
}

impl<T: AtRestPolicy> Parts<T> {
    /// No arrival yet.
    const fn none() -> Self {
        Self {
            first: Vec::new(),
            seen: Vec::new(),
        }
    }

    /// `count` arrivals, no two known to be one part.
    fn apart(count: u32) -> Self {
        Self {
            first: (0..count).collect(),
            seen: Vec::new(),
        }
    }

    /// The same arrivals, at another scalar and with nothing held of
    /// their bodies.
    pub(crate) fn at_the_base<S: AtRestPolicy>(self) -> Parts<S> {
        Parts {
            first: self.first,
            seen: Vec::new(),
        }
    }

    /// By arrival, the first arrival of the same part.
    pub(crate) fn first_of_each(&self) -> &[u32] {
        &self.first
    }

    /// **Whether two arrivals of one body are read as one part at `T`.**
    /// Not at a box scalar: a drive's store may hand one leaf's body to
    /// one copy while the leaf's own reaches the other, by the thread
    /// schedule, and what is decided there is counted. Nor at the
    /// recording scalar, whose samples are its purpose
    /// ([`Real::same_value`]).
    fn shared() -> bool {
        let is_a_record = !T::zero().same_value(T::zero());
        !T::TAKE_FINISHES && !is_a_record
    }

    /// The next arrival, whose finished body's verdict is `verdict`:
    /// its number.
    fn arrive(&mut self, verdict: Option<&KeptVerdict<T>>) -> u32 {
        let arrival = u32::try_from(self.first.len())
            .unwrap_or_else(|_| unreachable!("a graft holds fewer than 2^32 arrivals"));
        let facts = verdict.filter(|_| Self::shared()).map(|v| &v.kept.facts);
        let first = facts.and_then(|facts| {
            let held = self.seen.iter().find(|(seen, _)| Arc::ptr_eq(seen, facts));
            held.map(|&(_, first)| first)
        });
        if let (None, Some(facts)) = (first, facts) {
            self.seen.push((Arc::clone(facts), arrival));
        }
        self.first.push(first.unwrap_or(arrival));
        arrival
    }
}

impl<T: AtRestPolicy> Arrivals<T> {
    /// **Whether the gate over these arrivals carries their verdicts**:
    /// at least one arrival came, and every one came finished (a
    /// [`Assembled::graft_finished`], or a [`Assembled::graft_leaf`]
    /// whose leaf is a finished body at every lane). The one spelling of
    /// the carry-or-derive decision: [`Assembled::carries_its_arrivals`]
    /// and the gate (`AtRestBody::validate_assembled`, through
    /// [`Self::into_parts`]) read it.
    pub(crate) fn carries(&self) -> bool {
        matches!(self.kept, KeptArrivals::Kept(_))
    }

    /// **These given up to the gate**: the arrival map, which arrivals are
    /// copies of one part, the graft's verdict where [`Self::carries`] holds
    /// (`None` where the gate derives), and the solids carried whole past the
    /// embedding ask.
    #[allow(clippy::type_complexity)] // four things the gate reads apart
    pub(crate) fn into_parts(
        self,
    ) -> (
        Arc<std::collections::BTreeMap<crate::SolidKey, u32>>,
        Parts<T>,
        Option<KeptTier3<T>>,
        std::collections::BTreeSet<crate::SolidKey>,
    ) {
        let carried = match self.kept {
            KeptArrivals::Kept(kept) => Some(kept),
            KeptArrivals::Empty | KeptArrivals::Derived => None,
        };
        (self.by_solid, self.parts, carried, self.whole)
    }

    /// **These, about `source`'s image under `iso`**: the arrival map is
    /// keys, which a move keeps; the kept verdict moves with the body
    /// ([`moved_kept`]).
    ///
    /// # Errors
    ///
    /// As [`moved_kept`].
    pub(crate) fn moved(
        &self,
        source: &Body<T>,
        iso: &crate::Isometry<T>,
    ) -> Result<Self, crate::TransformError> {
        let Self {
            by_solid,
            parts,
            kept,
            whole,
        } = self;
        Ok(Self {
            by_solid: Arc::clone(by_solid),
            parts: parts.clone(),
            whole: whole.clone(),
            kept: match kept {
                KeptArrivals::Empty => KeptArrivals::Empty,
                KeptArrivals::Kept(kept) => KeptArrivals::Kept(moved_kept(kept, source, iso)?),
                KeptArrivals::Derived => KeptArrivals::Derived,
            },
        })
    }
}

impl<T: AtRestPolicy> fmt::Debug for Arrivals<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            by_solid,
            parts: _,
            kept: _,
            whole,
        } = self;
        f.debug_struct("Arrivals")
            .field("by_solid", by_solid)
            .field("whole", whole)
            .field("carries", &self.carries())
            .finish_non_exhaustive()
    }
}

/// **What tier 3 kept about one body**, in its keys and frame: check 7's
/// certificate and the per-entity facts. A clone shares both.
#[derive(Clone)]
pub(crate) struct KeptTier3<T: AtRestPolicy> {
    pub(crate) sign: Arc<crate::props::KeptSign<T>>,
    pub(crate) facts: Arc<crate::Tier3Facts<T>>,
}

impl<T: AtRestPolicy> KeptTier3<T> {
    pub(crate) fn new(sign: crate::props::KeptSign<T>, facts: crate::Tier3Facts<T>) -> Self {
        Self {
            sign: Arc::new(sign),
            facts: Arc::new(facts),
        }
    }
}

/// **What tier 3 kept about a body, moved with it**: the one door every
/// mover of a value holding kept verdicts moves them through
/// ([`crate::AtRestBody::moved_by`], [`Replay::moved_by`] through
/// [`Arrivals::moved`], and [`moved_kept_by_motion`] for an arrival
/// grafted at its motion), so the verdict and the body it is about stand
/// in one frame. Check 7's runs are read about points that move with the
/// body ([`crate::props::KeptSign::moved`]); tier 3's facts move their
/// directions and, under a reflection, swap each tie's sides to their
/// mates on `source` ([`crate::Tier3Facts::moved`]), which keeps its keys
/// through the mirror.
///
/// # Errors
///
/// [`crate::TransformError::Corrupt`] where, under a reflection, a kept
/// tie's side has no mate on `source`: a stored contradiction. A proper
/// motion reads no mate and cannot refuse ([`moved_kept_by_motion`]).
pub(crate) fn moved_kept<T: AtRestPolicy>(
    kept: &KeptTier3<T>,
    source: &Body<T>,
    iso: &crate::Isometry<T>,
) -> Result<KeptTier3<T>, crate::TransformError> {
    match iso {
        crate::Isometry::Proper(motion) => Ok(moved_kept_by_motion(kept, motion)),
        crate::Isometry::Improper(_) => {
            let map = iso.to_affine();
            Ok(KeptTier3::new(
                kept.sign.moved(&map),
                kept.facts.moved(source, &map, true)?,
            ))
        }
    }
}

/// **[`moved_kept`] under a rigid motion**, which keeps every loop's
/// direction and so reads no mate: infallible by type, for the callers
/// that can be handed no reflection (a `⊔` arrival is grafted at a
/// [`geom_core::RigidMotion`]).
pub(crate) fn moved_kept_by_motion<T: AtRestPolicy>(
    kept: &KeptTier3<T>,
    motion: &geom_core::RigidMotion<T>,
) -> KeptTier3<T> {
    let map = crate::Isometry::Proper(*motion).to_affine();
    KeptTier3::new(kept.sign.moved(&map), kept.facts.turned(&map))
}

/// **A finished body's tier-3 verdict, as the kernel reads it**
/// ([`FinishedBody::kept_verdict`]): what a `⊔`'s gate carries of an
/// arrival in place of deriving it again. No field is public, so no
/// caller outside the kernel reads or builds one:
///
/// ```compile_fail,E0451
/// let _ = topo::KeptVerdict::<f64> {
///     kept: todo!(),
///     held: None,
/// };
/// ```
pub struct KeptVerdict<T: AtRestPolicy> {
    pub(crate) kept: KeptTier3<T>,
    pub(crate) held: Option<Arc<geom_core::k_stats::Recorded>>,
}

/// **Whether the box scalars' leaf is a finished body**: false while the
/// switch makes it tier 2 alone ([`AtRestPolicy::leaf`]), read off the
/// two box scalars' [`AtRestPolicy::TAKE_FINISHES`] (a taker that finishes
/// is a leaf that is not finished). A `⊔` carries a leaf arrival's verdict only where
/// this holds, so it logs the same verdicts at every lane: where it does
/// not, a box lane's leaf is no finished body, and every lane derives
/// ([`Assembled::graft_leaf`]). It goes with the switch
/// (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`).
pub const BOX_SCALAR_LEAVES_ARE_FINISHED: bool =
    !<geom_core::interval::Interval as AtRestPolicy>::TAKE_FINISHES
        && !<geom_core::Sym<geom_core::interval::Interval> as AtRestPolicy>::TAKE_FINISHES;

/// **A `⊔`'s graft whose pcurve rows are complete**: the argument of a
/// scalar's verdict of a graft
/// ([`AtRestPolicy::finish_assembled_completed`],
/// [`AtRestPolicy::leaf_assembled_completed`]), as [`Completed`] is of a
/// body's. It has no public constructor: only the completion
/// [`AtRestPolicy::finish_assembled`] and [`AtRestPolicy::leaf_assembled`]
/// run first makes one, so no caller hands a verdict a graft whose rows
/// were not completed.
#[derive(Debug)]
pub struct CompletedAssembled<T: AtRestPolicy> {
    assembled: Assembled<T>,
}

impl<T: AtRestPolicy> CompletedAssembled<T> {
    /// The graft, its rows complete.
    #[must_use]
    pub fn into_assembled(self) -> Assembled<T> {
        self.assembled
    }
}

/// **An [`Assembled`] still being grafted**: the door a `⊔` of many
/// arrivals grafts them through. It shows its body to nobody, so tier 1
/// is swept once, over the whole graft, as [`Self::close`] hands it over
/// (`[topology.operators]`), and not once an arrival: a sweep reads the
/// whole body, so a sweep at each arrival costs the square of them.
#[derive(Debug)]
#[must_use = "a graft dropped unclosed is swept by nothing: close it"]
pub struct Assembling<T: AtRestPolicy> {
    /// Its body is in a surgery scope from [`Self::new`] to
    /// [`Self::close`]. A graft that refuses leaves the scope open on a
    /// body nobody reads again: this is the one hold on it.
    into: Assembled<T>,
}

impl<T: AtRestPolicy> Assembling<T> {
    /// No arrival yet.
    #[allow(clippy::new_without_default)] // one spelling: `new`
    pub fn new() -> Self {
        let mut into = Assembled::new();
        into.body.enter_surgery();
        Self { into }
    }
}

impl<T: geom_core::Decide + AtRestPolicy> Assembling<T> {
    /// [`Assembled::graft_finished`].
    ///
    /// # Errors
    ///
    /// [`AssembleError`].
    // pcurve-posture: Transfers — sugar over [`Assembled::graft_finished`] on the graft it holds
    // tier1: survives — sugar over an operator in the scope this type holds open, which its close
    // sweeps
    pub fn graft_finished(
        &mut self,
        arrival: &T::Finished,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        self.into.graft_finished(arrival, motion, tol)
    }

    /// [`Assembled::graft_leaf`].
    ///
    /// # Errors
    ///
    /// [`AssembleError`].
    // pcurve-posture: Transfers — sugar over [`Assembled::graft_leaf`] on the graft it holds
    // tier1: survives — sugar over an operator in the scope this type holds open, which its close
    // sweeps
    pub fn graft_leaf(
        &mut self,
        arrival: &T::Leaf,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        self.into.graft_leaf(arrival, motion, tol)
    }

    /// Every arrival grafted: the graft, tier 1 swept over it.
    #[must_use]
    pub fn close(mut self) -> Assembled<T> {
        self.into.body.leave_surgery_and_sweep();
        self.into
    }
}

/// **Why an arrival did not join an [`Assembled`]**.
#[derive(Debug)]
pub enum AssembleError {
    /// It did not graft: its placed image refused, or the graft did.
    Graft(crate::boolean::PlacedGraftError),
    /// A record it holds has no image through the graft's key bridge:
    /// the bridge's defect, since a graft maps every cell of its source.
    Carry(crate::CarryRefusal),
}

impl<T: AtRestPolicy> Assembled<T> {
    /// No arrival yet.
    #[must_use]
    #[allow(clippy::new_without_default)] // one spelling: `new`
    pub fn new() -> Self {
        Self {
            body: Body::new(),
            carried: ContactRecords::default(),
            arrivals: Arrivals {
                by_solid: Arc::default(),
                parts: Parts::none(),
                kept: KeptArrivals::Empty,
                whole: std::collections::BTreeSet::new(),
            },
        }
    }

    /// `body`, each of its solids one arrival, holding no record: an
    /// import's solids, which no gate has read.
    #[must_use]
    pub fn of_solids(body: Body<T>) -> Self {
        let arrivals: std::collections::BTreeMap<_, u32> =
            body.solids().map(|(solid, _)| solid).zip(0..).collect();
        let count = arrivals.values().max().map_or(0, |last| last + 1);
        Self {
            body,
            carried: ContactRecords::default(),
            arrivals: Arrivals {
                by_solid: Arc::new(arrivals),
                parts: Parts::apart(count),
                kept: KeptArrivals::Derived,
                whole: std::collections::BTreeSet::new(),
            },
        }
    }

    /// **Whether its gate carries its arrivals' verdicts**: every
    /// arrival came finished ([`Self::graft_finished`], or a leaf that is
    /// a finished body at every lane, [`Self::graft_leaf`]), so tier 3 of
    /// the graft is theirs, carried, and the gate derives none of it
    /// ([`AtRestPolicy::finish_assembled`]); and at least one came.
    #[must_use]
    pub fn carries_its_arrivals(&self) -> bool {
        self.arrivals.carries()
    }

    /// The graft so far.
    #[must_use]
    pub fn body(&self) -> &Body<T> {
        &self.body
    }

    /// Which arrival `solid` came by.
    #[must_use]
    pub fn arrival_of(&self, solid: crate::SolidKey) -> Option<u32> {
        self.arrivals.by_solid.get(&solid).copied()
    }
}

impl<T: geom_core::Decide + AtRestPolicy> Assembled<T> {
    /// **This graft, its pcurve rows completed** ([`complete_in_place`],
    /// as a [`CompletedAssembled`]),
    /// and completion's refusals for the door to report: what
    /// [`AtRestPolicy::finish_assembled`] and
    /// [`AtRestPolicy::leaf_assembled`] run first, as the finish of a
    /// body does. The records the arrivals carried and the arrival map
    /// are untouched: completion writes rows keyed by half-edge and
    /// changes no cell ([`Built::completed`]).
    ///
    /// # Errors
    ///
    /// Tiers 1 and 2's findings.
    pub(crate) fn completed(
        mut self,
        tol: Tol,
    ) -> Result<(CompletedAssembled<T>, Vec<ValidationError>), NotFinished> {
        // The phase boundary, asserted: the graft's scope is opened and
        // closed by the guardless pair in [`Assembling`], which the
        // compiler does not check.
        debug_assert_eq!(
            self.body.open_surgery_scopes(),
            0,
            "a graft arrived at its gate with a surgery scope still open, so every operator run \
             on it from here on skips the tier-1 postcondition"
        );
        let refused = complete_in_place(&mut self.body, tol)?;
        Ok((CompletedAssembled { assembled: self }, refused))
    }

    /// **A finished arrival grafted in** at `motion` (`None` where it
    /// stands in the graft's frame), its records with it
    /// ([`FinishedBody::records`], confirmed at its own gate), each
    /// citing the arrival by its position ([`crate::Backing::Carried`]).
    ///
    /// # Errors
    ///
    /// [`AssembleError`].
    // pcurve-posture: Transfers — an arrival grafted into a `⊔`'s aggregate — its placed image
    // (`placed_image`) carries every pcurve row of a proper motion unchanged, then grafted
    // tier1: survives — sugar over an asserting operator: calls `graft_disjoint_all_keyed` on the aggregate it
    // holds — same body, same assertion; the records it carries beside are no part of the body
    pub fn graft_finished(
        &mut self,
        arrival: &T::Finished,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        let carries = arrival.operand().is_some();
        let image = motion
            .map(|m| arrival.placed_image(&m, HeldKind::Finished.move_logs_its_ask::<T>(), tol))
            .transpose()
            // engine-leaves: row work/ciw/census-engine-items-are-private-to-their-engine
            .map_err(|e| AssembleError::Graft(crate::boolean::PlacedGraftError::Move(e)))?;
        let verdict = arrival.kept_verdict(KernelOnly(()));
        let keys = self.graft(
            image.as_ref().unwrap_or(&**arrival),
            arrival.records(),
            verdict.as_ref(),
        )?;
        if carries {
            self.arrivals.whole.extend(keys.solids().iter().copied());
        }
        self.keep(arrival, verdict, motion, &keys);
        Ok(keys)
    }

    /// **A leaf arrival grafted in** ([`Self::graft_finished`]), its
    /// records with it ([`LeafBody::records`]): the finished body's
    /// where the leaf is one, a box scalar's replay's unread, which the
    /// taker's gate reads, and at a dual the base leaf's.
    ///
    /// # Errors
    ///
    /// [`AssembleError`].
    // pcurve-posture: Transfers — an arrival grafted into a `⊔`'s aggregate — its placed image
    // (`placed_image`) carries every pcurve row of a proper motion unchanged, then grafted
    // tier1: survives — sugar over an asserting operator: calls `graft_disjoint_all_keyed` on the aggregate it
    // holds — same body, same assertion; the records it carries beside are no part of the body
    pub fn graft_leaf(
        &mut self,
        arrival: &T::Leaf,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        let carries = arrival.operand().is_some();
        let image = motion
            .map(|m| arrival.placed_image(&m, HeldKind::Leaf.move_logs_its_ask::<T>(), tol))
            .transpose()
            // engine-leaves: row work/ciw/census-engine-items-are-private-to-their-engine
            .map_err(|e| AssembleError::Graft(crate::boolean::PlacedGraftError::Move(e)))?;
        let finished =
            T::leaf_as_finished(arrival).and_then(|finished| finished.kept_verdict(KernelOnly(())));
        let keys = self.graft(
            image.as_ref().unwrap_or(&**arrival),
            arrival.records(),
            finished.as_ref(),
        )?;
        if carries {
            self.arrivals.whole.extend(keys.solids().iter().copied());
        }
        // Carried only where every lane's leaf is a finished body, so
        // every lane carries it; its held finish record is relogged here,
        // as the taker that would have taken it relogs it ([`take`]).
        let verdict = finished.filter(|_| BOX_SCALAR_LEAVES_ARE_FINISHED);
        if let Some(record) = verdict.as_ref().and_then(|v| v.held.as_deref()) {
            geom_core::k_stats::relog(record);
        }
        self.keep(arrival, verdict, motion, &keys);
        Ok(keys)
    }

    /// The arrival's verdict, moved through `motion` and re-keyed through
    /// `keys`, kept into the graft's; or none kept from here on, where it
    /// holds none.
    fn keep(
        &mut self,
        arrival: &Body<T>,
        verdict: Option<KeptVerdict<T>>,
        motion: Option<geom_core::RigidMotion<T>>,
        keys: &crate::GraftKeys,
    ) {
        // Taken out, so that whatever keeps no verdict below leaves none.
        let graft = match std::mem::replace(&mut self.arrivals.kept, KeptArrivals::Derived) {
            KeptArrivals::Empty => None,
            KeptArrivals::Kept(graft) => Some(graft),
            KeptArrivals::Derived => return,
        };
        let Some(KeptVerdict { kept, held: _ }) = verdict else {
            return;
        };
        let joining = motion.map_or_else(
            || kept.clone(),
            |motion| moved_kept_by_motion(&kept, &motion),
        );
        let runs = joining.sign.grafted(keys);
        let mut graft = match graft {
            None => KeptTier3::new(runs, crate::Tier3Facts::default()),
            Some(mut graft) => {
                Arc::make_mut(&mut graft.sign).join(runs);
                graft
            }
        };
        Arc::make_mut(&mut graft.facts).graft_in(&joining.facts, arrival, &self.body, keys);
        self.arrivals.kept = KeptArrivals::Kept(graft);
    }

    /// `body`, an arrival where it stands (its placed image, or the
    /// arrival itself where it is not moved), grafted in; `verdict` the
    /// arrival's own, where it holds one ([`Parts`]).
    fn graft(
        &mut self,
        body: &Body<T>,
        records: &ContactRecords,
        verdict: Option<&KeptVerdict<T>>,
    ) -> Result<crate::GraftKeys, AssembleError> {
        use crate::Cell;
        let keys = crate::graft_disjoint_all_keyed(&mut self.body, body)
            // engine-leaves: row work/ciw/census-engine-items-are-private-to-their-engine
            .map_err(|e| AssembleError::Graft(crate::boolean::PlacedGraftError::Graft(e)))?;
        let arrival = self.arrivals.parts.arrive(verdict);
        let carried = records
            .carried_from(arrival)
            .rekeyed(&self.body, |cell| match cell {
                Cell::Vertex(v) => keys.vertex(v).map(Cell::Vertex),
                Cell::Edge(e) => keys.edge(e).map(Cell::Edge),
                Cell::Face(f) => keys.face(f).map(Cell::Face),
            })
            .map_err(AssembleError::Carry)?;
        self.carried.extend(carried.rows().iter().cloned());
        Arc::make_mut(&mut self.arrivals.by_solid)
            .extend(keys.solids().iter().map(|&solid| (solid, arrival)));
        Ok(keys)
    }
}

/// **A `⊔` graft's leaf and what decides its census**
/// ([`AtRestPolicy::leaf_assembled`]).
pub enum CensusedLeaf<T: AtRestPolicy> {
    /// Where the scalar's leaf is the finished body (`f64`, `Probe`, and
    /// a dual over either): the gate ran at the door ([`Censused`]). `leaf`
    /// and `body` are the leaf as its value holds it and as the census
    /// reads it: one allocation at `f64` and `Probe`, and at a dual two
    /// pairs over one dual body and one base.
    Finished {
        /// The leaf.
        leaf: Arc<T::Leaf>,
        /// The same body, finished.
        body: Arc<T::Finished>,
        /// The census's rows ([`Censused::rows`]).
        rows: Vec<crate::OwnRow>,
        /// The census's findings ([`Censused::findings`]).
        findings: Vec<ValidationError>,
    },
    /// A box scalar's replay: no census has run, and its gate runs once
    /// for every reader of the value ([`Replay::gate`]).
    AtItsGate(Arc<T::Leaf>),
}

impl<T: AtRestPolicy> CensusedLeaf<T> {
    /// The leaf, either way.
    #[must_use]
    pub fn into_leaf(self) -> Arc<T::Leaf> {
        match self {
            Self::Finished { leaf, .. } | Self::AtItsGate(leaf) => leaf,
        }
    }
}

impl<T: AtRestPolicy> fmt::Debug for CensusedLeaf<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Finished {
                leaf: _,
                body: _,
                rows,
                findings,
            } => f
                .debug_struct("CensusedLeaf::Finished")
                .field("rows", &rows.len())
                .field("findings", findings)
                .finish_non_exhaustive(),
            Self::AtItsGate(_) => f.write_str("CensusedLeaf::AtItsGate"),
        }
    }
}

/// **A `⊔`'s finished body and what its census decided**
/// ([`AtRestPolicy::finish_assembled`]).
#[derive(Debug)]
pub struct Censused<T: AtRestPolicy> {
    /// The finished body, holding the records its arrivals carried and
    /// each touch the census recorded between two of them.
    pub body: T::Finished,
    /// The census's decisions those new records cite, in the order it
    /// made them ([`crate::DecisionSite::CensusAtRest`]): a record's
    /// [`crate::Backing::Decided`]`(k)` is row `k`, and the gate refuses
    /// a body any of whose records cites past them. A holder that lists
    /// them after rows of its own renumbers the citations with them.
    pub rows: Vec<crate::OwnRow>,
    /// What the census reports and does not record
    /// ([`crate::RecordedAtRest::findings`]).
    pub findings: Vec<ValidationError>,
}

/// **A call only this crate can make**: the argument of a trait method
/// that is the kernel's alone ([`FinishedBody::try_recite`]). Its field
/// is private, so no other crate builds one.
///
/// ```compile_fail,E0423
/// let _ = topo::KernelOnly(());
/// ```
///
/// It is `Copy` and reaches every [`FinishedBody::try_recite`]
/// implementation, so what keeps it in the kernel is that no other crate
/// can write one: [`FinishedBody`] is sealed by its own bound,
/// `Scalar: AtRestPolicy<Finished = Self>`. A scalar is the kernel's
/// (`AtRestPolicy: Decide: SpanLocate`, which `geom-core` seals), and
/// each names one finished type, so no type outside this crate is any
/// scalar's `Finished`.
#[derive(Clone, Copy, Debug)]
pub struct KernelOnly(pub(crate) ());

/// **What every scalar's finished type is**: a body read through
/// [`Deref`] and never borrowed mutably, handed back only by
/// [`FinishedBody::into_body`], which gives up the finish.
///
/// It names its scalar ([`FinishedBody::Scalar`]), whose finished type it
/// is, so a door generic over the finished body reads its scalar off
/// the operand it is handed.
pub trait FinishedBody:
    Deref<Target = Body<Self::Scalar>> + Clone + fmt::Debug + Send + Sync + 'static
{
    /// The scalar this is the finished type of.
    type Scalar: AtRestPolicy<Finished = Self>;

    /// The body, its finish given up: construction state again.
    #[must_use]
    fn into_body(self) -> Body<Self::Scalar>;

    /// **Its contact records** (`[topology.records]`), in its own keys:
    /// the ones the gate that made it was handed, none for a body that
    /// touches nothing.
    #[must_use]
    fn records(&self) -> &ContactRecords;

    /// **Maps its records' citations** ([`ContactRecords::try_recited`]):
    /// each record keeps its two cells, which are what a gate confirms,
    /// and cites what `f` makes of each citation. A citation names a row
    /// or a record of the op that holds the body, so a holder that
    /// renumbers those re-cites here; no verdict is derived. A refusal
    /// leaves it as it was. **The kernel's alone**: it takes a
    /// [`KernelOnly`], which no other crate can make, so no caller
    /// outside rewrites what a finished body's records cite.
    ///
    /// # Errors
    ///
    /// As [`ContactRecords::try_recited`].
    fn try_recite<E>(
        &mut self,
        kernel: KernelOnly,
        f: impl FnMut(crate::Backing) -> Result<Vec<crate::Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<(), E>;

    /// **Its tier-3 verdict, for a `⊔`'s gate to carry**
    /// ([`Assembled::graft_finished`]): check 7's kept certificate and
    /// tier 3's facts; `None` at a dual's pair, whose verdict is a base
    /// scalar's value and is not carried through a dual graft.
    /// **The kernel's alone** ([`KernelOnly`]).
    #[doc(hidden)]
    fn kept_verdict(&self, kernel: KernelOnly) -> Option<KeptVerdict<Self::Scalar>>;

    /// **The class tier 3 kept of `edge`** ([`crate::Tier3Facts::class`]),
    /// at a dual its base's, which keeps every key. `None` where the body
    /// was finished with none.
    #[must_use]
    fn edge_class(&self, edge: crate::EdgeKey) -> Option<crate::EdgeClass>;

    /// **Its face boxes**, for a search to start at
    /// ([`crate::face_boxes::HeldBoxes`]). **The kernel's alone**
    /// ([`KernelOnly`]).
    #[doc(hidden)]
    fn held_boxes(&self, kernel: KernelOnly) -> &crate::face_boxes::HeldBoxes<Self::Scalar>;

    /// **This finished body under an isometry**, finished: its data
    /// mapped, every verdict and certificate carried, and every family
    /// whose fact is not one of the shape up to isometry asked again
    /// ([`FindingFamily::up_to_isometry`]), which is the session box.
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses ([`moved_body`]);
    /// [`MoveError::NotFinished`] holding the session box's finding, or
    /// completion's refusal of a row the image derives again (a
    /// reflection's rows, a stretched line's fits).
    fn moved_by(&self, iso: &crate::Isometry<Self::Scalar>, tol: Tol) -> Result<Self, MoveError>;

    /// **Whether this body, standing under `motion`, is in the session
    /// box** ([`session_box_at`]): the question a placement asks of where
    /// a copy stands, with no body moved. Asked of the body that holds the
    /// verdict: at a dual, the base's ([`crate::OverBase`]). No default:
    /// each finished type says which body it asks.
    ///
    /// # Errors
    ///
    /// As [`session_box_at`].
    fn asked_at(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        tol: Tol,
    ) -> Result<(), MoveError>;

    /// **Its image under `motion`, the session box asked of it**: what a
    /// graft places, `logged` as [`HeldKind::move_logs_its_ask`] says. The
    /// box is asked of the body that holds the verdict: at a dual, the
    /// base's image, beside which the dual body is mapped and asked
    /// nothing ([`crate::OverBase`]).
    ///
    /// # Errors
    ///
    /// As [`FinishedBody::moved_by`].
    fn placed_image(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<Self::Scalar>, MoveError>;

    /// **Whether [`Self::moved_by`]'s ask reaches the node's verdict
    /// log** ([`moved_and_asked`]): at `AtRestBody` always, the finish
    /// carried and nothing else asking the image; at a dual's pair its
    /// base's.
    const MOVE_LOGS_ITS_ASK: bool;

    /// **This body as an operand of a later finish**
    /// ([`Built::built_from`]): its embedding facts, where its scalar
    /// keeps them; `None` where it keeps none (a replay).
    #[must_use]
    fn operand(&self) -> Option<crate::FinishedOperand<Self::Scalar>>;

    /// **This finished body under a rigid motion** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// [`NotFinished`] holding the session box's finding, or completion's
    /// refusal of a stretched line's fit the image fits again. A
    /// motion's map refusal, a state a finished body never holds or an
    /// image the map cannot restate, is returned typed as
    /// [`ValidationError::Unmovable`].
    fn moved(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        tol: Tol,
    ) -> Result<Self, NotFinished> {
        self.moved_by(&crate::Isometry::Proper(*motion), tol)
            .map_err(MoveError::under_a_motion)
    }

    /// **This finished body's mirror image** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses;
    /// [`MoveError::NotFinished`] holding the session box's finding, or
    /// completion's refusal of a row the image derives again
    /// ([`crate::mirror`] drops the rows, [`complete_in_place`] derives
    /// them).
    fn mirrored(
        &self,
        reflection: &crate::Reflection<Self::Scalar>,
        tol: Tol,
    ) -> Result<Self, MoveError> {
        self.moved_by(&crate::Isometry::Improper(*reflection), tol)
    }
}

/// **Why a move refused**: the data map's own refusal, or the image's
/// finding where the move asks one ([`FinishedBody::moved_by`]).
#[derive(Debug)]
pub enum MoveError {
    /// The data map refused ([`moved_body`]): a state a finished body or
    /// a leaf never holds, or an image the map cannot restate
    /// ([`crate::TransformError::Unrestated`]).
    Map(crate::TransformError),
    /// The image's finding: the session box, completion's refusal of a
    /// row the move derives again, or a leaf's finish.
    NotFinished(NotFinished),
}

impl MoveError {
    /// **A rigid motion's refusal as findings**: its map refuses a state
    /// a finished body or a leaf never holds, or an image it cannot
    /// restate, returned typed ([`ValidationError::Unmovable`]) rather
    /// than panicked on. A mirror's own refusals, which no motion makes,
    /// are returned the same way.
    #[must_use]
    pub fn under_a_motion(self) -> NotFinished {
        use crate::transform::TransformError as E;
        let found = match self {
            Self::NotFinished(findings) => return findings,
            Self::Map(E::NoCarrier { .. }) => "a null-scaffold edge",
            Self::Map(E::Corrupt { found } | E::Unrestated { found }) => found,
            Self::Map(E::Band(_)) => "a tolerance with no band to place its mirror image at",
            Self::Map(E::Unplaced { .. } | E::PlacedOffItsRow { .. }) => {
                "a chart image that cannot be placed on its mirror image"
            }
        };
        NotFinished::new(vec![ValidationError::Unmovable { found }])
    }
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Map(error) => write!(f, "{error}"),
            Self::NotFinished(findings) => write!(f, "{findings}"),
        }
    }
}

impl std::error::Error for MoveError {}

impl<T: AtRestPolicy<Finished = Self>> FinishedBody for AtRestBody<T> {
    type Scalar = T;
    const MOVE_LOGS_ITS_ASK: bool = true;

    fn into_body(self) -> Body<T> {
        AtRestBody::into_body(self)
    }

    fn records(&self) -> &ContactRecords {
        AtRestBody::records(self)
    }

    fn operand(&self) -> Option<crate::FinishedOperand<T>> {
        Some(AtRestBody::operand(self))
    }

    fn try_recite<E>(
        &mut self,
        _: KernelOnly,
        f: impl FnMut(crate::Backing) -> Result<Vec<crate::Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<(), E> {
        AtRestBody::try_recite(self, f, uncited)
    }

    fn kept_verdict(&self, _: KernelOnly) -> Option<KeptVerdict<T>> {
        Some(AtRestBody::kept_verdict(self))
    }

    fn edge_class(&self, edge: crate::EdgeKey) -> Option<crate::EdgeClass> {
        self.geometric().facts().class(edge)
    }

    fn held_boxes(&self, _: KernelOnly) -> &crate::face_boxes::HeldBoxes<T> {
        AtRestBody::held_boxes(self)
    }

    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        AtRestBody::moved_by(self, iso, tol)
    }

    fn asked_at(&self, motion: &geom_core::RigidMotion<T>, tol: Tol) -> Result<(), MoveError> {
        session_box_of(self, motion, tol)
    }

    fn placed_image(
        &self,
        motion: &geom_core::RigidMotion<T>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<T>, MoveError> {
        moved_and_asked(self, &crate::Isometry::Proper(*motion), logged, tol)
    }
}

/// **A body whose pcurve rows are complete**: the argument of a
/// scalar's verdict ([`AtRestPolicy::finish_completed`],
/// [`AtRestPolicy::leaf_completed`]), constructed only by the completion
/// [`AtRestPolicy::finish`] and [`AtRestPolicy::leaf`] run first. It
/// drops the rows on dead half-edges, keeps every stored row and derives
/// each missing one (`crate::pcurves`' completion), so no producer mints
/// to close and a stale row reaches the verdict to be refused. A face
/// whose rows do not complete is left as found, its refusal held for the
/// door to report beside the verdict's findings. A finished body moved
/// keeps its rows complete the same way: the move keeps every row it
/// can map and derives again, at its door, the rows it cannot
/// ([`moved_and_asked`]).
#[derive(Debug)]
pub struct Completed<T: Real> {
    body: Body<T>,
    refused: Vec<ValidationError>,
    operands: Vec<crate::FinishedOperand<T>>,
}

impl<T: Real> Completed<T> {
    /// The body, its rows complete.
    #[must_use]
    pub fn into_body(self) -> Body<T> {
        self.body
    }

    /// Completion's refusals, taken for the door to report.
    pub(crate) fn take_refused(&mut self) -> Vec<ValidationError> {
        core::mem::take(&mut self.refused)
    }

    /// This body, built from `operands` ([`Built::built_from`]).
    pub(crate) fn handed(mut self, operands: Vec<crate::FinishedOperand<T>>) -> Self {
        self.operands = operands;
        self
    }
}

/// **`body` completed** ([`Completed`]): [`complete_in_place`], its
/// refusals held beside the body. Its derivations are a build's, not the
/// verdict's: they run before, and outside, the checking scope.
///
/// # Errors
///
/// [`NotFinished`] holding tiers 1 and 2's findings.
pub(crate) fn complete<T: AtRestPolicy>(
    mut body: Body<T>,
    tol: Tol,
) -> Result<Completed<T>, NotFinished> {
    let refused = complete_in_place(&mut body, tol)?;
    Ok(Completed {
        body,
        refused,
        operands: Vec::new(),
    })
}

/// **A verdict with completion's refusals beside it**: each refusal the
/// verdict's own findings do not already hold, so a face tier 3 derives
/// again and refuses alike is reported once; where the verdict passed,
/// the refusals alone.
///
/// # Errors
///
/// `verdict`'s findings and the refusals, or the refusals alone.
pub(crate) fn with_refusals<F>(
    verdict: Result<F, NotFinished>,
    refused: Vec<ValidationError>,
) -> Result<F, NotFinished> {
    if refused.is_empty() {
        return verdict;
    }
    match verdict {
        Ok(_) => Err(NotFinished::new(refused)),
        Err(mut found) => {
            for r in refused {
                if !found.findings.contains(&r) {
                    found.findings.push(r);
                }
            }
            Err(found)
        }
    }
}

/// Tiers 1 and 2 over `body`, as a check.
fn closed<T: Real>(body: &Body<T>) -> Result<(), NotFinished> {
    geom_core::k_stats::checking(|| crate::validate::validate_closed(body))
        .map_err(NotFinished::new)
}

/// Completion's refusals as findings.
pub(crate) fn refusals(
    completed: Result<(), Vec<crate::pcurves::PcurveMintError>>,
) -> Vec<ValidationError> {
    completed
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|finding| ValidationError::Pcurve { finding })
        .collect()
}

/// **`body`'s rows completed in place**: the one home of completion
/// (`crate::pcurves`' completion), which [`complete`] — the finish's and
/// the leaf's — runs, and which runs early where a reader inside the
/// pipeline needs the rows: the result sort's ray probes
/// (`crate::pieces`, at the Boolean's gate and a split's sides), the
/// shell's cavity questions, and a mirror's image
/// ([`moved_and_asked`]). It keeps every stored row, so it launders
/// none, and the finish that follows finds nothing more to fill.
///
/// Tiers 1 and 2 are asked first, the one precondition: completion
/// walks every face's loops and derives from every edge's carrier, which
/// only a closed body of resolving records holds, and the verdict's own
/// first act would report the same findings.
///
/// Completion is lenient: a face whose rows do not complete is left as
/// found and its refusal returned, never thrown alone, so the door
/// reports it beside every other finding of the body
/// ([`with_refusals`], [`refused_finding_set`]).
///
/// # Errors
///
/// Tiers 1 and 2's findings.
pub(crate) fn complete_in_place<T: AtRestPolicy>(
    body: &mut Body<T>,
    tol: Tol,
) -> Result<Vec<ValidationError>, NotFinished> {
    closed(body)?;
    Ok(refusals(crate::pcurves::complete_pcurves(body, tol)))
}

/// **The finding set of a body whose completion refused**, for a door
/// that completed it early ([`complete_in_place`]): its finish's
/// findings, which hold `refused` beside the verdict's own, so the door
/// reports what the finish would of the same body. A reader that would
/// meet an unfilled face — the sort's probe crossing it reads no chart
/// polygon there, and its cavity questions no rows — is not asked it.
pub(crate) fn refused_finding_set<T: AtRestPolicy>(
    body: Body<T>,
    records: Option<&ContactRecords>,
    tol: Tol,
    refused: Vec<ValidationError>,
) -> NotFinished {
    // The records the door holds for this body are handed with it, so
    // the set is the one its finish would answer, record findings
    // among them.
    let built = Built::of(body).recording(records.cloned().unwrap_or_default());
    match with_refusals(T::finish(built, tol).map(drop), refused.clone()) {
        Err(found) => found,
        Ok(()) => NotFinished::new(refused),
    }
}

/// What [`fed`] refused: the body's finding set where its completion
/// refused or tiers 1 and 2 did, or the reader's own refusal on a body
/// whose rows completed.
#[derive(Debug)]
pub(crate) enum Fed<E> {
    /// The finding set ([`refused_finding_set`]), or tiers 1 and 2's.
    NotFinished(NotFinished),
    /// The reader refused a body whose rows completed.
    Read(E),
}

/// **A reader inside the pipeline, fed `body`'s rows completed**
/// ([`complete_in_place`]): the result sort at the Boolean's gate and a
/// split's sides, and the shell's cavity questions. Where completion
/// refused, the door answers the body's finding set — the finish's
/// findings with the refusals beside them — whatever `read` answers: a
/// reader that meets an unfilled face reads no rows there (the sort's
/// probe crossing it refuses, naming one face and hiding the rest), so
/// the set is read off the body `read` left where it read it whole, and
/// off the body as completion left it where `read` refused.
///
/// `records` is what the door holds for `body` where it feeds the
/// reader: the finding set is the finish's of the body with them. A
/// door that has not yet carried its records to this body, or whose
/// body is construction state, hands `None`,
/// and its set leaves out what they would find
/// (`work/embed/a-split-sides-refused-finding-set-leaves-out-its-carried-records.md`).
///
/// # Errors
///
/// [`Fed::NotFinished`] holding the finding set, or tiers 1 and 2's;
/// [`Fed::Read`] holding `read`'s refusal of a completed body.
pub(crate) fn fed<T: AtRestPolicy, E>(
    body: &mut Body<T>,
    records: Option<&ContactRecords>,
    tol: Tol,
    read: impl FnOnce(&mut Body<T>) -> Result<(), E>,
) -> Result<(), Fed<E>> {
    let refused = complete_in_place(body, tol).map_err(Fed::NotFinished)?;
    if refused.is_empty() {
        return read(body).map_err(Fed::Read);
    }
    let unread = body.clone();
    let answered = match read(body) {
        Ok(()) => body.clone(),
        Err(_) => unread,
    };
    Err(Fed::NotFinished(refused_finding_set(
        answered, records, tol, refused,
    )))
}

/// **A box scalar's leaf: a body that passed tier 2 alone**
/// ([`crate::validate_closed`]), holding no verdict of its own. A `⊔`'s
/// leaf also holds what the `⊔` knows of its arrivals ([`Arrivals`]),
/// their kept verdicts among them, unread, in its body's keys and frame:
/// its taker's gate carries them ([`Self::gate`]), and its move moves
/// them with the body ([`Self::moved_by`]).
///
/// It is a sweep door's leaf at the box scalars (`Interval`, `Sym`), not
/// a finished body ([`AtRestPolicy::leaf`]): no door that takes a
/// finished body accepts it, and the consumer that needs one finishes it
/// ([`take`]).
#[derive(Clone)]
pub struct Replay<T: AtRestPolicy> {
    body: Body<T>,
    records: ContactRecords,
    /// A `⊔`'s leaf at a box scalar: its gate, not run yet or kept.
    gated: Option<Gated<T>>,
}

/// **A `⊔`'s gate over its replay** ([`Replay::gate`]): what it reads, the
/// scope it runs in, and its run.
///
/// The scope is the maker's and never a reader's, so what the gate mints
/// and reads in the symbolic session does not follow which reader asked
/// first. No value of this type lacks it: the leaf's maker, a `⊔`'s door or
/// a move ([`Replay::moved_by`]), names it as the leaf is made.
#[derive(Clone)]
struct Gated<T: AtRestPolicy> {
    /// What the `⊔` knows of its arrivals ([`Arrivals`]), for its taker's
    /// gate ([`AtRestPolicy::take`]): the arrivals its census decides
    /// between, and the verdicts they brought for it to carry. The replay
    /// reads none of them; its move moves them with its body.
    arrivals: Arrivals<T>,
    /// The scope the gate mints in.
    mints: geom_core::sym::MintScope,
    /// The record of the node that made the leaf, whose registrations the
    /// gate reads ([`Replay::door_closed`]).
    door: std::sync::OnceLock<Arc<geom_core::sym::NodeRecord>>,
    /// What the gate decided and what that left, kept for every reader of
    /// this value.
    run: std::sync::OnceLock<GateRun<T>>,
}

impl<T: AtRestPolicy> Gated<T> {
    /// The gate over `arrivals`, for a leaf that the open scope makes.
    fn over(arrivals: Arrivals<T>) -> Self {
        Self {
            arrivals,
            mints: geom_core::sym::MintScope::owed(),
            door: std::sync::OnceLock::new(),
            run: std::sync::OnceLock::new(),
        }
    }
}

/// **A `⊔`'s leaf at the box scalars**: the graft's replay
/// ([`AtRestPolicy::leaf_assembled_completed`]), its taker
/// ([`AtRestPolicy::take`]) and its census read
/// ([`AtRestPolicy::leaf_census`]), which the `Interval` and `Sym` arms of
/// [`AtRestPolicy`] both call. A sweep's box leaf is [`Replay::of`] the
/// built body, which each arm calls.
pub(crate) mod box_leaf {
    use super::{
        AtRestPolicy, CensusedLeaf, CompletedAssembled, GateReader, LeafCensus, NotFinished,
        Replay, Tol,
    };
    use std::sync::Arc;

    /// [`AtRestPolicy::leaf_assembled_completed`]: tier 2 over the graft;
    /// its gate runs where it is first read ([`Replay::gate`]).
    pub(crate) fn assembled<T: AtRestPolicy<Leaf = Replay<T>>>(
        assembled: CompletedAssembled<T>,
    ) -> Result<CensusedLeaf<T>, NotFinished> {
        Ok(CensusedLeaf::AtItsGate(Arc::new(Replay::of_assembled(
            assembled.into_assembled(),
        )?)))
    }

    /// [`AtRestPolicy::take`]: a `⊔`'s leaf through its gate's kept run,
    /// that run's decisions entered here, on the log and in the symbolic
    /// session; any other leaf finished here.
    pub(crate) fn take<T: AtRestPolicy<Leaf = Replay<T>>>(
        leaf: &Arc<Replay<T>>,
        tol: Tol,
    ) -> Result<Arc<T::Finished>, NotFinished> {
        match leaf.gate(GateReader::Taker, |assembled| {
            T::finish_assembled(assembled, tol)
        }) {
            Some(outcome) => outcome
                .as_ref()
                .map(|census| Arc::clone(&census.body))
                .map_err(Clone::clone),
            None => T::finish(leaf.built(), tol).map(Arc::new),
        }
    }

    /// [`AtRestPolicy::leaf_door_closed`]: what its gate reads.
    pub(crate) fn door_closed<T: AtRestPolicy>(
        leaf: &Replay<T>,
        record: &Arc<geom_core::sym::NodeRecord>,
    ) {
        leaf.door_closed(record);
    }

    /// [`AtRestPolicy::leaf_census`]: a `⊔`'s gate run, read: its
    /// registrations are the reader's to build on, and its decisions are
    /// entered by its takers alone.
    pub(crate) fn census<T: AtRestPolicy<Leaf = Replay<T>>>(
        leaf: &Arc<Replay<T>>,
        tol: Tol,
    ) -> Option<Result<LeafCensus<T>, NotFinished>> {
        leaf.gate(GateReader::Census, |assembled| {
            T::finish_assembled(assembled, tol)
        })
        .cloned()
    }
}

/// **The switch's leaf where it is the finished body** (`f64`, `Probe`;
/// [`AtRestPolicy::leaf`]): the finish, its decisions held off this
/// node's verdict log and kept on the body for the taker to relog
/// (`docs/predicate-dimension-audit.md` F34), and that taker. A refusal
/// has no taker: its record is relogged here, so the failure carries what
/// its frame recorded on the way to it.
pub(crate) mod held_leaf {
    use super::{AtRestBody, AtRestPolicy, CensusedLeaf, CompletedAssembled, NotFinished};
    use geom_core::k_stats::{Bracket, Recorded, relog};
    use std::sync::Arc;

    /// `finish` run inside a bracket: its outcome and the record it
    /// left, that record relogged here where it refuses.
    fn held<B>(
        finish: impl FnOnce() -> Result<B, NotFinished>,
    ) -> Result<(B, Recorded), NotFinished> {
        let scope = Bracket::open();
        let finished = finish();
        let record = scope.finish();
        match finished {
            Ok(finished) => Ok((finished, record)),
            Err(refused) => {
                relog(&record);
                Err(refused)
            }
        }
    }

    /// [`AtRestPolicy::leaf_completed`]: `finish`, that arm's
    /// [`AtRestPolicy::finish_completed`], held.
    pub(crate) fn completed<T: AtRestPolicy>(
        finish: impl FnOnce() -> Result<AtRestBody<T>, NotFinished>,
    ) -> Result<AtRestBody<T>, NotFinished> {
        held(finish).map(|(body, record)| body.holding(record))
    }

    /// [`AtRestPolicy::leaf_assembled_completed`]: the `⊔`'s gate, held.
    pub(crate) fn assembled<T>(
        assembled: CompletedAssembled<T>,
        tol: super::Tol,
    ) -> Result<CensusedLeaf<T>, NotFinished>
    where
        T: AtRestPolicy<Finished = AtRestBody<T>, Leaf = AtRestBody<T>>,
    {
        let (censused, record) = held(|| T::finish_assembled_completed(assembled, tol))?;
        let body = Arc::new(censused.body.holding(record));
        Ok(CensusedLeaf::Finished {
            leaf: Arc::clone(&body),
            body,
            rows: censused.rows,
            findings: censused.findings,
        })
    }

    /// [`AtRestPolicy::take`]: the same `Arc`, its held record relogged.
    pub(crate) fn take<T>(leaf: &Arc<AtRestBody<T>>) -> Result<Arc<AtRestBody<T>>, NotFinished>
    where
        T: AtRestPolicy,
    {
        leaf.relog_held();
        Ok(Arc::clone(leaf))
    }
}

/// **What a `⊔`'s gate decided over its replay at a box scalar**
/// ([`AtRestPolicy::leaf_census`]): the finished body, the census's rows
/// and its findings ([`Censused`]).
pub struct LeafCensus<T: AtRestPolicy> {
    /// The finished body.
    pub body: Arc<T::Finished>,
    /// The census's rows ([`Censused::rows`]).
    pub rows: Vec<crate::OwnRow>,
    /// The census's findings ([`Censused::findings`]).
    pub findings: Vec<ValidationError>,
}

impl<T: AtRestPolicy> Clone for LeafCensus<T> {
    fn clone(&self) -> Self {
        Self {
            body: Arc::clone(&self.body),
            rows: self.rows.clone(),
            findings: self.findings.clone(),
        }
    }
}

/// **A `⊔`'s gate, run over its replay and kept** ([`Replay::gate`]): what
/// it decided, a refusal too, and what deciding it left.
struct GateRun<T: AtRestPolicy> {
    outcome: Result<LeafCensus<T>, NotFinished>,
    left: geom_core::k_stats::Left,
}

/// **Who asks for a `⊔`'s gate** ([`Replay::gate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GateReader {
    /// A taker of the finished body ([`AtRestPolicy::take`]), whose
    /// decisions the gate's are.
    Taker,
    /// A reader of the census's verdict ([`AtRestPolicy::leaf_census`]),
    /// which enters none of them.
    Census,
}

impl<T: AtRestPolicy> Clone for GateRun<T> {
    fn clone(&self) -> Self {
        Self {
            outcome: self.outcome.clone(),
            left: self.left.clone(),
        }
    }
}

impl<T: AtRestPolicy> fmt::Debug for Replay<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            body,
            records,
            gated,
        } = self;
        f.debug_struct("Replay")
            .field("body", body)
            .field("records", records)
            .field("assembled", &gated.is_some())
            .field(
                "gated",
                &gated.as_ref().is_some_and(|g| g.run.get().is_some()),
            )
            .finish()
    }
}

impl<T: AtRestPolicy> Replay<T> {
    /// Tier 2 over `built`'s body, the replay kept where it passes,
    /// holding the records it was handed, unread: a replay carries no
    /// verdict, on its records as on its body.
    ///
    /// # Errors
    ///
    /// Tier 2's findings.
    pub(crate) fn of(built: Built<T>) -> Result<Self, NotFinished> {
        let Built { body, records, .. } = built;
        geom_core::k_stats::checking(|| crate::validate::validate_closed(&body))
            .map_err(NotFinished::new)?;
        Ok(Self {
            body,
            records,
            gated: None,
        })
    }

    /// The body, the replay given up.
    #[must_use]
    pub fn into_body(self) -> Body<T> {
        self.body
    }

    /// The contact records it was handed.
    #[must_use]
    pub fn records(&self) -> &ContactRecords {
        &self.records
    }

    /// The body and its records as a door hands them to a gate: what
    /// the box scalars' taker finishes ([`AtRestPolicy::take`]).
    pub(crate) fn built(&self) -> Built<T> {
        Built {
            body: self.body.clone(),
            records: self.records.clone(),
            operands: Vec::new(),
        }
    }
}

impl<T: AtRestPolicy> Replay<T> {
    /// Tier 2 over a `⊔`'s graft, the replay holding the records its
    /// arrivals carried and the arrivals themselves, for the taker
    /// whose census decides between them.
    ///
    /// # Errors
    ///
    /// Tier 2's findings.
    pub(crate) fn of_assembled(assembled: Assembled<T>) -> Result<Self, NotFinished> {
        let Assembled {
            body,
            carried,
            arrivals,
        } = assembled;
        geom_core::k_stats::checking(|| crate::validate::validate_closed(&body))
            .map_err(NotFinished::new)?;
        Ok(Self {
            body,
            records: carried,
            gated: Some(Gated::over(arrivals)),
        })
    }

    /// **A `⊔`'s gate, kept for every reader of this value**: its census
    /// is part of its gate and is asked once per value, as the `f64`
    /// leaf's finish is (`AtRestPolicy::leaf_assembled`). The first reader
    /// runs `gate` over the graft and its arrivals. Each taker enters what
    /// it decided as its own, once per take, and a reader of the census's
    /// verdict enters none of it ([`GateReader`],
    /// `docs/predicate-dimension-audit.md` F34). `None` for any other leaf.
    ///
    /// In the symbolic session it runs in a scope of its own, the maker's
    /// ([`Gated`]), over the registrations of the node that made this leaf.
    ///
    /// The run is keyed by the value alone. The gate reads the replay, its
    /// scalar's lanes (`CertifiedLanes::held`, a function of the scalar),
    /// the run's tolerance ([`Tol`] has one inhabitant in a process, so no
    /// reader can ask at another), and at `Sym<T>` the symbolic session
    /// installed on the thread: its budget and rules, which are one drive's,
    /// and its door's registrations. A drive's node store serves one
    /// replay to several leaves, each in a session of its own on the
    /// drive's table (`editor_core`'s `eval/store.rs`); it does so only
    /// where their boxes agree on every parameter that the door reads, so
    /// whichever leaf runs the gate leaves the run that each would.
    ///
    /// **No reader waits for another's run.** The gate runs with no lock
    /// held, and two first readers at once each run it, to one answer and
    /// one record, so whichever is kept is the other's. A run can map over
    /// a rayon pool, whose waiting thread can be handed a reader of this
    /// same gate: that one runs it too, and ends.
    pub(crate) fn gate(
        &self,
        reader: GateReader,
        gate: impl FnOnce(Assembled<T>) -> Result<Censused<T>, NotFinished>,
    ) -> Option<&Result<LeafCensus<T>, NotFinished>> {
        use geom_core::k_stats::{Got, read_or_derive, serve_or_derive};
        let gated = self.gated.as_ref()?;
        let run = || {
            #[cfg(debug_assertions)]
            GATES.with(|n| n.set(n.get().saturating_add(1)));
            // Unset where no evaluator closes a node over this leaf: a
            // caller of the kernel's doors, who registers nothing.
            geom_core::sym::reads(gated.door.get());
            // The replay read none of its arrivals' verdicts; its taker's
            // gate carries them, as a finish of the graft would.
            gate(Assembled {
                body: self.body.clone(),
                carried: self.records.clone(),
                arrivals: gated.arrivals.clone(),
            })
            .map(|censused| LeafCensus {
                body: Arc::new(censused.body),
                rows: censused.rows,
                findings: censused.findings,
            })
        };
        let kept = gated.run.get().map(|kept| (kept, &kept.left));
        let got = match reader {
            GateReader::Taker => serve_or_derive(kept, gated.mints, run),
            GateReader::Census => read_or_derive(kept, gated.mints, run),
        };
        let run = match got {
            Got::Held(kept) => kept,
            Got::Derived(outcome, left) => gated.run.get_or_init(|| GateRun { outcome, left }),
        };
        Some(&run.outcome)
    }

    /// **The node that made this leaf has closed with `record`**, which its
    /// gate reads. Told once: a leaf that a later node's value shares, or a
    /// value served to a later run, holds the record of the node that made
    /// it. Nothing for a leaf that is no `⊔`'s.
    pub(crate) fn door_closed(&self, record: &Arc<geom_core::sym::NodeRecord>) {
        if let Some(gated) = &self.gated {
            gated.door.get_or_init(|| Arc::clone(record));
        }
    }
}

impl<T: AtRestPolicy> Deref for Replay<T> {
    type Target = Body<T>;

    fn deref(&self) -> &Body<T> {
        &self.body
    }
}

impl<T: AtRestPolicy> Replay<T> {
    /// **This replay under an isometry**: its data mapped, and every
    /// family not up to isometry asked of the image
    /// ([`asked_after_isometry`]), the session box: a move asks the box
    /// whatever it moves. Its tier 2 is topology, which no map moves; what
    /// a `⊔`'s replay holds of its arrivals is moved with the body
    /// ([`Arrivals::moved`]: the arrival map as it is, the kept verdict
    /// through [`moved_kept`], a reflection's side swap included).
    ///
    /// **Two logs, and which one this ask reaches.** A node's VERDICT log
    /// (`geom_core::k_stats`' record of the decisions a node made, which a
    /// drive compares lane against lane) is not the decision counters the
    /// census pins read (the symbolic and numeric tallies per predicate,
    /// which count every decision made, logged or not). The ask always
    /// runs, so it always counts: the `+1 numeric` session-box decision per
    /// move the pins carry, whichever log it reaches. Where this scalar's taker finishes the leaf
    /// ([`AtRestPolicy::TAKE_FINISHES`], the box scalars) it asks the box
    /// of the same image and logs it there, so the ask is held off this
    /// node's verdict log, as the `f64` and `Probe` leaf's moved finish is
    /// ([`AtRestPolicy::leaf`], `docs/predicate-dimension-audit.md` F34),
    /// and both lanes log the box once, at the taker. Where it does not
    /// (`f64` and `Probe`, and a dual over either, whose taker is its
    /// base's and finishes nothing), nothing
    /// else would log it, so the ask is logged here. A refusal has no
    /// taker: its record is relogged here at every scalar.
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses ([`moved_body`]);
    /// [`MoveError::NotFinished`] holding the session box's finding, or
    /// completion's refusal of a row the image derives again
    /// ([`moved_and_asked`]).
    pub fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        let Self {
            body: source,
            records,
            gated,
        } = self;
        let body = moved_and_asked(source, iso, !T::TAKE_FINISHES, tol)?;
        // What a `⊔`'s replay keeps for its taker is about this body in
        // this frame, so it moves with it ([`moved_kept`]).
        // The image is another value, made here, and its gate is its own.
        let gated = gated
            .as_ref()
            .map(|gated| gated.arrivals.moved(source, iso).map(Gated::over))
            .transpose()
            .map_err(MoveError::Map)?;
        Ok(Self {
            body,
            records: records.clone(),
            gated,
        })
    }
}

/// **Which kind of value a body is held as** ([`AtRestPolicy::Finished`]
/// or [`AtRestPolicy::Leaf`]): what decides whether its move's ask
/// reaches the verdict log ([`HeldKind::move_logs_its_ask`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldKind {
    /// A finished body ([`FinishedBody`]).
    Finished,
    /// A sweep door's leaf ([`LeafBody`]).
    Leaf,
}

impl HeldKind {
    /// **Whether a move of a body held this way logs its ask** on the
    /// node's verdict log, at `T` ([`FinishedBody::MOVE_LOGS_ITS_ASK`],
    /// [`LeafBody::MOVE_LOGS_ITS_ASK`]).
    #[must_use]
    pub fn move_logs_its_ask<T: AtRestPolicy>(self) -> bool {
        match self {
            Self::Finished => <T::Finished as FinishedBody>::MOVE_LOGS_ITS_ASK,
            Self::Leaf => <T::Leaf as LeafBody>::MOVE_LOGS_ITS_ASK,
        }
    }
}

/// **The one move-and-ask**: `body`'s data under `iso` ([`moved_body`]),
/// its rows completed where the map owes any, and every family not up
/// to isometry asked of the image
/// ([`asked_after_isometry`]), the ask bracketed and relogged onto the
/// node's verdict log where `logged`, and on a refusal always (a refusal
/// has no taker to log it). Every move of a finished value, and every
/// placed image a graft takes ([`FinishedBody::placed_image`]), asks
/// through it (a dual's pair through its base's), each passing the rule of the kind it moves
/// ([`HeldKind::move_logs_its_ask`]).
///
/// A move keeps every row it can map, and derives again, here, the rows
/// it cannot ([`Owed`]): a reflection's, every one, and the fitted rows
/// of a line whose parameter the map stretched, on their faces alone. A
/// move that owes none runs no completion.
///
/// # Errors
///
/// [`MoveError::Map`] where the data map refuses; [`MoveError::NotFinished`]
/// holding the session box's finding, or the band's, or completion's
/// refusal of a row the image derives again.
///
/// Its callers are `AtRestBody`'s and `Replay`'s own moves and placed
/// images, neither of which a dual holds (an `AtRestBody` is made only by
/// a certifying finish, a `Replay` is a box scalar's leaf); a bound saying
/// so cannot be spelled on their generic impls, whose `T: AtRestPolicy`
/// does not imply it. A dual's pair moves and places through its base
/// ([`crate::OverBase`]).
pub(crate) fn moved_and_asked<T: AtRestPolicy>(
    body: &Body<T>,
    iso: &crate::Isometry<T>,
    logged: bool,
    tol: Tol,
) -> Result<Body<T>, MoveError> {
    let (mut body, owed) = moved_body(body, iso, tol).map_err(MoveError::Map)?;
    let refused = match owed {
        Owed::Nothing => Vec::new(),
        // A motion keeps the source's topology and keys, so the image
        // holds tiers 1 and 2 as the finished source did, completion's
        // one precondition ([`complete_in_place`]).
        Owed::Faces(faces) => refusals(crate::pcurves::complete_faces(&mut body, &faces, tol)),
        Owed::Whole => complete_in_place(&mut body, tol).map_err(MoveError::NotFinished)?,
    };
    let scope = geom_core::k_stats::Bracket::open();
    let asked = asked_after_isometry(&body, tol);
    let record = scope.finish();
    if asked.is_err() || !refused.is_empty() || logged {
        geom_core::k_stats::relog(&record);
    }
    with_refusals(asked, refused).map_err(MoveError::NotFinished)?;
    Ok(body)
}

/// **Every family not up to isometry, asked of `image`**
/// ([`FindingFamily::up_to_isometry`]): what a move asks again.
///
/// # Errors
///
/// [`NotFinished`] holding each such family's finding, or the band's.
pub(crate) fn asked_after_isometry<T: geom_brep::ScalarLanes>(
    image: &Body<T>,
    tol: Tol,
) -> Result<(), NotFinished> {
    let band = geom_core::Band::linear(tol)
        .map_err(|error| NotFinished::new(vec![ValidationError::Band { error }]))?;
    let findings: Vec<ValidationError> = FindingFamily::ALL
        .into_iter()
        .filter_map(|family| geom_core::k_stats::checking(|| family.asked_again(image, band)).err())
        .flatten()
        .collect();
    if findings.is_empty() {
        Ok(())
    } else {
        Err(NotFinished::new(findings))
    }
}

/// **Every family not up to isometry, asked of `own` where it stands
/// under `motion`** ([`FindingFamily::asked_at`]): what
/// [`asked_after_isometry`] asks of the moved image, asked of the
/// image's own data with no body moved. The door a copy is placed by
/// asks it of the copy's placement (`[placement.frame]`: a copy's world
/// placement is asked by the door that places it, not by the readers
/// that read it).
///
/// # Errors
///
/// [`MoveError::Map`] where the motion does not map a carrier;
/// [`MoveError::NotFinished`] holding each such family's finding, or the
/// band's.
pub fn session_box_at<T: geom_brep::ScalarLanes + geom_core::Decide<Value = T>>(
    own: &Body<T>,
    motion: &geom_core::RigidMotion<T>,
    tol: Tol,
) -> Result<(), MoveError> {
    session_box_of(own, motion, tol)
}

/// [`session_box_at`] at any scalar: the body of the asks a finished body
/// or a leaf makes of itself ([`FinishedBody::asked_at`]). Its callers
/// are `AtRestBody`'s and `Replay`'s own: an `AtRestBody` is made only by
/// a certifying finish, and a `Replay` is a box scalar's leaf, neither of
/// which carries a tangent; the bound that says so on the pub door cannot
/// be spelled on their generic impls, whose `T: AtRestPolicy` does not
/// imply it. A dual's pair asks its base ([`crate::OverBase`]).
pub(crate) fn session_box_of<T: geom_brep::ScalarLanes>(
    own: &Body<T>,
    motion: &geom_core::RigidMotion<T>,
    tol: Tol,
) -> Result<(), MoveError> {
    let band = geom_core::Band::linear(tol).map_err(|error| {
        MoveError::NotFinished(NotFinished::new(vec![ValidationError::Band { error }]))
    })?;
    let mut findings = Vec::new();
    for family in FindingFamily::ALL {
        match family.asked_at(own, motion, band) {
            Ok(()) => {}
            Err(MoveError::NotFinished(found)) => findings.extend(found.into_findings()),
            Err(map) => return Err(map),
        }
    }
    if findings.is_empty() {
        Ok(())
    } else {
        Err(MoveError::NotFinished(NotFinished::new(findings)))
    }
}

/// **Whether points that stand for geometry which is no body lie in the
/// session box** — a drawn outline the viewer moves, say — by the one
/// decision a body is asked ([`session_box_at`]'s box family): their
/// largest `|coordinate|`, plus `slack`, the caller's bound on how far
/// the geometry between them stands past them (a chord's sagitta), read
/// as a reach bounded from above.
///
/// # Errors
///
/// [`NotFinished`] holding [`ValidationError::OutsideSessionBox`], or
/// the band's finding.
pub fn points_in_session_box(
    points: impl IntoIterator<Item = geom_core::Point3<f64>>,
    slack: f64,
    tol: Tol,
) -> Result<(), NotFinished> {
    let band = geom_core::Band::linear(tol)
        .map_err(|error| NotFinished::new(vec![ValidationError::Band { error }]))?;
    crate::session_box::points_reach_in_session_box(points, slack, band)
        .map_err(|finding| NotFinished::new(vec![finding]))
}

/// **The rows a move's image owes**, for the door that takes it to
/// derive again ([`moved_body`]).
#[derive(Debug)]
pub(crate) enum Owed {
    /// None: the map carried every row.
    Nothing,
    /// The rows of these faces, each holding a half-edge whose fit the map
    /// did not carry ([`crate::transform`]'s `Mapped`).
    Faces(Vec<crate::entity::FaceKey>),
    /// Every row: a reflection's image, which the mirror leaves rowless.
    Whole,
}

/// **`body` under `iso`**, the reflection's reversal included and its
/// rows dropped ([`crate::mirror`]): the data map behind every `moved`
/// door, and the rows the image owes ([`Owed`]). The door that takes the
/// image derives them again ([`moved_and_asked`], a leaf's finish).
///
/// # Errors
///
/// The map's own refusal: a state the gate refuses, which a finished
/// body or a leaf never holds, or an image the map cannot restate.
pub(crate) fn moved_body<T: AtRestPolicy>(
    body: &Body<T>,
    iso: &crate::Isometry<T>,
    tol: Tol,
) -> Result<(Body<T>, Owed), crate::TransformError> {
    match iso {
        crate::Isometry::Proper(_) => {
            let mapped = crate::transform::map_isometry(body, iso)?;
            let mut faces: Vec<crate::entity::FaceKey> = mapped
                .dropped
                .iter()
                .map(|&he| {
                    let face = mapped
                        .body
                        .get_half_edge(he)
                        .and_then(|h| mapped.body.get_loop(h.parent_loop))
                        .map(|l| l.face);
                    let Some(face) = face else {
                        unreachable!(
                            "{he:?}: a dropped row's half-edge resolves; the map keeps every key"
                        )
                    };
                    face
                })
                .collect();
            faces.sort_unstable();
            faces.dedup();
            let owed = if faces.is_empty() {
                Owed::Nothing
            } else {
                Owed::Faces(faces)
            };
            Ok((mapped.body, owed))
        }
        crate::Isometry::Improper(r) => {
            crate::mirror::mirror_body(body, r, tol).map(|b| (b, Owed::Whole))
        }
    }
}

/// **What every scalar's leaf is** ([`AtRestPolicy::Leaf`]): a sweep
/// door's result, read through [`Deref`] like a finished body. A
/// consumer that takes a finished body takes it through the one taker
/// door, [`take`].
pub trait LeafBody:
    Deref<Target = Body<Self::Scalar>> + Clone + fmt::Debug + Send + Sync + 'static
{
    /// The scalar this is the leaf of.
    type Scalar: AtRestPolicy<Leaf = Self>;

    /// The body, construction state again.
    #[must_use]
    fn into_body(self) -> Body<Self::Scalar>;

    /// The contact records its door decided ([`FinishedBody::records`]).
    #[must_use]
    fn records(&self) -> &ContactRecords;

    /// **This leaf as an operand of a later finish**
    /// ([`FinishedBody::operand`]): `Some` where the leaf is a finished
    /// body (the point scalars), `None` for a replay.
    #[must_use]
    fn operand(&self) -> Option<crate::FinishedOperand<Self::Scalar>>;

    /// **This leaf under an isometry**, a leaf of the same kind: the
    /// image's leaf at `f64` and `Probe` ([`AtRestPolicy::leaf`] of the
    /// moved body, its finish held off the log), [`Replay::moved_by`] where
    /// it is a replay. While the box-scalar switch lives a leaf's held
    /// record must be what the box lane's taker decides of the same body,
    /// and that taker runs tier 3 on the image, so a moved leaf is
    /// finished again on its image; that re-finish goes with the switch,
    /// and a finished value's move ([`FinishedBody::moved`]) runs none.
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses ([`moved_body`]);
    /// [`MoveError::NotFinished`] holding the image's leaf's findings,
    /// the session box among them.
    fn moved_by(&self, iso: &crate::Isometry<Self::Scalar>, tol: Tol) -> Result<Self, MoveError>;

    /// **Whether this body, standing under `motion`, is in the session
    /// box** ([`session_box_at`]): the question a placement asks of where
    /// a copy stands, with no body moved. Asked of the body that holds the
    /// verdict: at a dual, the base's ([`crate::OverBase`]). No default:
    /// each finished type says which body it asks.
    ///
    /// # Errors
    ///
    /// As [`session_box_at`].
    fn asked_at(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        tol: Tol,
    ) -> Result<(), MoveError>;

    /// **Its image under `motion`, the session box asked of it**: what a
    /// graft places, `logged` as [`HeldKind::move_logs_its_ask`] says. The
    /// box is asked of the body that holds the verdict: at a dual, the
    /// base's image, beside which the dual body is mapped and asked
    /// nothing ([`crate::OverBase`]).
    ///
    /// # Errors
    ///
    /// As [`LeafBody::moved_by`].
    fn placed_image(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<Self::Scalar>, MoveError>;

    /// **Whether a move of this leaf logs its session-box ask** on the
    /// node's verdict log, where the move asks alone
    /// ([`moved_and_asked`]): at `f64` and `Probe` never, the image's
    /// leaf finish being held off the log ([`AtRestPolicy::leaf`]); at a
    /// replay as [`Replay::moved_by`] says.
    const MOVE_LOGS_ITS_ASK: bool;

    /// **This leaf under a rigid motion** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// [`NotFinished`]: the image's leaf's findings, and a motion's map
    /// refusal as [`MoveError::under_a_motion`] states it.
    fn moved(
        &self,
        motion: &geom_core::RigidMotion<Self::Scalar>,
        tol: Tol,
    ) -> Result<Self, NotFinished> {
        self.moved_by(&crate::Isometry::Proper(*motion), tol)
            .map_err(MoveError::under_a_motion)
    }

    /// **This leaf's mirror image** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// As [`Self::moved_by`].
    fn mirrored(
        &self,
        reflection: &crate::Reflection<Self::Scalar>,
        tol: Tol,
    ) -> Result<Self, MoveError> {
        self.moved_by(&crate::Isometry::Improper(*reflection), tol)
    }
}

impl<T: AtRestPolicy<Leaf = Self>> LeafBody for AtRestBody<T> {
    type Scalar = T;
    const MOVE_LOGS_ITS_ASK: bool = false;

    fn into_body(self) -> Body<T> {
        AtRestBody::into_body(self)
    }

    fn records(&self) -> &ContactRecords {
        AtRestBody::records(self)
    }

    fn operand(&self) -> Option<crate::FinishedOperand<T>> {
        Some(AtRestBody::operand(self))
    }

    /// The image's data ([`moved_body`]) finished as a leaf
    /// ([`AtRestPolicy::leaf`]), its source's embedding facts carried:
    /// an isometry keeps the verdict, so the image asks no face pair. It does not go through
    /// [`moved_and_asked`]: where the leaf is an `AtRestBody` (`f64`,
    /// `Probe`, the duals) the leaf is the full finish of the image,
    /// which asks every family, the session box among them, so the
    /// move-and-ask's ask would be asked twice. The finish holds its
    /// decisions off the log as the leaf's rule says
    /// ([`Self::MOVE_LOGS_ITS_ASK`]).
    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        // The leaf's finish completes every row, the owed ones among them.
        let (image, _owed) = moved_body(self, iso, tol).map_err(MoveError::Map)?;
        // The image's gate reads its records again; the bar is its
        // source's, which an isometry does not change.
        T::leaf(
            Built::of(image)
                .recording(self.records().clone())
                .image_of(Some(AtRestBody::operand(self))),
            tol,
        )
        .map(|image| image.at_the_bar_of(self))
        .map_err(MoveError::NotFinished)
    }

    fn asked_at(&self, motion: &geom_core::RigidMotion<T>, tol: Tol) -> Result<(), MoveError> {
        session_box_of(self, motion, tol)
    }

    fn placed_image(
        &self,
        motion: &geom_core::RigidMotion<T>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<T>, MoveError> {
        moved_and_asked(self, &crate::Isometry::Proper(*motion), logged, tol)
    }
}

impl<T: AtRestPolicy<Leaf = Self>> LeafBody for Replay<T> {
    type Scalar = T;
    const MOVE_LOGS_ITS_ASK: bool = !T::TAKE_FINISHES;

    fn into_body(self) -> Body<T> {
        Replay::into_body(self)
    }

    fn records(&self) -> &ContactRecords {
        Replay::records(self)
    }

    fn operand(&self) -> Option<crate::FinishedOperand<T>> {
        None
    }

    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        Replay::moved_by(self, iso, tol)
    }

    fn asked_at(&self, motion: &geom_core::RigidMotion<T>, tol: Tol) -> Result<(), MoveError> {
        session_box_of(self, motion, tol)
    }

    fn placed_image(
        &self,
        motion: &geom_core::RigidMotion<T>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<T>, MoveError> {
        moved_and_asked(self, &crate::Isometry::Proper(*motion), logged, tol)
    }
}

/// **The one taker door** ([`AtRestPolicy::take`]): a scalar's leaf as
/// the finished body a door that takes finished bodies takes. The same
/// `Arc` where the leaf is the finished body (at `f64` and `Probe`, its
/// held finish record relogged here; at a dual, as it is); at the box
/// scalars a sweep's leaf finished here, logged, and a `⊔`'s gate run
/// once per value, its record relogged here at every take.
///
/// # Errors
///
/// [`NotFinished`]: the finish's findings, at the box scalars.
pub fn take<T: AtRestPolicy>(
    leaf: &Arc<T::Leaf>,
    tol: Tol,
) -> Result<Arc<T::Finished>, NotFinished> {
    T::take(leaf, tol)
}

#[cfg(debug_assertions)]
thread_local! {
    static FINISHES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static PAIRS_ASKED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static GATES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// `n` face pairs handed to the embedding question's walk (a face
/// against itself one pair).
#[cfg(debug_assertions)]
pub(crate) fn count_pairs_asked(n: usize) {
    PAIRS_ASKED.with(|c| c.set(c.get().saturating_add(n as u64)));
}

/// **The face pairs the embedding question's walk was handed on this
/// thread so far**, a face against itself one pair: at the at-rest gate,
/// what the finishes did not carry ([`crate::FinishedOperand`]). `cfg(debug_assertions)`,
/// read as a difference, as [`finishes_on_this_thread`] is.
#[cfg(debug_assertions)]
#[must_use]
pub fn pairs_asked_on_this_thread() -> u64 {
    PAIRS_ASKED.with(std::cell::Cell::get)
}

/// **The `⊔` gates run over a box scalar's replay on this thread so
/// far** ([`Replay::gate`]), as [`finishes_on_this_thread`] counts
/// finishes: a per-thread instrument, not a per-value count. A run is
/// counted on the thread that first read the value. A caller reads a
/// DIFFERENCE across an operation that runs on its own thread (a
/// sequential evaluation's reads), and holds one value's runs to one by
/// reading them all there.
#[cfg(debug_assertions)]
#[must_use]
pub fn gates_on_this_thread() -> u64 {
    GATES.with(std::cell::Cell::get)
}

/// One tier-3 run of a certifying scalar's finish
/// ([`AtRestPolicy::finish`], through [`AtRestBody`]'s constructor).
pub(crate) fn count_finish() {
    #[cfg(debug_assertions)]
    FINISHES.with(|n| n.set(n.get().saturating_add(1)));
}

/// **The tier-3 finishes run on this thread so far**: each run of a
/// certifying scalar's [`AtRestPolicy::finish`], refusals included,
/// wherever it was reached from (a door's own, a leaf's, a taker's).
///
/// `cfg(debug_assertions)`-gated, as `editor_core::gathers_on_this_thread`
/// is and for the same reason: this workspace's release profile keeps
/// debug assertions. A caller reads a DIFFERENCE across the operation it
/// asks about; the absolute value means nothing.
#[cfg(debug_assertions)]
#[must_use]
pub fn finishes_on_this_thread() -> u64 {
    FINISHES.with(std::cell::Cell::get)
}

/// **`built` finished at its scalar** ([`AtRestPolicy::finish`]), the
/// one spelling a caller outside the policy names: a body with the
/// records its door decided ([`Built`]), or a bare body, which touches
/// nothing.
///
/// # Errors
///
/// [`NotFinished`]: every finding the scalar's gate made.
pub fn finish<T: AtRestPolicy>(built: Built<T>, tol: Tol) -> Result<T::Finished, NotFinished> {
    T::finish(built, tol)
}

/// **A `⊔`'s graft finished at its scalar**
/// ([`AtRestPolicy::finish_assembled`]).
///
/// # Errors
///
/// [`NotFinished`]: tier 3's findings. Nothing the census finds
/// refuses.
pub fn finish_assembled<T: AtRestPolicy>(
    assembled: Assembled<T>,
    tol: Tol,
) -> Result<Censused<T>, NotFinished> {
    T::finish_assembled(assembled, tol)
}

/// **Why a body is not a finished body**: the non-empty list of what
/// the scalar's gate found, every finding kept and none folded into
/// another. A door's error holds it whole in one variant and names only
/// its subject. At a dual, where the copy to the base refuses, the list
/// is the one finding the copy stopped on, among those the base's gate
/// would name of the same defect, the gate never having run
/// ([`crate::OverBase`], "What a refused copy says").
#[derive(Clone, Debug, PartialEq)]
pub struct NotFinished {
    findings: Vec<ValidationError>,
}

impl NotFinished {
    /// The gate's findings.
    ///
    /// # Panics
    ///
    /// On an empty list: a gate that refused found something.
    pub(crate) fn new(findings: Vec<ValidationError>) -> Self {
        assert!(
            !findings.is_empty(),
            "a gate refused a body and found nothing: every refusal names a finding"
        );
        Self { findings }
    }

    /// Every finding, in the order the gate made them; never empty.
    #[must_use]
    pub fn as_slice(&self) -> &[ValidationError] {
        &self.findings
    }

    /// A refusal over `findings`, for the rows that render a door's
    /// error without running its gate.
    ///
    /// # Panics
    ///
    /// On an empty list.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    #[doc(hidden)]
    #[must_use]
    pub fn for_tests(findings: Vec<ValidationError>) -> Self {
        Self::new(findings)
    }

    /// The findings, the refusal given up.
    #[must_use]
    pub fn into_findings(self) -> Vec<ValidationError> {
        self.findings
    }

    /// **The census reading in band this refusal is**, where it is one:
    /// every finding reads a recorded pair in the band
    /// ([`CensusEscalation::of`]), and the first is the one a door's
    /// escalated refusal carries. `None` where any finding is not, so
    /// a finding that is a fault refuses as one.
    #[must_use]
    pub fn census_escalation(&self) -> Option<CensusEscalation> {
        let readings: Option<Vec<CensusEscalation>> =
            self.findings.iter().map(CensusEscalation::of).collect();
        readings?.first().copied()
    }

    /// Each family the findings fall in, in the order its first finding
    /// was made, with its findings in theirs.
    #[must_use]
    pub fn by_family(&self) -> Vec<(FindingFamily, Vec<&ValidationError>)> {
        let mut groups: Vec<(FindingFamily, Vec<&ValidationError>)> = Vec::new();
        for finding in &self.findings {
            let family = finding.family();
            match groups.iter_mut().find(|(f, _)| *f == family) {
                Some((_, members)) => members.push(finding),
                None => groups.push((family, vec![finding])),
            }
        }
        groups
    }
}

impl NotFinished {
    /// **What this refusal is to a caller** ([`geom_core::ladder::Refusal`]),
    /// read off its findings alone ([`ValidationError::refusal`]), whatever
    /// order the gate made them in:
    ///
    /// 1. any definite finding aborts, whatever stands beside it;
    /// 2. else any finding unbuilt or at a limit makes the refusal a limit:
    ///    no tolerance clears it, so none is offered for the rest;
    /// 3. else any finding whose allowed work ran out makes it a reached
    ///    cap: more work changes nothing in the body or the tolerance, so
    ///    it is offered before a lever that does. It stands behind a limit
    ///    here, where a ladder ranks it ahead: a ladder needs one reading
    ///    to answer, and a gate needs every finding cleared, which more
    ///    work cannot do beside a limit;
    /// 4. else, where any finding is in band, the refusal offers a
    ///    tolerance only where every finding left (in band, or at the
    ///    kernel's limit) offers one, and then the binding one, the
    ///    smallest, which decides every other margin too. Where any offers
    ///    none it is in band with no margin, the move: a finding in band
    ///    with no margin, or a margin no run's tolerance decides, is
    ///    cleared by moving the geometry alone; and beside a finding at
    ///    the kernel's limit no tolerance clears both, since tightening
    ///    does not settle that limit and loosening, its last resort, widens
    ///    the band the margins sit in;
    /// 5. else the kernel's limit ([`Refusal::Unsettled`]).
    ///
    /// The ladder's [`geom_core::ladder::Evidence`] keeps the first reading
    /// of each kind, which is a climb's order; a gate's findings are in
    /// arena order, and its margins are independent, so this ranks them by
    /// value instead.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] where any finding is definite.
    ///
    /// [`Refusal::Unsettled`]: geom_core::ladder::Refusal::Unsettled
    pub fn refusal(&self) -> geom_brep::recourse::Standing {
        use geom_core::ladder::Refusal;
        let standings = self
            .findings
            .iter()
            .map(ValidationError::refusal)
            .collect::<Result<Vec<_>, _>>()?;
        if standings.contains(&Refusal::Limit) {
            return Ok(Refusal::Limit);
        }
        if let Some(capped) = standings.iter().find(|s| matches!(s, Refusal::Capped(_))) {
            return Ok(*capped);
        }
        if !standings
            .iter()
            .any(|s| matches!(s, Refusal::Margin(_) | Refusal::InBand))
        {
            return Ok(Refusal::Unsettled);
        }
        let offers: Option<Vec<(geom_core::Indeterminate, f64)>> = standings
            .iter()
            .map(|s| match s {
                Refusal::Margin(cause) => cause.offered_band().map(|band| (*cause, band.zero())),
                Refusal::InBand | Refusal::Limit | Refusal::Unsettled | Refusal::Capped(_) => None,
            })
            .collect();
        Ok(offers
            .and_then(|offers| {
                offers.into_iter().min_by(|(a, x), (b, y)| {
                    // Two margins offering one tolerance are ranked by their
                    // predicate, then by their whole reading's `Debug`, only
                    // so the pick does not depend on the findings' order:
                    // `MarginDiag` (a value, an enclosure, or poison, with
                    // its tag) has no total order of its own to break the
                    // tie with, and either pick offers the same tolerance.
                    x.total_cmp(y)
                        .then_with(|| a.predicate.cmp(&b.predicate))
                        .then_with(|| format!("{a:?}").cmp(&format!("{b:?}")))
                })
            })
            .map_or(Refusal::InBand, |(binding, _)| Refusal::Margin(binding)))
    }

    /// **The cap the findings reached**, or `None` where more work is not
    /// what they lack ([`Self::refusal`]).
    #[must_use]
    pub fn capped(&self) -> Option<geom_core::descent::Capped> {
        match self.refusal() {
            Ok(geom_core::ladder::Refusal::Capped(capped)) => Some(capped),
            _ => None,
        }
    }
}

/// **What a census reading in band was deciding**, as a door's
/// escalated refusal names it ([`CensusEscalation`]): its subject is the
/// census's own words for the finding ([`Self::subject`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CensusDecision {
    /// Whether two of the body's cells touch, or how they lie where they
    /// do ([`ValidationError::CensusEscalated`]).
    Touch {
        /// One of the two.
        a: crate::EntityId,
        /// The other.
        b: crate::EntityId,
    },
    /// Whether two faces touch, as the contact certifier reads a
    /// recorded pair ([`crate::contact::ContactRefusal::Escalated`]).
    FacesTouch,
    /// How two faces' regions overlap on their carrier
    /// ([`crate::ChartRegionError::Escalated`]).
    RegionsOverlap,
    /// Where a point lies against a face
    /// ([`crate::ContainError::Escalated`]): the walk's decision where
    /// the escalation names one, and how its reading stood.
    Containment {
        /// The walk's decision, where the escalation carries one.
        decision: Option<crate::ContainDecision>,
        /// How its refused reading stood.
        escalation: crate::Escalation,
    },
}

impl CensusDecision {
    /// What the decision decides, as a clause with no colon or dash of
    /// its own: the census's own subject for it.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Touch { a, b } => crate::validate::cells_subject(a, b),
            Self::FacesTouch => crate::validate::FACES_TOUCH_SUBJECT,
            Self::RegionsOverlap => crate::chart_region::OVERLAP_SUBJECT,
            Self::Containment { decision, .. } => crate::contain::placement_subject(decision),
        }
    }
}

/// **A census reading of a recorded pair in the band**: the decision it
/// was taking, with its typed reason, and the predicate's diagnostic,
/// its margin inside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CensusEscalation {
    /// What the census was deciding.
    pub decision: CensusDecision,
    /// The escalating predicate and its margin.
    pub cause: geom_core::Indeterminate,
}

impl CensusEscalation {
    /// `finding` where it is a census reading in band with a margin.
    /// A census finding with no margin to carry (two coincident edges'
    /// wedges read in band, a ray walk every ray of which grazed) is
    /// not one. Each census cause is matched whole, so a cause added to
    /// one is placed here by whoever adds it.
    #[must_use]
    pub fn of(finding: &ValidationError) -> Option<Self> {
        use crate::ChartRegionError as Region;
        use crate::ContainError as Contain;
        use crate::contact::ContactRefusal as Lane;
        use crate::validate::CensusUnsupportedCause as Cause;
        let (decision, cause) = match finding {
            ValidationError::CensusEscalated { a, b, cause } => {
                (CensusDecision::Touch { a: *a, b: *b }, *cause)
            }
            ValidationError::CensusUnsupported { cause, .. } => match cause {
                Cause::ContactLane(Lane::Escalated { diag }) => (CensusDecision::FacesTouch, *diag),
                Cause::ContactLane(Lane::NotCertifiable { .. }) => return None,
                Cause::ChartRegion(Region::Escalated(diag)) => {
                    (CensusDecision::RegionsOverlap, *diag)
                }
                Cause::ChartRegion(
                    Region::ChartDivergence { .. }
                    | Region::NonPlanarTrim { .. }
                    | Region::TrimOffFace { .. }
                    | Region::MissingCache { .. }
                    | Region::ArmUnbounded { .. }
                    | Region::KindUnbuilt { .. }
                    | Region::SeamBranch { .. }
                    | Region::LoopWinds { .. }
                    | Region::RestOfSurface { .. }
                    | Region::PeriodFold
                    | Region::CarrierTilt
                    | Region::TouchingBoundary
                    | Region::SenseInverted { .. }
                    | Region::DegenerateLoop { .. }
                    | Region::NoOutline(_)
                    | Region::ShortLoop { .. }
                    | Region::RayExhausted
                    | Region::WitnessSegmentCapExceeded { .. }
                    | Region::WitnessCellCapExceeded { .. }
                    | Region::EdgeScale
                    | Region::FaceUncovered(_)
                    | Region::PendingFace { .. }
                    | Region::Corrupt,
                ) => return None,
                Cause::Containment(Contain::Escalated {
                    decision,
                    escalation,
                    diag,
                }) => (
                    CensusDecision::Containment {
                        decision: *decision,
                        escalation: *escalation,
                    },
                    *diag,
                ),
                Cause::Containment(
                    Contain::RayExhausted(_)
                    | Contain::StaleFace(_)
                    | Contain::EmptyLoop(_)
                    | Contain::LoopUnreadable(_)
                    | Contain::Uncrossable(_)
                    | Contain::Curved(_)
                    | Contain::ArcEndClearOfCorners(_),
                )
                | Cause::CurvedEdge(_)
                | Cause::Meeting(_)
                | Cause::FaceUnboundable => return None,
            },
            _ => return None,
        };
        Some(Self { decision, cause })
    }

    /// The recourse the census ends this finding with, its family's own
    /// ([`crate::validate::census_escalation_recourse`]).
    #[must_use]
    pub fn recourse(&self) -> std::borrow::Cow<'static, str> {
        crate::validate::census_escalation_recourse(self)
    }
}

impl Deref for NotFinished {
    type Target = [ValidationError];

    /// Every finding, in the order the gate made them; never empty.
    fn deref(&self) -> &[ValidationError] {
        &self.findings
    }
}

impl PartialEq<Vec<ValidationError>> for NotFinished {
    fn eq(&self, other: &Vec<ValidationError>) -> bool {
        self.findings == *other
    }
}

impl<const N: usize> PartialEq<[ValidationError; N]> for NotFinished {
    fn eq(&self, other: &[ValidationError; N]) -> bool {
        self.findings[..] == other[..]
    }
}

impl NotFinished {
    /// Each family once, its text, then each of its findings, which ends
    /// in the family's recourse; each finding read at rest where the
    /// holder is read at a door (`at` is `Some`: a finding of the gate
    /// reported inside an operation's refusal,
    /// [`geom_brep::recourse::at_rest`]), its payload alone otherwise. A
    /// lone finding is written alone: its own sentence already says what
    /// its family's text would.
    fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> fmt::Result {
        use geom_brep::recourse::{at_rest, read_at};
        let at = at_rest(at);
        if let [only] = self.as_slice() {
            return write!(f, "{}", read_at(only, at));
        }
        for (i, (family, members)) in self.by_family().into_iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{} ({}): ", family.text(), members.len())?;
            for (j, finding) in members.into_iter().enumerate() {
                if j > 0 {
                    f.write_str(" | ")?;
                }
                write!(f, "{}", read_at(finding, at))?;
            }
        }
        Ok(())
    }
}

geom_brep::ended_by_write!(NotFinished);

impl std::error::Error for NotFinished {}

/// **The decision or check that made a finding** — the unit a
/// refusal's text and recourse are written once for
/// (`docs/DESIGN.md` `[topology.tiers]`, `[tolerance.recourse]` (i)).
///
/// A family's findings share its text ([`FindingFamily::text`]) and its
/// recourse. Where the recourse is one sentence whatever the finding
/// ([`FindingFamily::recourse`] answers it), [`ValidationError`]'s
/// display ends every member in it and no member writes it. Where the
/// family is one decision with a verdict (definite, or a margin in the
/// band), its recourse is that decision's ending, written once at the
/// decision and read off the finding's own verdict and margin, so the
/// margin rides the finding as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::EnumIter))]
pub enum FindingFamily {
    /// The body reaches past the session box (D4 ¶4), or the kernel
    /// cannot show it inside, so nothing geometric is read on it. Each
    /// member ends in its own recourse: the box's (move the geometry)
    /// where the body or its cover reaches past it, its cause's where a
    /// face has no cover.
    SessionBox,
    /// The run's tolerance forms no band, so nothing geometric is read.
    Tolerance,
    /// Tier 1: the topology's own structure (links, orbits, ownership,
    /// provenance, construction records) is broken.
    Structure,
    /// Tier 2 and the transience fence: what a construction leaves
    /// behind before it comes to rest (an empty loop, a strut, a shell
    /// in pieces, a null edge or face, a scaffold description).
    Scaffolding,
    /// A stored description disagrees with the geometry it describes,
    /// or holds numbers that describe nothing.
    Description,
    /// A certificate re-derived at rest failed, or the lane that derives
    /// it does not run at this scalar.
    Certificate,
    /// A flat face's vertices and edges stay on its plane (check 2).
    Planar,
    /// How the faces at an edge meet (check 4: the dihedral and the
    /// material wedge).
    Dihedral,
    /// Maximal edges (check 11): no vertex the join would take.
    Join,
    /// Maximal faces (check 12): no face pair the merge would glue.
    Merge,
    /// A face's sense and its region on its surface (check 6, its
    /// seam-region cover and its chart singularities).
    FaceSense,
    /// A face's loops bound one region (check 9 and one region per
    /// face).
    FaceRegion,
    /// Which side of the boundary is material (checks 7 and 10: the
    /// volume's sign, the shells' roles and winding).
    Orientation,
    /// The census of the body's contacts against its records (tier 3′).
    Census,
    /// The boundary is embedded off its records (tier 3′): no face
    /// through a wedge, no overlapping wedges, no self-crossing.
    Embedding,
    /// Instances interfere (the census's containment arm).
    Interference,
}

/// **A question a move asks again of its image** ([`FindingFamily::under_isometry`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AskedAgain {
    /// Whether the image lies in the session box.
    SessionBox,
}

impl FindingFamily {
    /// **What an isometry's image is asked again for this family**, the
    /// one place the partition is stated (`[topology.tiers]`): `None`
    /// where the family decides a fact of the shape up to isometry (a
    /// distance, an angle, a side or an incidence of the body with
    /// itself, or a fact of the run), so the image keeps the verdict; the
    /// question where it does not. Only the session box is asked again,
    /// and an edge's certification refused by the box is the box's
    /// finding ([`ValidationError::family`]).
    /// A new family states its answer here.
    const fn under_isometry(self) -> Option<AskedAgain> {
        match self {
            Self::SessionBox => Some(AskedAgain::SessionBox),
            Self::Tolerance
            | Self::Structure
            | Self::Scaffolding
            | Self::Description
            | Self::Certificate
            | Self::Planar
            | Self::Dihedral
            | Self::Join
            | Self::Merge
            | Self::FaceSense
            | Self::FaceRegion
            | Self::Orientation
            | Self::Census
            | Self::Embedding
            | Self::Interference => None,
        }
    }

    /// **Whether this family decides a fact of the shape up to
    /// isometry** ([`Self::under_isometry`]): every family but the session
    /// box does, so an isometry's image keeps the verdict, and
    /// [`FinishedBody::moved_by`] asks again every family that does not.
    #[must_use]
    pub const fn up_to_isometry(self) -> bool {
        self.under_isometry().is_none()
    }

    /// **This family's question, asked of an isometry's image**
    /// ([`Self::under_isometry`]): its findings where it finds any, and
    /// nothing asked of a family up to isometry.
    pub(crate) fn asked_again<T: geom_brep::ScalarLanes>(
        self,
        image: &Body<T>,
        band: geom_core::Band,
    ) -> Result<(), Vec<ValidationError>> {
        match self.under_isometry() {
            None => Ok(()),
            Some(AskedAgain::SessionBox) => crate::session_box::in_session_box(image, band),
        }
    }

    /// **This family's question, asked of `own` where it stands under
    /// `motion`**, the body unmoved: what [`Self::asked_again`] asks of
    /// the image, read off the image's data as the placement holds it
    /// ([`crate::session_box::in_session_box_at`]).
    pub(crate) fn asked_at<T: geom_brep::ScalarLanes>(
        self,
        own: &Body<T>,
        motion: &geom_core::RigidMotion<T>,
        band: geom_core::Band,
    ) -> Result<(), MoveError> {
        match self.under_isometry() {
            None => Ok(()),
            Some(AskedAgain::SessionBox) => {
                crate::session_box::in_session_box_at(own, motion, band)
            }
        }
    }

    /// Every family, in declaration order.
    pub const ALL: [Self; 16] = [
        Self::SessionBox,
        Self::Tolerance,
        Self::Structure,
        Self::Scaffolding,
        Self::Description,
        Self::Certificate,
        Self::Planar,
        Self::Dihedral,
        Self::Join,
        Self::Merge,
        Self::FaceSense,
        Self::FaceRegion,
        Self::Orientation,
        Self::Census,
        Self::Embedding,
        Self::Interference,
    ];

    /// The family's one text: what its findings say about the body.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::SessionBox => "the body is past the session box, or not shown inside it",
            Self::Tolerance => "the tolerance forms no band",
            Self::Structure => "the topology is broken",
            Self::Scaffolding => "construction scaffolding is left at rest",
            Self::Description => "a stored description does not describe its geometry",
            Self::Certificate => "a certificate does not hold at rest",
            Self::Planar => "a flat face leaves its plane",
            Self::Dihedral => "faces meet badly at an edge",
            Self::Join => "edges are not joined",
            Self::Merge => "faces are not merged",
            Self::FaceSense => "a face's sense or region on its surface is wrong",
            Self::FaceRegion => "a face's loops do not bound one region",
            Self::Orientation => "the material's side is wrong or unread",
            Self::Census => "a contact disagrees with its records",
            Self::Embedding => "the boundary meets itself off its records",
            Self::Interference => "instances interfere",
        }
    }

    /// The family's one recourse, where it is one sentence whatever the
    /// finding, the same at every run door and the file's at the import
    /// door, and nothing of a door's where it is read at none; `None`
    /// also where the family is one decision whose ending reads the finding's verdict and margin, or (the session box) where
    /// a member's recourse is its cause's.
    #[must_use]
    pub fn recourse(self, at: Option<geom_brep::recourse::ReadAt>) -> Option<&'static str> {
        match self {
            Self::Tolerance => Some(crate::validate::TOLERANCE),
            Self::Structure | Self::Scaffolding | Self::Description => {
                // reads-at: at_rest — a finding is about a body at rest
                geom_brep::recourse::at_rest(at).map(geom_brep::recourse::defect_ending)
            }
            Self::SessionBox
            | Self::Certificate
            | Self::Planar
            | Self::Dihedral
            | Self::Join
            | Self::Merge
            | Self::FaceSense
            | Self::FaceRegion
            | Self::Orientation
            | Self::Census
            | Self::Embedding
            | Self::Interference => None,
        }
    }
}

impl ValidationError {
    /// **The family this finding belongs to** — the one place each
    /// finding's family is stated.
    #[must_use]
    pub const fn family(&self) -> FindingFamily {
        use FindingFamily as F;
        match self {
            // An edge's certification refused by the session box is the
            // box's finding, read at its first door: whether the edge
            // stands in the box is no fact of the shape up to isometry.
            Self::OutsideSessionBox { .. }
            | Self::PastRoundingReach { .. }
            | Self::SessionBoxUnshown { .. }
            | Self::SessionBoxUncovered { .. }
            | Self::EdgeCertification {
                error:
                    geom_brep::CertifyError::OutsideSessionBox { .. }
                    | geom_brep::CertifyError::PastRoundingReach { .. }
                    | geom_brep::CertifyError::SessionBoxUnshown { .. }
                    | geom_brep::CertifyError::SessionBoxUncovered { .. },
                ..
            } => F::SessionBox,
            Self::Band { .. } => F::Tolerance,
            Self::DanglingTopology { .. }
            | Self::DanglingGeometry { .. }
            | Self::NextPrevMismatch { .. }
            | Self::LoopCycleOverrun { .. }
            | Self::ParentLoopMismatch { .. }
            | Self::UnreachableHalfEdge { .. }
            | Self::EdgeHalvesIdentical { .. }
            | Self::EdgeSlotBackpointerMismatch { .. }
            | Self::HalfEdgeUnclaimed { .. }
            | Self::HalfEdgeMultiplyClaimed { .. }
            | Self::EdgeNotAntiparallel { .. }
            | Self::EmanatingStartMismatch { .. }
            | Self::EmptyLoopVertexWithEmanating { .. }
            | Self::LoneVertexWithIncidence { .. }
            | Self::VertexOrbitOverrun { .. }
            | Self::OrbitForeignMember { .. }
            | Self::SplitVertexOrbit { .. }
            | Self::OuterListedAsRing { .. }
            | Self::BackPointerMismatch { .. }
            | Self::OrphanEntity { .. }
            | Self::MultiplyOwned { .. }
            | Self::OrphanGeometry { .. }
            | Self::Unmovable { .. }
            | Self::SolidWithoutShells { .. }
            | Self::ShellWithoutFaces { .. }
            | Self::EdgeAcrossShells { .. }
            | Self::MissingProvenance { .. }
            | Self::LeakedProvenance { .. }
            | Self::NoCarrierShared { .. }
            | Self::LeakedNullFaceRecord { .. }
            | Self::StaleNullFaceLoop { .. }
            | Self::StaleNullFaceOwnership { .. } => F::Structure,
            Self::ScaffoldingEmptyLoop { .. }
            | Self::ScaffoldingStrutVertex { .. }
            | Self::ShellDisconnected { .. }
            | Self::NoCarrierAtRest { .. }
            | Self::NullFaceAtRest { .. }
            | Self::ScaffoldAtRest { .. } => F::Scaffolding,
            Self::DanglingDescription { .. }
            | Self::UncertifiableSurface { .. }
            | Self::PoisonedSurfaceDescription { .. }
            | Self::PoisonedSurfaceDatum { .. }
            | Self::PoisonedCurveDatum { .. }
            | Self::CreasedSurface { .. }
            | Self::CreasedCurve { .. }
            | Self::DescriptionNotAdjacent { .. }
            | Self::TransverseNotIntrinsic { .. }
            | Self::TangentNotIntrinsic { .. } => F::Description,
            Self::ApproxCertification { .. }
            | Self::ScrewCertification { .. }
            | Self::ApproxLaneUnsupported { .. }
            | Self::EdgeCertification { .. }
            | Self::Pcurve { .. }
            | Self::VolumeUncomputable { .. } => F::Certificate,
            Self::PlanarFaceResidual { .. }
            | Self::PlanarFaceEscalated { .. }
            | Self::PlanarBoundaryResidual { .. }
            | Self::PlanarBoundaryEscalated { .. } => F::Planar,
            Self::SliverDihedral { .. }
            | Self::MixedDihedral { .. }
            | Self::NoDihedralArm { .. }
            | Self::LaminaWedge { .. }
            | Self::TiedVertexUnread { .. }
            | Self::EdgeAlongFaceUnread { .. } => F::Dihedral,
            Self::JoinableVertexAtRest { .. } | Self::JoinUndecidedAtRest { .. } => F::Join,
            Self::MergeableFacesAtRest { .. } | Self::MergeUndecidedAtRest { .. } => F::Merge,
            Self::LoopRoleInverted { .. }
            | Self::LoopTurnUndecided { .. }
            | Self::LoopTurnUncertified { .. }
            | Self::LoopEnclosesNothing { .. }
            | Self::CurvedSenseInverted { .. }
            | Self::CurvedSideUnread { .. }
            | Self::SeamRegionOvercovered { .. }
            | Self::SeamRegionCoverUnresolved { .. }
            | Self::TorusFaceOutsideItsLoops { .. }
            | Self::ChartSingularityNotAVertex { .. }
            | Self::SheetApexReached { .. }
            | Self::ChartSingularityUndecided { .. }
            | Self::WrapTipOffChartSingularity { .. }
            | Self::WrapTipWithoutChartSingularity { .. }
            | Self::WrapTipUndecided { .. } => F::FaceSense,
            Self::RingMeetsOuter { .. }
            | Self::RingContactEscalated { .. }
            | Self::RingContactUnread { .. }
            | Self::RingOutsideOuter { .. }
            | Self::RingNestingUndecided { .. }
            | Self::CycleOffFaceSide { .. }
            | Self::CycleSideUndecided { .. }
            | Self::FaceRegionUnbuilt { .. }
            | Self::RingWoundWithFace { .. }
            | Self::LoopsNotShownApart { .. }
            | Self::LoopPlaceUnread { .. }
            | Self::EssentialCyclesUnpaired { .. }
            | Self::RingMeetsRing { .. }
            | Self::RingPairContactEscalated { .. }
            | Self::RingPairContactUnread { .. }
            | Self::RingInsideRing { .. }
            | Self::RingPairNestingUndecided { .. }
            | Self::PinchCornerCrossed { .. }
            | Self::PinchCornerEscalated { .. }
            | Self::LoopCrossesItself { .. }
            | Self::LoopSelfMeetingUndecided { .. } => F::FaceRegion,
            Self::NegativeVolume { .. }
            | Self::SliverInsideOut { .. }
            | Self::VolumeSignUnresolved { .. }
            | Self::OrientationUndecided { .. }
            | Self::ShellWinding { .. }
            | Self::SolidOuterShells { .. }
            | Self::ShellRoleUndecided { .. } => F::Orientation,
            Self::UnrecordedContact { .. }
            | Self::StaleContactDeclaration { .. }
            | Self::ContactContradicted { .. }
            | Self::CensusEscalated { .. }
            | Self::CensusUnsupported { .. }
            | Self::CensusLaneUnsupported { .. }
            | Self::CensusUndecidable { .. }
            | Self::ArcEndOffCorner { .. }
            | Self::CuspEdgesMissing { .. }
            | Self::MaterialOnBothSides { .. } => F::Census,
            Self::FaceThroughEdgeWedge { .. }
            | Self::FaceThroughEdgeWedgeUndecided { .. }
            | Self::CoincidentWedgesOverlap { .. }
            | Self::CoincidentWedgesOverlapUndecided { .. }
            | Self::BoundaryCrossesItself { .. }
            | Self::BoundaryCrossesItselfUndecided { .. }
            | Self::BoundaryMeetsItself { .. }
            | Self::EmbeddingUncertified { .. }
            | Self::SelfContactUnread { .. } => F::Embedding,
            Self::InstanceInterference { .. }
            | Self::SameSideInterference { .. }
            | Self::TouchInterference { .. } => F::Interference,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FindingFamily;

    /// **A mirror's own refusals read as findings too**: each is a value
    /// a caller can hold, so [`MoveError::under_a_motion`] answers it
    /// typed, though no motion makes one.
    #[test]
    fn a_mirrors_refusals_are_unmovable_findings() {
        use crate::TransformError as E;
        let edge = crate::EdgeKey::default();
        let refusal = geom_brep::PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Sphere,
        };
        for refused in [E::Unplaced { edge, refusal }, E::PlacedOffItsRow { edge }] {
            let what = format!("{refused:?}");
            let findings = super::MoveError::Map(refused).under_a_motion();
            assert!(
                matches!(
                    findings.as_slice(),
                    [crate::ValidationError::Unmovable { .. }]
                ),
                "{what}: {findings:?}"
            );
        }
    }

    /// **A gate asked for inside its own run ends, and each asker holds
    /// what one alone holds**, its answer, its log and its symbolic
    /// record. A run can map over a rayon pool, whose waiting thread can be
    /// handed another reader of the same gate; here the run asks for it
    /// outright. Red where a reader waits for a run that is under way: it
    /// never ends.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_gate_asked_for_inside_its_own_run_ends_with_one_answer() {
        use super::{AtRestPolicy, GateReader, Replay};
        use geom_core::sym::{MintScope, NodeRecord};
        use geom_core::{Interval, Sym, SymBudget, Tol};

        /// What an asker was told, its log, and its symbolic record.
        type Held = (
            String,
            geom_core::k_stats::Recorded,
            std::sync::Arc<NodeRecord>,
        );

        /// `reader` asks `leaf`'s gate, whose run, if it makes one, first
        /// calls `inside`. The asker is a node of its own.
        fn asked<T: AtRestPolicy>(
            leaf: &Replay<T>,
            reader: GateReader,
            inside: impl FnOnce(),
        ) -> Held {
            let scope = geom_core::k_stats::Bracket::open();
            let (told, record) = MintScope::owed().kept(|| {
                let outcome = leaf.gate(reader, |graft| {
                    inside();
                    T::finish_assembled(graft, Tol::witness())
                });
                let census = outcome.unwrap().as_ref().unwrap();
                format!("{:?} {:?} {:?}", census.body, census.rows, census.findings)
            });
            (told, scope.finish(), record)
        }

        fn row<T: geom_core::Decide + AtRestPolicy>() {
            use GateReader::{Census, Taker};
            let tol = Tol::witness();
            let leaf = || {
                let mut graft = crate::Assembled::<T>::new();
                for x in [0.0, 3.0] {
                    let at = crate::test_support_fixtures::brick::<T>(
                        (x, x + 1.0),
                        (0.0, 1.0),
                        (0.0, 1.0),
                        tol,
                    );
                    let leaf = T::leaf(crate::Built::of(at), tol).unwrap();
                    graft.graft_leaf(&leaf, None, tol).unwrap();
                }
                let (graft, refused) = graft.completed(tol).unwrap();
                assert!(refused.is_empty());
                Replay::of_assembled(graft.into_assembled()).unwrap()
            };
            let alone = |reader| asked(&leaf(), reader, || {});
            assert!(!alone(Taker).1.verdicts.is_empty(), "a taker logs the gate");
            assert!(alone(Census).1.verdicts.is_empty(), "and a census does not");
            for outer in [Taker, Census] {
                for inner in [Taker, Census] {
                    let leaf = leaf();
                    let mut within = None;
                    let around = asked(&leaf, outer, || {
                        within = Some(asked(&leaf, inner, || {}));
                    });
                    let what = format!("{inner:?} inside {outer:?}");
                    assert!(around == alone(outer), "{what}: the outer asker's");
                    assert!(within == Some(alone(inner)), "{what}: the inner asker's");
                    let after = asked(&leaf, Taker, || unreachable!("it is kept"));
                    assert!(after == alone(Taker), "{what}: a later taker's");
                }
            }
        }
        row::<Interval>();
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 8,
        };
        let ((), _) = geom_core::sym::with_session(budget, row::<Sym<Interval>>);
    }

    /// **A refusal is the census's escalation only where every finding
    /// is a reading in band with a margin, and it carries the first,
    /// ending in its family's own recourse.** One row per arm of
    /// [`super::CensusEscalation::of`]: each finding maps to its decision
    /// with its typed reason and cause, and the escalation's recourse is
    /// the one the finding itself renders. Red where an arm is dropped
    /// (the finding folds to a fault), where a decision loses its
    /// reason, where the reading takes an escalation over a fault beside
    /// it, or where a recourse is spelled apart from its family's.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_refusal_is_an_escalation_only_where_every_finding_reads_in_band() {
        use super::{CensusDecision, CensusEscalation, NotFinished};
        use crate::validate::{CensusSubject, CensusUnsupportedCause as Cause, ValidationError};
        use geom_core::test_support::StandIn;
        let cause = |predicate| geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(3e-9),
            band: geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            predicate,
            terminal_sliver: false,
        };
        let unsupported = |cause| ValidationError::CensusUnsupported {
            subject: CensusSubject::FacePair(Default::default(), Default::default()),
            cause,
        };
        let null = crate::EntityId::Face(Default::default());
        // A loop boundary's straddle, as the walk raises it.
        let (placed, straddle) = crate::contain::CONTAINMENT_RAISED[2];
        let rows = [
            (
                ValidationError::CensusEscalated {
                    a: null,
                    b: null,
                    cause: cause(geom_brep::PlaneEqRead::Offset.erased()),
                },
                CensusDecision::Touch { a: null, b: null },
                geom_brep::PlaneEqRead::Offset.erased(),
            ),
            (
                unsupported(Cause::ContactLane(
                    crate::contact::ContactRefusal::Escalated {
                        diag: cause(StandIn::Reading.erased()),
                    },
                )),
                CensusDecision::FacesTouch,
                StandIn::Reading.erased(),
            ),
            (
                unsupported(Cause::ChartRegion(crate::ChartRegionError::Escalated(
                    cause(StandIn::Another.erased()),
                ))),
                CensusDecision::RegionsOverlap,
                StandIn::Another.erased(),
            ),
            (
                unsupported(Cause::Containment(crate::ContainError::Escalated {
                    decision: placed,
                    escalation: straddle,
                    diag: cause(StandIn::Reading.erased()),
                })),
                CensusDecision::Containment {
                    decision: placed,
                    escalation: straddle,
                },
                StandIn::Reading.erased(),
            ),
        ];
        let read =
            |findings: Vec<ValidationError>| NotFinished::for_tests(findings).census_escalation();
        for &(ref finding, ref decision, predicate) in &rows {
            let got = read(vec![finding.clone()]);
            assert_eq!(
                got,
                Some(CensusEscalation {
                    decision: *decision,
                    cause: cause(predicate),
                }),
                "{predicate}: its decision, reason and cause"
            );
            let recourse = got.unwrap().recourse();
            let own = finding.render(geom_brep::recourse::Reading::AtRest);
            assert!(
                own.ends_with(recourse.as_ref()) && recourse.starts_with("Recourse"),
                "{predicate}: the finding's own recourse {recourse:?}, in {own:?}"
            );
            assert!(
                own.contains(decision.subject()),
                "{predicate}: the finding's own subject {:?}, in {own:?}",
                decision.subject()
            );
        }
        let (touch, faces) = (rows[0].0.clone(), rows[1].0.clone());
        let fault = ValidationError::NegativeVolume {
            solid: Default::default(),
        };
        assert_eq!(
            read(vec![faces, touch.clone()]).map(|e| e.decision),
            Some(CensusDecision::FacesTouch),
            "every finding in band: the first"
        );
        assert_eq!(
            read(vec![touch.clone(), fault.clone()]),
            None,
            "a fault behind it"
        );
        assert_eq!(read(vec![fault, touch]), None, "a fault ahead of it");
        let unread = unsupported(Cause::ChartRegion(crate::ChartRegionError::RayExhausted));
        assert_eq!(
            read(vec![unread]),
            None,
            "an in-band reading with no margin"
        );
    }

    /// **`ALL` names every family once, in declaration order**: the
    /// move asks each family of `ALL` ([`super::asked_after_isometry`]), so
    /// a family missing from it would never be asked again.
    #[test]
    fn all_names_every_family_once_in_declaration_order() {
        let declared: Vec<FindingFamily> =
            <FindingFamily as strum::IntoEnumIterator>::iter().collect();
        assert_eq!(FindingFamily::ALL.to_vec(), declared);
    }

    /// **An edge's certification the session box refused is the box's
    /// finding**: every sampled `EdgeCertification` whose error is one
    /// of the box's three (past it, not shown inside, no cover) is in
    /// family `SessionBox`, so a move asks it again, and every other is
    /// in family `Certificate`, a fact of the shape up to isometry.
    /// *Breaks if* a boxed certification falls back to `Certificate`, so
    /// a body moved past the box keeps an edge's stale verdict.
    #[test]
    fn a_boxed_edge_certification_is_the_boxs_finding() {
        use geom_brep::CertifyError as C;
        let mut boxed = 0;
        for (label, finding) in crate::test_support_samples::validation_error_samples() {
            let crate::ValidationError::EdgeCertification { error, .. } = &finding else {
                continue;
            };
            let is_boxed = matches!(
                error,
                C::OutsideSessionBox { .. }
                    | C::PastRoundingReach { .. }
                    | C::SessionBoxUnshown { .. }
                    | C::SessionBoxUncovered { .. }
            );
            boxed += usize::from(is_boxed);
            let want = if is_boxed {
                FindingFamily::SessionBox
            } else {
                FindingFamily::Certificate
            };
            assert_eq!(finding.family(), want, "{label}");
            assert_eq!(finding.family().up_to_isometry(), !is_boxed, "{label}");
        }
        assert_eq!(boxed, 6, "the samples hold each box refusal and cause");
    }

    /// **Only the session box is asked again of a moved body**.
    #[test]
    fn only_the_session_box_is_asked_again() {
        let asked: Vec<FindingFamily> = FindingFamily::ALL
            .into_iter()
            .filter(|family| !family.up_to_isometry())
            .collect();
        assert_eq!(asked, [FindingFamily::SessionBox]);
    }

    /// The `fn finish` / `fn leaf` items written inside an
    /// `impl … AtRestPolicy for …` in `code` (a `code_only` view), each
    /// as the impl's self type and the item's name; and how many such
    /// impls `code` holds.
    fn overrides(code: &str) -> (Vec<(String, &'static str)>, usize) {
        use test_utils::source::{balanced_end, impl_head, word_at};
        let mut found = Vec::new();
        let mut impls = 0;
        for (at, _) in code.match_indices("impl") {
            if !word_at(code, at, "impl") {
                continue;
            }
            let Some(open) = code[at..].find('{').map(|o| at + o) else {
                continue;
            };
            let Some(head) = impl_head(code, at, open) else {
                continue;
            };
            let names_the_trait = head
                .trait_path
                .as_deref()
                .is_some_and(|t| t.rsplit("::").next() == Some("AtRestPolicy"));
            if !names_the_trait {
                continue;
            }
            impls += 1;
            let end = balanced_end(code, open).unwrap_or(code.len());
            let body = &code[open..end];
            for name in ["finish", "leaf", "finish_assembled", "leaf_assembled"] {
                let spelled = body.match_indices("fn").any(|(f, _)| {
                    word_at(body, f, "fn") && {
                        let rest = body[f + 2..].trim_start();
                        rest.starts_with(name)
                            && rest[name.len()..]
                                .chars()
                                .next()
                                .is_none_or(|c| !c.is_alphanumeric() && c != '_')
                    }
                });
                if spelled {
                    found.push((head.self_type.clone(), name));
                }
            }
        }
        (found, impls)
    }

    /// **No scalar overrides the completing finish**: `AtRestPolicy::finish`
    /// and `::leaf` are provided methods that complete the body and then
    /// ask the required `finish_completed` / `leaf_completed`, and only
    /// completion constructs their `Completed` argument — but a provided
    /// method is overridable, so an impl that wrote its own `fn finish`
    /// would hand its verdict an uncompleted body. This row refuses one,
    /// in every crate's `src/` (the trait is public).
    #[test]
    #[allow(clippy::expect_used)] // a guard's failure mechanism
    fn no_at_rest_policy_impl_writes_its_own_finish_or_leaf() {
        let root = test_utils::source::repo_root(env!("CARGO_MANIFEST_DIR")).join("crates");
        let mut found = Vec::new();
        let mut impls = 0;
        for krate in std::fs::read_dir(&root).expect("the crates directory") {
            let src = krate.expect("a crate entry").path().join("src");
            if !src.is_dir() {
                continue;
            }
            for file in test_utils::source::rust_sources(&src) {
                let text = std::fs::read_to_string(&file).expect("a readable source file");
                let code = test_utils::source::code_only(&text);
                let (here, n) = overrides(&code);
                impls += n;
                found.extend(
                    here.into_iter()
                        .map(|(ty, name)| format!("{file:?}: {ty}::{name}")),
                );
            }
        }
        // f64, Probe, Interval, Sym and Dual: a walk that finds fewer
        // read the wrong tree.
        assert!(impls >= 5, "found {impls} impl(s) of AtRestPolicy");
        assert!(
            found.is_empty(),
            "an impl overrides the completing finish: {found:?}"
        );
    }

    /// The row's reader goes red on an override and stays green on the
    /// `_completed` pair and on another trait's `finish`.
    #[test]
    fn the_override_reader_reads_an_override() {
        let code = test_utils::source::code_only(
            "impl AtRestPolicy for f64 { fn finish_completed() {} fn leaf (b: B) {} }\n\
             impl crate::props::AtRestPolicy for Probe { fn finish<'a>() {} }\n\
             impl Other for f64 { fn finish() {} }",
        );
        let (found, impls) = overrides(&code);
        assert_eq!(impls, 2);
        assert_eq!(
            found,
            [("f64".to_string(), "leaf"), ("Probe".to_string(), "finish")]
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)] // a row's failure mechanism
pub(crate) mod standing_tests {
    use crate::entity::{EdgeKey, FaceKey, VertexKey};
    use crate::{NotFinished, TieRefused, ValidationError};
    use geom_core::ladder::{Aborts, Refusal};
    use geom_core::{Band, Indeterminate, MarginDiag};

    /// An in-band tie whose parting reads `margin`.
    fn tie_at(margin: f64) -> ValidationError {
        ValidationError::TiedVertexUnread {
            vertex: VertexKey::default(),
            edges: [EdgeKey::default(), EdgeKey::default()],
            cause: TieRefused::InBand(Indeterminate {
                margin: MarginDiag::value(margin),
                band: Band::new(1e-9, 1e-8).expect("a well-formed band"),
                predicate: crate::tied_vertex::TiedVertexRead::Parting.erased(),
                terminal_sliver: false,
            }),
        }
    }

    pub(crate) fn in_band() -> ValidationError {
        tie_at(1.8e-9)
    }

    /// In band with no margin to size a tolerance by.
    fn unsized_in_band() -> ValidationError {
        ValidationError::SeamRegionCoverUnresolved {
            face: FaceKey::default(),
        }
    }

    pub(crate) fn narrow_zero() -> ValidationError {
        ValidationError::TiedVertexUnread {
            vertex: VertexKey::default(),
            edges: [EdgeKey::default(), EdgeKey::default()],
            cause: TieRefused::Narrow(crate::TieGap::Zero),
        }
    }

    pub(crate) fn definite() -> ValidationError {
        ValidationError::MergeableFacesAtRest {
            edge: EdgeKey::default(),
            faces: [FaceKey::default(), FaceKey::default()],
        }
    }

    /// The standing a gate refusal over `findings` stands as.
    fn standing(findings: Vec<ValidationError>) -> Result<Refusal, Aborts> {
        NotFinished::new(findings).refusal()
    }

    /// `findings`' standing, asserted alike in either order.
    fn alike_either_way(a: ValidationError, b: ValidationError) -> Result<Refusal, Aborts> {
        let ab = standing(vec![a.clone(), b.clone()]);
        assert_eq!(ab, standing(vec![b, a]), "the order of the findings");
        ab
    }

    /// **A refusal in band refuses typed, by its binding margin**: two
    /// ties in band at different margins, in either order, offer the
    /// tolerance that decides both, the smaller margin's.
    #[test]
    fn a_gate_refusal_in_band_refuses_typed() {
        let Ok(Refusal::Margin(cause)) = alike_either_way(tie_at(1.8e-9), tie_at(1.1e-9)) else {
            panic!("in band: {:?}", standing(vec![in_band()]));
        };
        assert_eq!(
            cause.margin,
            MarginDiag::value(1.1e-9),
            "the binding margin, the smaller"
        );
    }

    /// **A margin beside a finding in band with no margin refuses in band,
    /// with no tolerance offered**, in either order: no tightening is
    /// shown to clear the one with no margin.
    #[test]
    fn a_margin_beside_an_unsized_finding_in_band_offers_no_tolerance() {
        assert_eq!(
            alike_either_way(in_band(), unsized_in_band()),
            Ok(Refusal::InBand)
        );
    }

    /// **A margin beside a finding at the kernel's limit refuses in band,
    /// with no tolerance offered**, in either order: tightening does not
    /// settle the limit, and its last resort, loosening, widens the band
    /// the margin sits in. Alone, the limit stands unsettled. Red where the
    /// margin's tolerance is offered over the finding it cannot clear.
    #[test]
    fn a_margin_beside_a_finding_at_the_kernels_limit_offers_no_tolerance() {
        let (name, unsettled) = crate::test_support_samples::validation_error_samples()
            .into_iter()
            .find(|(_, f)| f.refusal() == Ok(Refusal::Unsettled))
            .expect("a sample at the kernel's limit");
        assert_eq!(
            standing(vec![unsettled.clone()]),
            Ok(Refusal::Unsettled),
            "{name} alone"
        );
        assert_eq!(
            alike_either_way(in_band(), unsettled),
            Ok(Refusal::InBand),
            "{name} beside a margin"
        );
    }

    /// **A tie whose two sides stay within the zero of each other
    /// refuses unbuilt**: no act reads a lune narrower than the zero.
    #[test]
    fn a_gate_refusal_zero_unbuilt_refuses_unbuilt() {
        assert_eq!(
            standing(vec![narrow_zero()]),
            Ok(Refusal::Limit),
            "Zero-unbuilt"
        );
        assert_eq!(
            alike_either_way(in_band(), narrow_zero()),
            Ok(Refusal::Limit),
            "an unbuilt finding ranks before one in band, as a ladder ranks a limit"
        );
    }

    /// **A definite finding beside in-band ones still aborts**, whichever
    /// order the gate made them in: the row a rule that takes any typed
    /// finding as the refusal's standing gets wrong.
    #[test]
    fn a_definite_finding_beside_in_band_ones_aborts() {
        assert_eq!(alike_either_way(in_band(), definite()), Err(Aborts));
        for findings in [
            vec![narrow_zero(), in_band(), definite()],
            vec![definite(), unsized_in_band(), narrow_zero()],
        ] {
            assert_eq!(standing(findings.clone()), Err(Aborts), "{findings:?}");
        }
        assert_eq!(standing(vec![definite()]), Err(Aborts), "definite alone");
    }

    /// **What a finding's words at rest end in**, the class its standing
    /// must agree with ([`a_finding_stands_as_its_ending_reads`]).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Ends {
        /// A kernel's or a file's defect: the finding aborts.
        Defect,
        /// No way through yet (row 2): typed.
        NotYet,
        /// The last resort a precision limit offers, or a narrower box:
        /// typed.
        KernelLimit,
        /// A tolerance its margin sizes: typed.
        Sized,
        /// A lever on the geometry alone: typed, unless the finding is
        /// listed in [`DEFINITE_WITH_A_LEVER`] or [`NOT_SPLIT`].
        Lever,
    }

    fn ends(words: &str) -> Option<Ends> {
        if words.contains(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
            || words.contains(geom_core::KERNEL_DEFECT_ENDING)
        {
            Some(Ends::Defect)
        } else if words.contains(geom_core::NOT_YET_ENDING) {
            Some(Ends::NotYet)
        } else if words.contains(geom_core::KERNEL_LIMIT_RECOURSE)
            || words.contains(geom_brep::recourse::BOX_SCALAR_RECOURSE)
        {
            Some(Ends::KernelLimit)
        } else if words.contains("tighten the tolerance below") {
            Some(Ends::Sized)
        } else if words.contains("Recourse:") {
            Some(Ends::Lever)
        } else {
            None
        }
    }

    /// **Definite findings whose words name a lever by design**: invalid
    /// input the caller's move cures (row 1(a)), which aborts, by a
    /// segment of the sample's name, each with why.
    const DEFINITE_WITH_A_LEVER: &[(&str, &str)] = &[
        ("Band", "a band the run's tolerance cannot form"),
        ("OutsideSessionBox", "a body past the session box"),
        (
            "PendingFace",
            "a face pending its description, scaffolding no finished body holds",
        ),
        ("PendingSurface", "a face pending its description"),
        (
            "VolumeUncomputable/BaseUncopied/RowOnPendingFace",
            "a dual's copy refused on a face pending its description",
        ),
        ("PendingChart", "a face pending its description"),
        (
            "SessionBoxUncovered(not described)",
            "a face pending its description",
        ),
        ("RingMeetsOuter", "a hole decided touching its outline"),
        ("RingMeetsRing", "two holes decided touching"),
        ("RingOutsideOuter", "a hole decided outside its outline"),
        ("RingInsideRing", "a hole decided inside another hole"),
        ("CycleOffFaceSide", "a loop decided off its face's region"),
        (
            "UnrecordedContact",
            "a contact decided where no record holds one",
        ),
        ("StaleContactDeclaration", "a record no contact witnesses"),
        ("InstanceInterference", "two instances decided overlapping"),
        ("SameSideInterference", "two instances decided overlapping"),
        ("TouchInterference", "two instances decided overlapping"),
        ("LaminaWedge", "two faces decided flat against each other"),
        ("SliverInsideOut", "a solid decided inside-out"),
        ("InsideOut", "a solid decided inside-out"),
        ("SingularTurn", "a corner decided on a pole"),
        (
            "TangentOrientationFlips",
            "an edge described as one tangency that is not one",
        ),
        (
            "ContactTurns",
            "an edge described as one contact whose faces turn along it",
        ),
        (
            "ContactContrary",
            "an edge described as the class its faces are decided not to meet in",
        ),
        ("WrongLane", "a door handed a pair its lane does not take"),
        (
            "FittedGradeAtClosedFormDoor",
            "an image handed to the wrong door",
        ),
        (
            "ResolutionFinerThanEps",
            "a measurement asked finer than the tolerance",
        ),
        ("Budget", "a measurement given less than one reading"),
        ("EmptyContains", "a measurement asked of an empty range"),
        (
            "NegativeTolerance",
            "a claim on a volume given a negative tolerance",
        ),
        (
            "CarrierTilt",
            "a declaration whose carriers are decided apart",
        ),
    ];

    /// **Payloads that mix classes, not split yet**: they abort until a
    /// field says which class they are
    /// (`work/embedcorner/findings-that-abort-though-not-definite.md`).
    const NOT_SPLIT: &[(&str, &str)] = &[
        (
            "CensusUndecidable",
            "may-overlap carries its cause in its words alone",
        ),
        (
            "ShortLoop",
            "a collapsed loop beside a sphere's lune from pole to pole, a reading not built",
        ),
        (
            "MergeUndecidedAtRest/Pcurve",
            "the merge's row completion, worded as the merge's, over a mint refusal of any class",
        ),
        (
            "MergeUndecidedAtRest/KeptBoundaryMixed",
            "stations mixed past first order, or none read",
        ),
    ];

    /// **Row-2 lanes whose words name a workaround lever**: the kernel
    /// has not built the lane (row 2, "not yet"), and the words add what
    /// the caller can do meanwhile by changing the model. Row 2 holds:
    /// the lever avoids the lane, it does not make the kernel read it.
    const ROW_TWO_WITH_A_LEVER: &[(&str, &str)] = &[
        (
            "ApproxLaneUnsupported",
            "no offset-fit door at the interval scalar; check at f64",
        ),
        (
            "CensusLaneUnsupported",
            "a census lane not run here; the words name the model change",
        ),
        (
            "SessionBoxUnshown",
            "a cover the session box cannot show; the geometry moves inward",
        ),
        (
            "PastRoundingReach",
            "a stored extent past what the kernel reads at ε; the geometry moves inward",
        ),
        (
            "SheetApexReached",
            "no lane reads a spindle face's side at an apex; end the face there",
        ),
        (
            "TorusFaceOutsideItsLoops",
            "no gate shows yet that such a face stays clear; a wrong sense is reversed",
        ),
        (
            "ChordScale",
            "a chord past the reading's scale; shorter edges avoid it",
        ),
        (
            "WallCostly",
            "a spline face whose measure takes too long; a lower degree avoids it",
        ),
        (
            "CensusUnsupported/ChartRegion/ArmUnbounded",
            "an unbounded arm the chart reads no region over",
        ),
        (
            "CensusUnsupported/ChartRegion/EdgeScale",
            "an edge past the chart's scale",
        ),
        (
            "CensusUnsupported/ChartRegion/SeamBranch",
            "a seam branch the chart region does not read",
        ),
        (
            "WitnessCellCapExceeded",
            "the witness's cell cap; simpler boundaries avoid it",
        ),
        (
            "WitnessSegmentCapExceeded",
            "the witness's segment cap; simpler boundaries avoid it",
        ),
        (
            "ChartSingularityUndecided/SplineSide",
            "a spline's side at a chart singularity, not read yet",
        ),
        (
            "Pcurve/Certify/FittedLaneUnsupported",
            "a fitted pcurve lane not built; a closed form avoids it",
        ),
        (
            "ShellRoleUndecided/Props",
            "a curved face's volume the kernel cannot measure yet; the cut moves",
        ),
        (
            "TiedVertexUnread/CurveAlike",
            "two sides that curve alike: no act reads them as one yet",
        ),
        (
            "EdgeAlongFaceUnread/Flat",
            "an edge that curves with the face it leaves along: no act reads past second order yet",
        ),
        (
            "EdgeAlongFaceUnread/NeverClear",
            "an edge that never clears the face it leaves along: no act reads a gap that narrow yet",
        ),
        (
            "TiedVertexUnread/Narrow(Zero)",
            "two sides within the zero of each other: no act reads a lune that narrow yet",
        ),
        (
            "LoopSelfMeetingUndecided/Tied/CurveAlike",
            "two parts of a boundary that curve alike, as the tie's",
        ),
        (
            "LoopSelfMeetingUndecided/Tied/Narrow(Zero)",
            "two parts within the zero of each other, as the tie's",
        ),
        (
            "LoopSelfMeetingUndecided/Unsided",
            "a part no direction is read out of yet; parted, nothing asks",
        ),
        (
            "LoopSelfMeetingUndecided/NoParts",
            "an edge not read as parts that run on; straightened, nothing asks",
        ),
    ];

    /// Whether `pattern` names the sample `name`: one of its `/`
    /// segments, or, where it holds a `/` itself, the name's start.
    fn names(name: &str, pattern: &str) -> bool {
        if pattern.contains('/') {
            name.starts_with(pattern)
        } else {
            name.split('/').any(|segment| segment == pattern)
        }
    }

    /// **An enclosure straddling the band's edge stands as the ladder
    /// keeps it**: such a margin is no reading wholly in band
    /// ([`geom_core::ladder::in_band`], a reader's test for whether a
    /// tighter band alone may decide it, which a straddle's lower end
    /// keeps from saying), yet a ladder keeps it in band, row 1
    /// ([`geom_core::ladder::Kept::of`]): it is not poisoned, and a
    /// smaller tolerance or a move reaches it. A tie read so stands
    /// typed; the containment door's margin and straddle read so are
    /// samples of [`a_finding_stands_as_its_ending_reads`]
    /// (`test_support_samples`' `contain_errors`, `edge`). Red where the
    /// tie reads the straddle as a fault.
    #[test]
    fn an_enclosure_straddling_the_band_edge_stands_as_the_ladder_keeps_it() {
        use geom_core::ladder::Kept;
        let band = Band::new(1e-9, 1e-8).expect("a well-formed band");
        let straddle = Indeterminate {
            margin: MarginDiag::enclosure(5e-9, 2e-8),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        assert!(!geom_core::ladder::in_band(&straddle));
        assert!(matches!(Kept::of(straddle), Kept::InBand(_)));
        let tie = ValidationError::TiedVertexUnread {
            vertex: VertexKey::default(),
            edges: [EdgeKey::default(), EdgeKey::default()],
            cause: TieRefused::InBand(straddle),
        };
        assert!(
            matches!(tie.refusal(), Ok(Refusal::Margin(m)) if m.margin == straddle.margin),
            "a tie"
        );
    }

    /// **The class of ending a standing offers**: an abort a defect, and
    /// a typed standing the ending its own recourse names
    /// ([`Refusal::recourse`]): a margin a sized tolerance, in band a
    /// move, unsettled the last resort, a limit "not yet", a cap reached
    /// a lever.
    fn standing_ends(standing: Result<Refusal, Aborts>) -> Ends {
        use geom_core::ladder::Ending;
        match standing {
            Err(Aborts) => Ends::Defect,
            Ok(refusal) => match refusal.recourse() {
                Ending::Sized(_) => Ends::Sized,
                Ending::Move | Ending::MoreWork(_) => Ends::Lever,
                Ending::KernelLimit => Ends::KernelLimit,
                Ending::NotYet => Ends::NotYet,
            },
        }
    }

    /// Whether a finding standing `standing` agrees with the class its
    /// words end in, `ending` ([`ends`]): exactly the class its standing
    /// offers ([`standing_ends`]), so a finding in band cannot stand "not
    /// yet", nor a row-2 one offer a tolerance. Words that end in no
    /// recognised class say nothing either way.
    fn ending_agrees(ending: Option<Ends>, standing: Result<Refusal, Aborts>) -> bool {
        ending.is_none_or(|ending| ending == standing_ends(standing))
    }

    /// **Where `finding`'s standing and its words at rest part**, for a
    /// row over samples an engine builds, whose names this module may not
    /// spell (`scripts/gates/engine-leaves.sh`): its words and standing,
    /// or `None` where they agree ([`a_finding_stands_as_its_ending_reads`]'s
    /// rule, with no listed exemption).
    pub(crate) fn ending_disagrees(finding: &ValidationError) -> Option<String> {
        let words = finding.render(geom_brep::recourse::Reading::AtRest);
        let standing = finding.refusal();
        (!ending_agrees(ends(&words), standing)).then(|| format!("{standing:?}: {words}"))
    }

    /// **A finding's standing agrees with its ending, class for class**:
    /// the class its words at rest end in (a defect, not yet, a last
    /// resort, a sized tolerance, a lever) is the class its standing's
    /// own recourse names ([`standing_ends`]), unless it is listed as
    /// definite with a lever by design, as a payload not split yet, or
    /// as a row-2 lane whose words name a workaround lever. Every listed
    /// entry excuses a sample, and every class of ending is reached.
    #[test]
    fn a_finding_stands_as_its_ending_reads() {
        let mut wrong = Vec::new();
        let mut reached = Vec::new();
        let mut used = Vec::new();
        for (name, finding) in crate::test_support_samples::validation_error_samples() {
            let words = finding.render(geom_brep::recourse::Reading::AtRest);
            let standing = finding.refusal();
            let ending = ends(&words);
            reached.extend(ending);
            let way_through = matches!(
                ending,
                Some(Ends::NotYet | Ends::KernelLimit | Ends::Sized | Ends::Lever)
            );
            // A listed definite or unsplit finding may abort though its
            // words offer a way through; a listed row-2 lane may stand
            // "not yet" though its words name a workaround lever.
            let excused = DEFINITE_WITH_A_LEVER
                .iter()
                .chain(NOT_SPLIT)
                .find(|(pattern, _)| names(&name, pattern))
                .filter(|_| way_through && standing == Err(Aborts))
                .or_else(|| {
                    ROW_TWO_WITH_A_LEVER
                        .iter()
                        .find(|(pattern, _)| names(&name, pattern))
                        .filter(|_| ending == Some(Ends::Lever) && standing == Ok(Refusal::Limit))
                });
            if let Some((pattern, _)) = excused {
                used.push(*pattern);
            }
            let agrees = ending_agrees(ending, standing) || excused.is_some();
            if !agrees {
                wrong.push(format!("{name} {ending:?} {standing:?}: {words}"));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} disagree:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
        for class in [
            Ends::Defect,
            Ends::NotYet,
            Ends::KernelLimit,
            Ends::Sized,
            Ends::Lever,
        ] {
            assert!(reached.contains(&class), "no sample ends {class:?}");
        }
        for (pattern, why) in DEFINITE_WITH_A_LEVER
            .iter()
            .chain(NOT_SPLIT)
            .chain(ROW_TWO_WITH_A_LEVER)
        {
            assert!(
                used.contains(pattern),
                "{pattern} ({why}) excuses no sample: drop it"
            );
        }
    }
}
