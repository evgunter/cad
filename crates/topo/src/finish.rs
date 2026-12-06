//! **The finished body** (`docs/DESIGN.md` `[topology.tiers]`, the
//! at-rest row of `[one-way.places]`): the scalar's
//! [`AtRestPolicy::finish`], the one place a body's verdict is derived,
//! the two types it constructs, and its refusal. A finished body moved
//! by an isometry stays finished ([`FinishedBody::moved`]): the move
//! carries its verdict and asks only the session box again.
//!
//! Each scalar names its finished type ([`AtRestPolicy::Finished`]),
//! the way [`geom_core::Real::Carries`] names what an edge carries. At
//! the scalars with certification rights (`f64`, `Probe`, `Interval`,
//! `Sym`) it is [`AtRestBody`], which only a certifying scalar can
//! construct. At a dual it is [`Replay`]: a body that passed tier 2
//! alone and holds no verdict of its own, so nothing that reads a verdict
//! accepts one (DUAL-DESIGN DL3).
//!
//! The refusal is [`NotFinished`]: every finding the gate made, none
//! folded into another, each read through its family's one text and
//! recourse ([`FindingFamily`]).
//!
//! A sweep door's result is the scalar's **leaf**
//! ([`AtRestPolicy::Leaf`], [`LeafBody`]): its finished body wherever
//! the switch at [`AtRestPolicy::leaf`] finishes it, and a [`Replay`]
//! (tier 2 alone) at the box scalars, where a consumer that takes a
//! finished body finishes it ([`take`]).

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
}

impl<T: Real> Built<T> {
    /// `body` with no record: its door decided no contact of it.
    #[must_use]
    pub fn of(body: Body<T>) -> Self {
        Self {
            body,
            records: ContactRecords::default(),
        }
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
    pub(crate) fn into_parts(self) -> (Body<T>, ContactRecords) {
        (self.body, self.records)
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
        Self {
            body: body.into_body(),
            records,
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
/// each solid came by, where the census numbers its rows from, and each
/// arrival's kept tier-3 verdict in the body's keys and frame. An
/// [`Assembled`] holds it beside the graft it is about; a `⊔`'s replay
/// ([`Replay`]) holds it, unread, for its taker's gate
/// ([`Replay::assembled`]), and moves it with its body
/// ([`Self::moved`]).
#[derive(Clone)]
pub(crate) struct Arrivals<T: AtRestPolicy> {
    pub(crate) by_solid: Arc<std::collections::BTreeMap<crate::SolidKey, u32>>,
    pub(crate) first_row: u32,
    /// Each arrival's tier-3 verdict, moved with it and re-keyed into the
    /// graft, while every arrival so far came finished; `None` from the
    /// first that did not ([`Self::carries`]).
    pub(crate) kept: Option<Vec<KeptArrival<T>>>,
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
        self.kept.as_ref().is_some_and(|kept| !kept.is_empty())
    }

    /// **These given up to the gate**: the arrival map, the row
    /// numbering, and the arrivals' kept verdicts where [`Self::carries`]
    /// holds (`None` where the gate derives).
    #[allow(clippy::type_complexity)] // three parts the gate reads apart
    pub(crate) fn into_parts(
        self,
    ) -> (
        Arc<std::collections::BTreeMap<crate::SolidKey, u32>>,
        u32,
        Option<Vec<KeptArrival<T>>>,
    ) {
        let carried = if self.carries() { self.kept } else { None };
        (self.by_solid, self.first_row, carried)
    }

    /// **These, about `source`'s image under `iso`**: the arrival map and
    /// the row numbering are keys and counts, which a move keeps; each kept
    /// verdict moves with the body ([`KeptArrival::moved`]).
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
            first_row,
            kept,
        } = self;
        Ok(Self {
            by_solid: Arc::clone(by_solid),
            first_row: *first_row,
            kept: kept
                .as_ref()
                .map(|kept| {
                    kept.iter()
                        .map(|arrival| arrival.moved(source, iso))
                        .collect()
                })
                .transpose()?,
        })
    }
}

impl<T: AtRestPolicy> fmt::Debug for Arrivals<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arrivals")
            .field("by_solid", &self.by_solid)
            .field("first_row", &self.first_row)
            .field("carries", &self.carries())
            .finish()
    }
}

/// **A finished arrival's tier-3 verdict, in the graft's keys**
/// ([`Assembled::graft_finished`]): check 7's kept certificate and tier
/// 3's per-entity facts, moved through the arrival's motion and re-keyed
/// through the graft's key bridge.
#[derive(Clone)]
pub(crate) struct KeptArrival<T: AtRestPolicy> {
    pub(crate) sign: crate::props::KeptSign<T>,
    pub(crate) facts: crate::Tier3Facts<T>,
}

impl<T: AtRestPolicy> KeptArrival<T> {
    /// **This verdict on its body's image under `iso`** ([`moved_kept`]),
    /// `source` the body it is kept about, in its keys.
    pub(crate) fn moved(
        &self,
        source: &Body<T>,
        iso: &crate::Isometry<T>,
    ) -> Result<Self, crate::TransformError> {
        let (sign, facts) = moved_kept(&self.sign, &self.facts, source, iso)?;
        Ok(Self { sign, facts })
    }
}

/// **Whether `motion` reads as a proper isometry off its frame's
/// brackets**: `(u × v) · w`, which is `+1` for every frame a mint makes
/// (a rotation's, or a box of rotations', within its rounding) and `−1`
/// for a reflected one, read as clearly positive (its bracket's low end
/// above `½`). A comparison of numbers that decides no sign. A
/// [`geom_core::RigidMotion`] is proper by its mints, but
/// `RigidMotion::map_scalar` carries each entry through any closure, so
/// a point inversion is typed as one
/// (`work/boxfinish/rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion.md`).
/// Where this does not hold, a `⊔` arrival's verdict is not carried
/// through the motion ([`Assembled::graft_finished`]), and the gate
/// derives the image, whose surface data then refuses as a finish of it
/// would.
fn reads_proper<T: geom_core::Decide>(motion: &geom_core::RigidMotion<T>) -> bool {
    let (u, v, w) = (motion.u().get(), motion.v().get(), motion.w().get());
    u.cross(v)
        .dot(w)
        .structure_bracket()
        .is_some_and(|(lo, _)| lo > 0.5)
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
    sign: &crate::props::KeptSign<T>,
    facts: &crate::Tier3Facts<T>,
    source: &Body<T>,
    iso: &crate::Isometry<T>,
) -> Result<(crate::props::KeptSign<T>, crate::Tier3Facts<T>), crate::TransformError> {
    match iso {
        crate::Isometry::Proper(motion) => Ok(moved_kept_by_motion(sign, facts, motion)),
        crate::Isometry::Improper(_) => {
            let map = iso.to_affine();
            Ok((sign.moved(&map), facts.moved(source, &map, true)?))
        }
    }
}

/// **[`moved_kept`] under a rigid motion**, which keeps every loop's
/// direction and so reads no mate: infallible by type, for the callers
/// that can be handed no reflection (a `⊔` arrival is grafted at a
/// [`geom_core::RigidMotion`]).
pub(crate) fn moved_kept_by_motion<T: AtRestPolicy>(
    sign: &crate::props::KeptSign<T>,
    facts: &crate::Tier3Facts<T>,
    motion: &geom_core::RigidMotion<T>,
) -> (crate::props::KeptSign<T>, crate::Tier3Facts<T>) {
    let map = crate::Isometry::Proper(*motion).to_affine();
    (sign.moved(&map), facts.turned(&map))
}

impl<T: AtRestPolicy> fmt::Debug for KeptArrival<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeptArrival").finish_non_exhaustive()
    }
}

/// **A finished body's tier-3 verdict, as the kernel reads it**
/// ([`FinishedBody::kept_verdict`]): what a `⊔`'s gate carries of an
/// arrival in place of deriving it again. No field is public, so no
/// caller outside the kernel reads or builds one:
///
/// ```compile_fail,E0451
/// let _ = topo::KeptVerdict::<f64> {
///     sign: todo!(),
///     facts: todo!(),
///     held: None,
/// };
/// ```
pub struct KeptVerdict<T: AtRestPolicy> {
    pub(crate) sign: Arc<crate::props::KeptSign<T>>,
    pub(crate) facts: Arc<crate::Tier3Facts<T>>,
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

/// **Why an arrival did not join an [`Assembled`]**.
#[derive(Debug)]
pub enum AssembleError {
    /// It did not graft ([`crate::boolean::graft_placed`]).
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
                first_row: 0,
                kept: Some(Vec::new()),
            },
        }
    }

    /// `body`, each of its solids one arrival, holding no record: an
    /// import's solids, which no gate has read.
    #[must_use]
    pub fn of_solids(body: Body<T>) -> Self {
        let arrivals = body.solids().map(|(solid, _)| solid).zip(0..).collect();
        Self {
            body,
            carried: ContactRecords::default(),
            arrivals: Arrivals {
                by_solid: Arc::new(arrivals),
                first_row: 0,
                kept: None,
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

    /// This, its census's rows numbered from `first_row` in the door's
    /// own list ([`crate::Backing::Decided`]): the rows the door's value
    /// holds ahead of them.
    #[must_use]
    pub fn numbering_from(mut self, first_row: u32) -> Self {
        self.arrivals.first_row = first_row;
        self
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
    pub fn graft_finished(
        &mut self,
        arrival: &T::Finished,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        let keys = self.graft(arrival, arrival.records(), HeldKind::Finished, motion, tol)?;
        self.keep(arrival, arrival.kept_verdict(KernelOnly(())), motion, &keys);
        Ok(keys)
    }

    /// **A leaf arrival grafted in** ([`Self::graft_finished`]), its
    /// records with it ([`LeafBody::records`]): the finished body's
    /// where the leaf is one, and a replay's unread, which the taker's
    /// gate reads.
    ///
    /// # Errors
    ///
    /// [`AssembleError`].
    pub fn graft_leaf(
        &mut self,
        arrival: &T::Leaf,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        let keys = self.graft(arrival, arrival.records(), HeldKind::Leaf, motion, tol)?;
        // Carried only where every lane's leaf is a finished body, so
        // every lane carries it; its held finish record is relogged here,
        // as the taker that would have taken it relogs it ([`take`]).
        let verdict = BOX_SCALAR_LEAVES_ARE_FINISHED
            .then(|| T::leaf_as_finished(arrival))
            .flatten()
            .and_then(|finished| finished.kept_verdict(KernelOnly(())));
        if let Some(record) = verdict.as_ref().and_then(|v| v.held.as_deref()) {
            geom_core::k_stats::relog(record);
        }
        self.keep(arrival, verdict, motion, &keys);
        Ok(keys)
    }

    /// The arrival's verdict kept beside the others, moved through
    /// `motion` and re-keyed through `keys`; or none kept from here on,
    /// where it holds none.
    fn keep(
        &mut self,
        arrival: &Body<T>,
        verdict: Option<KeptVerdict<T>>,
        motion: Option<geom_core::RigidMotion<T>>,
        keys: &crate::GraftKeys,
    ) {
        // A motion the carry cannot read as proper ends the carry: the
        // gate derives the image, as it derives an arrival no gate read
        // ([`reads_proper`]).
        let proper = motion.as_ref().is_none_or(reads_proper);
        let (Some(kept), Some(verdict), true) = (self.arrivals.kept.as_mut(), verdict, proper)
        else {
            self.arrivals.kept = None;
            return;
        };
        let (sign, facts) = match motion {
            None => ((*verdict.sign).clone(), (*verdict.facts).clone()),
            Some(motion) => moved_kept_by_motion(&verdict.sign, &verdict.facts, &motion),
        };
        kept.push(KeptArrival {
            sign: sign.grafted(keys),
            facts: facts.grafted_into(arrival, &self.body, keys),
        });
    }

    fn graft(
        &mut self,
        body: &Body<T>,
        records: &ContactRecords,
        held: HeldKind,
        motion: Option<geom_core::RigidMotion<T>>,
        tol: Tol,
    ) -> Result<crate::GraftKeys, AssembleError> {
        use crate::Cell;
        let arrival = self
            .arrivals
            .by_solid
            .values()
            .max()
            .map_or(0, |last| last.saturating_add(1));
        let keys = crate::boolean::graft_placed(
            &mut self.body,
            crate::Seat::from_motion(body, motion),
            held,
            tol,
        )
        .map_err(AssembleError::Graft)?;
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

/// **A `⊔` graft's leaf and what its census decided**
/// ([`AtRestPolicy::leaf_assembled`]): [`Censused`] where the leaf is
/// the finished body; where it is a replay (the box scalars), no census
/// has run, and its taker's decides.
#[derive(Debug)]
pub struct CensusedLeaf<T: AtRestPolicy> {
    /// The leaf.
    pub leaf: T::Leaf,
    /// The census's rows ([`Censused::rows`]); none where none ran.
    pub rows: Vec<crate::Coincidence>,
    /// The census's findings ([`Censused::findings`]); none where none
    /// ran.
    pub findings: Vec<ValidationError>,
}

/// **A `⊔`'s finished body and what its census decided**
/// ([`AtRestPolicy::finish_assembled`]).
#[derive(Debug)]
pub struct Censused<T: AtRestPolicy> {
    /// The finished body, holding the records its arrivals carried and
    /// each touch the census recorded between two of them.
    pub body: T::Finished,
    /// The census's decisions those new records cite, in the order it
    /// made them ([`crate::DecisionSite::CensusAtRest`]).
    pub rows: Vec<crate::Coincidence>,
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
    /// tier 3's facts; `None` for a replay, which holds no verdict of its
    /// own.
    /// **The kernel's alone** ([`KernelOnly`]).
    #[doc(hidden)]
    fn kept_verdict(&self, kernel: KernelOnly) -> Option<KeptVerdict<Self::Scalar>>;

    /// **This finished body under an isometry**, finished: its data
    /// mapped, every verdict and certificate carried, and every family
    /// whose fact is not one of the shape up to isometry asked again
    /// ([`FindingFamily::up_to_isometry`]), which is the session box.
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses ([`moved_body`]);
    /// [`MoveError::NotFinished`] holding the session box's finding.
    fn moved_by(&self, iso: &crate::Isometry<Self::Scalar>, tol: Tol) -> Result<Self, MoveError>;

    /// **Whether [`Self::moved_by`]'s ask reaches the node's verdict
    /// log** ([`moved_and_asked`]): at `AtRestBody` always, the finish
    /// carried and nothing else asking the image; at a replay as
    /// [`Replay::moved_by`] says.
    const MOVE_LOGS_ITS_ASK: bool;

    /// **This finished body under a rigid motion** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// [`NotFinished`] holding the session box's finding. A motion's map
    /// refuses only a state a finished body never holds, returned typed
    /// as [`ValidationError::Unmovable`].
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
    /// [`MoveError::NotFinished`] holding the session box's finding, and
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
    /// a leaf never holds.
    Map(crate::TransformError),
    /// The image's finding: the session box, or a leaf's finish.
    NotFinished(NotFinished),
}

impl MoveError {
    /// **A rigid motion's refusal as findings**: its map refuses only a
    /// state a finished body or a leaf never holds (a motion re-mints
    /// no row), returned typed ([`ValidationError::Unmovable`]) rather
    /// than panicked on.
    #[must_use]
    pub fn under_a_motion(self) -> NotFinished {
        use crate::transform::TransformError as E;
        let found = match self {
            Self::NotFinished(findings) => return findings,
            Self::Map(E::NullScaffold { .. }) => "a null-scaffold edge",
            Self::Map(E::Corrupt { found }) => found,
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

    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        AtRestBody::moved_by(self, iso, tol)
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
/// door to report beside the verdict's findings.
#[derive(Debug)]
pub struct Completed<T: Real> {
    body: Body<T>,
    refused: Vec<ValidationError>,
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
    Ok(Completed { body, refused })
}

/// **A verdict with completion's refusals beside it**: each refusal the
/// verdict's own findings do not already hold, so a face tier 3 derives
/// again and refuses alike is reported once; at a replay, which runs no
/// tier 3, the refusals alone.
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
fn refusals(completed: Result<(), Vec<crate::pcurves::PcurveMintError>>) -> Vec<ValidationError> {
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

/// **A body that passed tier 2 alone** ([`crate::validate_closed`]),
/// holding no verdict of its own. A `⊔`'s replay at a box scalar also
/// holds what the `⊔` knows of its arrivals ([`Arrivals`]), their kept
/// verdicts among them, unread, in its body's keys and frame: its taker's
/// gate carries them ([`Self::assembled`]), and its move moves them with
/// the body ([`Self::moved_by`]). At a dual no arrival holds a verdict,
/// so a replay there holds none.
///
/// # A tier-3 premise at a dual
///
/// A reader that states its premise as tier 3's ("tier 3 refuses it
/// first", "tier 3 places each edge on its carriers", "the operand is a
/// finished body") holds it at a certifying scalar, whose finished body
/// passed tier 3. At a dual the finished body is this replay, tier 2
/// alone (DUAL-DESIGN DL3), and the premise is held one level up: a dual
/// evaluates only bound to its build of record (`editor_core`'s
/// `evaluate_recorded`), which refuses every node that record built no
/// value at, inside each part as at the top. So an operand a dual's Boolean, split, blend or shell reads through the
/// evaluation service is the same bits a certifying finish validated, and
/// the readers that cite this section need no check of their own. That
/// no production caller reaches this crate's doors at a dual another way
/// is held by a gate, not by type (`scripts/gates/dual-doors-only-through-the-record.sh`);
/// the type-level form waits on a ruling
/// (`work/onecopy/topos-doors-at-a-dual-take-no-tier-3-evidence-by-type.md`).
///
/// At a dual it is the finished body: the base-scalar evaluation it
/// replays is the validation of record (DUAL-DESIGN DL3). At the box
/// scalars (`Interval`, `Sym`) it is a sweep door's leaf, not a
/// finished body ([`AtRestPolicy::leaf`]): no door that takes a
/// finished body accepts it, and the consumer that needs one finishes
/// it ([`take`]).
#[derive(Clone)]
pub struct Replay<T: AtRestPolicy> {
    body: Body<T>,
    records: ContactRecords,
    /// A `⊔`'s leaf at a box scalar: what the `⊔` knows of its
    /// arrivals ([`Arrivals`]), for its taker's gate
    /// ([`AtRestPolicy::take`]): the arrivals its census decides between,
    /// and the verdicts they brought for it to carry. The replay reads
    /// none of them; its move moves them with its body.
    assembled: Option<Arrivals<T>>,
}

impl<T: AtRestPolicy> fmt::Debug for Replay<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            body,
            records,
            assembled,
        } = self;
        f.debug_struct("Replay")
            .field("body", body)
            .field("records", records)
            .field("assembled", &assembled.is_some())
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
        let Built { body, records } = built;
        geom_core::k_stats::checking(|| crate::validate::validate_closed(&body))
            .map_err(NotFinished::new)?;
        Ok(Self {
            body,
            records,
            assembled: None,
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
            assembled: Some(arrivals),
        })
    }

    /// A `⊔`'s leaf as its door hands it to a gate; `None` for any
    /// other leaf.
    pub(crate) fn assembled(&self) -> Option<Assembled<T>> {
        // The replay read none of its arrivals' verdicts; its taker's
        // gate carries them, as a finish of the graft would.
        Some(Assembled {
            body: self.body.clone(),
            carried: self.records.clone(),
            arrivals: self.assembled.clone()?,
        })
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
    /// ([`Arrivals::moved`]: the arrival map and row numbering as they are,
    /// each kept verdict through [`moved_kept`], a reflection's side swap
    /// included).
    ///
    /// **Two logs, and which one this ask reaches.** A node's VERDICT log
    /// (`geom_core::k_stats`' record of the decisions a node made, which a
    /// drive compares lane against lane) is not the decision counters the
    /// census pins read (the symbolic and numeric tallies per predicate,
    /// which count every decision made, logged or not). The ask always
    /// runs, so it always counts: the `+1 numeric` session-box decision per
    /// move the pins carry, whichever log it reaches. Where this scalar's taker runs tier 3
    /// ([`AtRestPolicy::TAKE_FINISHES`], the box scalars) it asks the box
    /// of the same image and logs it there, so the ask is held off this
    /// node's verdict log, as the `f64` and `Probe` leaf's moved finish is
    /// ([`AtRestPolicy::leaf`], `docs/predicate-dimension-audit.md` F34),
    /// and both lanes log the box once, at the taker. Where it does not
    /// (`f64`, `Probe` and a dual, whose taker runs no tier 3), nothing
    /// else would log it, so the ask is logged here. A refusal has no
    /// taker: its record is relogged here at every scalar.
    ///
    /// # Errors
    ///
    /// [`MoveError::Map`] where the data map refuses ([`moved_body`]);
    /// [`MoveError::NotFinished`] holding the session box's finding.
    pub fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        let Self {
            body: source,
            records,
            assembled,
        } = self;
        let body = moved_and_asked(source, iso, !T::TAKE_FINISHES, tol)?;
        // What a `⊔`'s replay keeps for its taker is about this body in
        // this frame, so it moves with it ([`moved_kept`]).
        let assembled = assembled
            .as_ref()
            .map(|assembled| assembled.moved(source, iso))
            .transpose()
            .map_err(MoveError::Map)?;
        Ok(Self {
            body,
            records: records.clone(),
            assembled,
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

/// **The one move-and-ask**: `body`'s data under `iso` ([`moved_body`])
/// and every family not up to isometry asked of the image
/// ([`asked_after_isometry`]), the ask bracketed and relogged onto the
/// node's verdict log where `logged`, and on a refusal always (a refusal
/// has no taker to log it). Every move of a finished value, and every
/// graft of a placed copy ([`crate::boolean::graft_placed`]), asks
/// through it, each passing the rule of the kind it moves
/// ([`HeldKind::move_logs_its_ask`]).
///
/// # Errors
///
/// [`MoveError::Map`] where the data map refuses; [`MoveError::NotFinished`]
/// holding the session box's finding, or the band's.
pub(crate) fn moved_and_asked<T: AtRestPolicy>(
    body: &Body<T>,
    iso: &crate::Isometry<T>,
    logged: bool,
    tol: Tol,
) -> Result<Body<T>, MoveError> {
    let mut body = moved_body(body, iso).map_err(MoveError::Map)?;
    let refused = match iso {
        crate::Isometry::Improper(_) => {
            complete_in_place(&mut body, tol).map_err(MoveError::NotFinished)?
        }
        crate::Isometry::Proper(_) => Vec::new(),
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
pub fn session_box_at<T: geom_brep::ScalarLanes>(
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
    // A NaN coordinate reads as past the box, never as no reach.
    let reach = points
        .into_iter()
        .flat_map(|p| [p.x, p.y, p.z])
        .map(|c| if c.is_nan() { f64::INFINITY } else { c.abs() })
        .fold(0.0, f64::max)
        + slack;
    crate::session_box::reach_in_session_box(reach, band)
        .map_err(|finding| NotFinished::new(vec![finding]))
}

/// **`body` under `iso`**, the reflection's reversal included and its
/// rows dropped ([`crate::mirror`]): the data map behind every `moved`
/// door. A reflected image's rows are derived again by the door that
/// takes it ([`moved_and_asked`], a leaf's finish).
///
/// # Errors
///
/// The map's own refusal: a state the gate refuses, which a finished
/// body or a leaf never holds.
pub(crate) fn moved_body<T: AtRestPolicy>(
    body: &Body<T>,
    iso: &crate::Isometry<T>,
) -> Result<Body<T>, crate::TransformError> {
    match iso {
        crate::Isometry::Proper(_) => crate::transform::map_isometry(body, iso),
        crate::Isometry::Improper(r) => crate::mirror::mirror_body(body, r),
    }
}

impl<T: AtRestPolicy<Finished = Self>> FinishedBody for Replay<T> {
    type Scalar = T;
    const MOVE_LOGS_ITS_ASK: bool = !T::TAKE_FINISHES;

    fn into_body(self) -> Body<T> {
        Replay::into_body(self)
    }

    fn records(&self) -> &ContactRecords {
        Replay::records(self)
    }

    fn try_recite<E>(
        &mut self,
        _: KernelOnly,
        f: impl FnMut(crate::Backing) -> Result<Vec<crate::Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<(), E> {
        self.records = self.records.clone().try_recited(f, uncited)?;
        Ok(())
    }

    fn kept_verdict(&self, _: KernelOnly) -> Option<KeptVerdict<T>> {
        None
    }

    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        Replay::moved_by(self, iso, tol)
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

    /// The image's data ([`moved_body`]) finished as a leaf
    /// ([`AtRestPolicy::leaf`]). It does not go through
    /// [`moved_and_asked`]: where the leaf is an `AtRestBody` (`f64`,
    /// `Probe`, the duals) the leaf is the full finish of the image,
    /// which asks every family, the session box among them, so the
    /// move-and-ask's ask would be asked twice. The finish holds its
    /// decisions off the log as the leaf's rule says
    /// ([`Self::MOVE_LOGS_ITS_ASK`]).
    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        let image = moved_body(self, iso).map_err(MoveError::Map)?;
        // The image's gate reads its records again; the bar is its
        // source's, which an isometry does not change.
        T::leaf(Built::of(image).recording(self.records().clone()), tol)
            .map(|image| image.at_the_bar_of(self))
            .map_err(MoveError::NotFinished)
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

    fn moved_by(&self, iso: &crate::Isometry<T>, tol: Tol) -> Result<Self, MoveError> {
        Replay::moved_by(self, iso, tol)
    }
}

/// **The one taker door** ([`AtRestPolicy::take`]): a scalar's leaf as
/// the finished body a door that takes finished bodies takes. The same
/// `Arc` where the leaf is the finished body (at `f64` and `Probe`, its
/// held finish record relogged here; at a dual, as it is); tier 3 run
/// here, logged, at the box scalars.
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
/// its subject.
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
    /// question where it does not. Only the session box is asked again.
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
    /// finding; `None` where the family is one decision whose ending
    /// reads the finding's verdict and margin, or (the session box) where
    /// a member's recourse is its cause's.
    #[must_use]
    pub const fn recourse(self) -> Option<&'static str> {
        match self {
            Self::Tolerance => Some(crate::validate::TOLERANCE),
            Self::Structure | Self::Scaffolding | Self::Description => {
                Some(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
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
            Self::OutsideSessionBox { .. }
            | Self::SessionBoxUnshown { .. }
            | Self::SessionBoxUncovered { .. } => F::SessionBox,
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
            | Self::NullScaffoldShared { .. }
            | Self::LeakedNullFaceRecord { .. }
            | Self::StaleNullFaceLoop { .. }
            | Self::StaleNullFaceOwnership { .. } => F::Structure,
            Self::ScaffoldingEmptyLoop { .. }
            | Self::ScaffoldingStrutVertex { .. }
            | Self::ShellDisconnected { .. }
            | Self::NullEdgeAtRest { .. }
            | Self::NullFaceAtRest { .. }
            | Self::ScaffoldAtRest { .. } => F::Scaffolding,
            Self::DanglingDescription { .. }
            | Self::UncertifiableSurface { .. }
            | Self::PoisonedSurfaceDescription { .. }
            | Self::PoisonedSurfaceDatum { .. }
            | Self::PoisonedCurveDatum { .. }
            | Self::DescriptionNotAdjacent { .. }
            | Self::TransverseNotIntrinsic { .. }
            | Self::TangentNotIntrinsic { .. } => F::Description,
            Self::ApproxCertification { .. }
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
            | Self::TiedVertexUnread { .. } => F::Dihedral,
            Self::JoinableVertexAtRest { .. } | Self::JoinUndecidedAtRest { .. } => F::Join,
            Self::MergeableFacesAtRest { .. } | Self::MergeUndecidedAtRest { .. } => F::Merge,
            Self::LoopRoleInverted { .. }
            | Self::CurvedSenseInverted { .. }
            | Self::SeamRegionOvercovered { .. }
            | Self::SeamRegionCoverUnresolved { .. }
            | Self::ChartSingularityNotAVertex { .. }
            | Self::SheetApexReached { .. }
            | Self::ChartSingularityUndecided { .. }
            | Self::WrapTipOffChartSingularity { .. }
            | Self::WrapTipWithoutChartSingularity { .. }
            | Self::WrapTipUndecided { .. } => F::FaceSense,
            Self::RingMeetsOuter { .. }
            | Self::RingContactEscalated { .. }
            | Self::RingOutsideOuter { .. }
            | Self::RingNestingUndecided { .. }
            | Self::CycleOffFaceSide { .. }
            | Self::CycleSideUndecided { .. }
            | Self::EssentialCyclesUnpaired { .. }
            | Self::RingMeetsRing { .. }
            | Self::RingPairContactEscalated { .. }
            | Self::PinchCornerCrossed { .. }
            | Self::PinchCornerEscalated { .. } => F::FaceRegion,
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
            | Self::BoundaryCrossesItselfUndecided { .. } => F::Embedding,
            Self::InstanceInterference { .. }
            | Self::SameSideInterference { .. }
            | Self::TouchInterference { .. } => F::Interference,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FindingFamily;

    /// **`ALL` names every family once, in declaration order**: the
    /// move asks each family of `ALL` ([`super::asked_after_isometry`]), so
    /// a family missing from it would never be asked again.
    #[test]
    fn all_names_every_family_once_in_declaration_order() {
        let declared: Vec<FindingFamily> =
            <FindingFamily as strum::IntoEnumIterator>::iter().collect();
        assert_eq!(FindingFamily::ALL.to_vec(), declared);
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
