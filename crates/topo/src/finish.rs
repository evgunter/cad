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
//! alone and carries no verdict, so nothing that reads a verdict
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
pub struct Assembled<T: Real> {
    pub(crate) body: Body<T>,
    pub(crate) carried: ContactRecords,
    pub(crate) arrivals: Arc<std::collections::BTreeMap<crate::SolidKey, u32>>,
    pub(crate) first_row: u32,
}

/// **A `⊔`'s graft whose pcurve rows are complete**: the argument of a
/// scalar's verdict of a graft
/// ([`AtRestPolicy::finish_assembled_completed`],
/// [`AtRestPolicy::leaf_assembled_completed`]), as [`Completed`] is of a
/// body's. It has no public constructor: only the completion
/// [`AtRestPolicy::finish_assembled`] and [`AtRestPolicy::leaf_assembled`]
/// run first makes one, so no caller hands a verdict a graft whose rows
/// were not completed.
#[derive(Debug)]
pub struct CompletedAssembled<T: Real> {
    assembled: Assembled<T>,
}

impl<T: Real> CompletedAssembled<T> {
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

impl<T: Real> Assembled<T> {
    /// No arrival yet.
    #[must_use]
    #[allow(clippy::new_without_default)] // one spelling: `new`
    pub fn new() -> Self {
        Self {
            body: Body::new(),
            carried: ContactRecords::default(),
            arrivals: Arc::default(),
            first_row: 0,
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
            arrivals: Arc::new(arrivals),
            first_row: 0,
        }
    }

    /// The graft so far.
    #[must_use]
    pub fn body(&self) -> &Body<T> {
        &self.body
    }

    /// Which arrival `solid` came by.
    #[must_use]
    pub fn arrival_of(&self, solid: crate::SolidKey) -> Option<u32> {
        self.arrivals.get(&solid).copied()
    }

    /// This, its census's rows numbered from `first_row` in the door's
    /// own list ([`crate::Backing::Decided`]): the rows the door's value
    /// holds ahead of them.
    #[must_use]
    pub fn numbering_from(self, first_row: u32) -> Self {
        Self { first_row, ..self }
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
        self.graft(arrival, arrival.records(), HeldKind::Finished, motion, tol)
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
        self.graft(arrival, arrival.records(), HeldKind::Leaf, motion, tol)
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
        Arc::make_mut(&mut self.arrivals)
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
/// and carries no verdict.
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
pub struct Replay<T: Real> {
    body: Body<T>,
    records: ContactRecords,
    /// A `⊔`'s leaf at a box scalar: the arrivals its taker's census
    /// decides between ([`AtRestPolicy::take`]).
    assembled: Option<(Arc<std::collections::BTreeMap<crate::SolidKey, u32>>, u32)>,
}

impl<T: Real> fmt::Debug for Replay<T> {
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

impl<T: Real> Replay<T> {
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
            first_row,
        } = assembled;
        geom_core::k_stats::checking(|| crate::validate::validate_closed(&body))
            .map_err(NotFinished::new)?;
        Ok(Self {
            body,
            records: carried,
            assembled: Some((arrivals, first_row)),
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

    /// A `⊔`'s leaf as its door hands it to a gate; `None` for any
    /// other leaf.
    pub(crate) fn assembled(&self) -> Option<Assembled<T>> {
        let (arrivals, first_row) = self.assembled.as_ref()?;
        Some(Assembled {
            body: self.body.clone(),
            carried: self.records.clone(),
            arrivals: Arc::clone(arrivals),
            first_row: *first_row,
        })
    }
}

impl<T: Real> Deref for Replay<T> {
    type Target = Body<T>;

    fn deref(&self) -> &Body<T> {
        &self.body
    }
}

impl<T: AtRestPolicy> Replay<T> {
    /// **This replay under an isometry**: its data mapped, and every
    /// family not up to isometry asked of the image
    /// ([`asked_after_isometry`]), the session box: a move asks the box
    /// whatever it moves. A replay carries no other verdict and its tier
    /// 2 is topology, which no map moves.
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
        let body = moved_and_asked(&self.body, iso, !T::TAKE_FINISHES, tol)?;
        Ok(Self {
            body,
            records: self.records.clone(),
            assembled: self.assembled.clone(),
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

impl NotFinished {
    /// **What this refusal is to a caller** ([`geom_brep::ladder::Refusal`]),
    /// read off its findings alone ([`ValidationError::refusal`]): any
    /// definite finding aborts, whatever stands beside it; otherwise the
    /// findings rank as a ladder ranks its rungs
    /// ([`geom_brep::ladder::Evidence`]), the first unbuilt or limit
    /// finding before the first in band, so the recourse offered is one
    /// that can clear every finding.
    ///
    /// # Errors
    ///
    /// [`geom_brep::ladder::Aborts`] where any finding is definite.
    pub fn refusal(&self) -> Result<geom_brep::ladder::Refusal, geom_brep::ladder::Aborts> {
        use geom_brep::ladder::{Aborts, Evidence, Ranked};
        let mut evidence = Evidence::default();
        for finding in &self.findings {
            let standing = finding.refusal();
            if let Ok(refusal) = standing {
                evidence.keep(refusal, refusal);
            } else {
                return Err(Aborts);
            }
        }
        match evidence.ranked() {
            Ranked::Blocked(refusal) | Ranked::InBand(refusal) | Ranked::Unsettled(refusal) => {
                Ok(refusal)
            }
            Ranked::Neither => unreachable!("a gate that refused found something"),
        }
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

impl ValidationError {
    /// **What this finding is to a caller of the door whose result it
    /// refuses** ([`geom_brep::ladder::Refusal`]), the one place each
    /// finding's standing is stated, read from what it read
    /// (`[failure.taxonomy]`, `[tolerance]`'s structural act):
    ///
    /// - a reading in band, or one whose margin was poisoned, is ranked
    ///   by its margin, or kept in band where it carries none: the
    ///   operands' ill-conditioning, whose lever the finding's ending
    ///   names;
    /// - a Zero no act is built for, and a lane the kernel does not run
    ///   here, is unbuilt (row 2, spelled [`Refusal::Limit`] until the
    ///   ladder carries its own arm,
    ///   `work/onecopy/row-2-is-a-typed-standing-in-code.md`), as is a
    ///   limit of how a quantity is measured;
    /// - a definite contradiction of what is stored, a broken structure,
    ///   and a payload that mixes classes abort: the door built it
    ///   wrong, or the finding is not yet split by cause.
    ///
    /// Each arm agrees with the finding's ending: a finding that ends in
    /// the defect ending aborts. Exhaustive with no catch-all arm.
    ///
    /// # Errors
    ///
    /// [`Aborts`] for a definite finding.
    ///
    /// [`Refusal::Limit`]: geom_brep::ladder::Refusal::Limit
    /// [`Aborts`]: geom_brep::ladder::Aborts
    #[allow(clippy::too_many_lines)] // one arm per finding
    pub fn refusal(&self) -> Result<geom_brep::ladder::Refusal, geom_brep::ladder::Aborts> {
        use crate::validate::{CensusUnsupportedCause, OrientationUnread, Undecidable};
        use geom_brep::ladder::{Aborts, Refusal};
        let standing = match self {
            // In band: a margin the band could not decide.
            Self::WrapTipUndecided { cause, .. }
            | Self::RingContactEscalated { source: cause, .. }
            | Self::CycleSideUndecided { source: cause, .. }
            | Self::RingPairContactEscalated { source: cause, .. }
            | Self::PinchCornerEscalated { source: cause, .. }
            | Self::TiedVertexUnread {
                cause: crate::TieRefused::InBand(cause),
                ..
            } => Ok(Refusal::Margin(*cause)),
            Self::CensusEscalated { cause }
                if crate::census::is_span_precision(cause.predicate) =>
            {
                Ok(Refusal::Limit)
            }
            Self::CensusEscalated { cause } => Ok(Refusal::Margin(*cause)),
            Self::SliverDihedral { check, cause, .. } => check.refusal(cause),
            Self::MixedDihedral { stations, .. } if stations.is_first_order() => {
                Ok(Refusal::InBand)
            }
            Self::NoDihedralArm {
                verdict: geom_brep::recourse::Refused::Zero(_),
                ..
            }
            | Self::SeamRegionCoverUnresolved { .. } => Ok(Refusal::InBand),
            Self::JoinUndecidedAtRest { undecided } => undecided.refusal(),
            Self::MergeUndecidedAtRest { refusal, .. } => match &**refusal {
                crate::merge_faces::MergeCoplanarError::Escalated { diag, .. } => {
                    Ok(Refusal::Margin(*diag))
                }
                _ => Err(Aborts),
            },
            Self::ChartSingularityUndecided { reading, .. } => Ok(reading.refusal()),
            Self::RingNestingUndecided { source, .. } => contain_refusal(source),
            // A loop that is a lone vertex is a defect of a finished body.
            Self::FaceThroughEdgeWedgeUndecided { why, .. }
            | Self::CoincidentWedgesOverlapUndecided { why, .. }
            | Self::BoundaryCrossesItselfUndecided { why, .. } => match why {
                crate::link::TouchUnread::LoneLoop => Err(Aborts),
                why => why.refusal(),
            },
            Self::OrientationUndecided { reading, .. } => match reading {
                OrientationUnread::Pair(pair) => Ok(Refusal::Margin(pair.gap)),
                OrientationUnread::Ray(source) => source.refusal(),
                OrientationUnread::Volume { .. } => Err(Aborts),
            },
            Self::ShellRoleUndecided { error, .. } => shell_role_refusal(error),
            // `MayOverlap` spans a pair the census could not examine and
            // a broken part it could not walk, and no field says which.
            Self::CensusUndecidable { reason, .. } => match reason {
                Undecidable::ThinInBand => Ok(Refusal::InBand),
                Undecidable::MayOverlap => Err(Aborts),
            },
            Self::CensusUnsupported { cause, .. } => match cause {
                CensusUnsupportedCause::ContactLane(_)
                | CensusUnsupportedCause::CurvedEdge(_)
                | CensusUnsupportedCause::Meeting(_) => Ok(Refusal::Limit),
                CensusUnsupportedCause::Containment(source) => contain_refusal(source),
                CensusUnsupportedCause::ChartRegion(_)
                | CensusUnsupportedCause::FaceUnboundable => Err(Aborts),
            },
            // An incidence read: in band where it is undecided, a defect
            // where it is a definite miss.
            Self::PlanarFaceResidual { .. }
            | Self::PlanarFaceEscalated { .. }
            | Self::PlanarBoundaryResidual { .. }
            | Self::PlanarBoundaryEscalated { .. }
            | Self::EdgeCertification { .. }
            | Self::Pcurve { .. } => match self.incidence_read() {
                Some(geom_brep::IncidenceRead::Undecided(cause)) => Ok(Refusal::Margin(cause)),
                _ => Err(Aborts),
            },
            // A tie whose parting reads Zero at both bounds: tier 3 has
            // no reading of a tie past second order.
            Self::TiedVertexUnread {
                cause: crate::TieRefused::HigherOrder,
                ..
            } => Ok(Refusal::Limit),
            // A lane the kernel does not run here, or a limit of how a
            // quantity is measured.
            Self::ApproxLaneUnsupported { .. }
            | Self::SheetApexReached { .. }
            | Self::VolumeSignUnresolved { .. }
            | Self::SessionBoxUnshown { .. }
            | Self::CensusLaneUnsupported { .. } => Ok(Refusal::Limit),
            Self::SessionBoxUncovered { cause, .. } => match cause {
                crate::validate::UncoveredCause::Edge(why) => why.refusal(),
                crate::validate::UncoveredCause::NotDescribed
                | crate::validate::UncoveredCause::PoisonedNet
                | crate::validate::UncoveredCause::InfiniteNet
                | crate::validate::UncoveredCause::Datum(..)
                | crate::validate::UncoveredCause::Unnamed(_)
                | crate::validate::UncoveredCause::LoneVertex
                | crate::validate::UncoveredCause::NoLoop(_) => Err(Aborts),
            },
            Self::VolumeUncomputable { source, .. } => mass_props_refusal(source),
            // Definite: a contradiction of what is stored, or a broken
            // structure.
            Self::OutsideSessionBox { .. }
            | Self::Band { .. }
            | Self::DanglingDescription { .. }
            | Self::UncertifiableSurface { .. }
            | Self::PoisonedSurfaceDescription { .. }
            | Self::ApproxCertification { .. }
            | Self::PoisonedSurfaceDatum { .. }
            | Self::PoisonedCurveDatum { .. }
            | Self::DescriptionNotAdjacent { .. }
            | Self::TransverseNotIntrinsic { .. }
            | Self::MixedDihedral { .. }
            | Self::ScaffoldAtRest { .. }
            | Self::JoinableVertexAtRest { .. }
            | Self::MergeableFacesAtRest { .. }
            | Self::TangentNotIntrinsic { .. }
            | Self::LaminaWedge { .. }
            | Self::NoDihedralArm { .. }
            | Self::LoopRoleInverted { .. }
            | Self::CurvedSenseInverted { .. }
            | Self::SeamRegionOvercovered { .. }
            | Self::ChartSingularityNotAVertex { .. }
            | Self::WrapTipOffChartSingularity { .. }
            | Self::WrapTipWithoutChartSingularity { .. }
            | Self::NegativeVolume { .. }
            | Self::SliverInsideOut { .. }
            | Self::RingMeetsOuter { .. }
            | Self::RingOutsideOuter { .. }
            | Self::CycleOffFaceSide { .. }
            | Self::EssentialCyclesUnpaired { .. }
            | Self::RingMeetsRing { .. }
            | Self::PinchCornerCrossed { .. }
            | Self::TiedVertexUnread { .. }
            | Self::ShellWinding { .. }
            | Self::SolidOuterShells { .. }
            | Self::UnrecordedContact { .. }
            | Self::StaleContactDeclaration { .. }
            | Self::ContactContradicted { .. }
            | Self::FaceThroughEdgeWedge { .. }
            | Self::CoincidentWedgesOverlap { .. }
            | Self::BoundaryCrossesItself { .. }
            | Self::ArcEndOffCorner { .. }
            | Self::InstanceInterference { .. }
            | Self::SameSideInterference { .. }
            | Self::TouchInterference { .. }
            | Self::CuspEdgesMissing { .. }
            | Self::MaterialOnBothSides { .. }
            | Self::DanglingTopology { .. }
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
            | Self::ScaffoldingEmptyLoop { .. }
            | Self::ScaffoldingStrutVertex { .. }
            | Self::ShellDisconnected { .. }
            | Self::NullScaffoldShared { .. }
            | Self::LeakedNullFaceRecord { .. }
            | Self::StaleNullFaceLoop { .. }
            | Self::StaleNullFaceOwnership { .. }
            | Self::NullEdgeAtRest { .. }
            | Self::NullFaceAtRest { .. } => Err(Aborts),
        };
        // A margin that could not be read is no reading of the operands:
        // at rest it ends as a defect, whichever decision it stopped.
        match standing {
            Ok(Refusal::Margin(cause)) if cause.margin.is_invalid() => Err(Aborts),
            standing => standing,
        }
    }
}

/// A shell's role refusal as a finding's standing
/// ([`ValidationError::ShellRoleUndecided`]): an aimed pair or a volume
/// in band is ranked by it, a sign left unresolved by how the volume was
/// measured is a limit, and a refused measurement or ray stands as its
/// own refusal does.
fn shell_role_refusal(
    error: &crate::props::ShellClassifyError,
) -> Result<geom_brep::ladder::Refusal, geom_brep::ladder::Aborts> {
    use crate::props::ShellClassifyError;
    use geom_brep::ladder::{Aborts, Refusal};
    match error {
        ShellClassifyError::Escalated { source, .. } => Ok(Refusal::Margin(*source)),
        ShellClassifyError::RayInBand { pair, .. } => Ok(Refusal::Margin(pair.gap)),
        ShellClassifyError::ZeroVolume { .. } => Ok(Refusal::InBand),
        ShellClassifyError::SignUnresolved { .. } => Ok(Refusal::Limit),
        ShellClassifyError::Props { source, .. } => mass_props_refusal(source),
        ShellClassifyError::Corner { volume, .. } => shell_role_refusal(volume),
        ShellClassifyError::Ray { source, .. } => source.refusal(),
        ShellClassifyError::Band { .. } | ShellClassifyError::Straddles { .. } => Err(Aborts),
    }
}

/// A containment refusal as a finding's standing: an escalation ranked
/// by its margin, a schedule no ray settled in band, a curved face's
/// refusal as the solid door states it; a loop a finished body holds
/// that cannot be read, and a face that does not resolve, abort.
fn contain_refusal(
    source: &crate::contain::ContainError,
) -> Result<geom_brep::ladder::Refusal, geom_brep::ladder::Aborts> {
    use crate::contain::ContainError;
    use geom_brep::ladder::Aborts;
    match source {
        ContainError::Escalated { .. } | ContainError::RayExhausted(_) => source.refusal(),
        ContainError::EmptyLoop(_)
        | ContainError::LoopUnreadable(_)
        | ContainError::Uncrossable(_)
        | ContainError::Curved(_)
        | ContainError::StaleFace(_)
        | ContainError::ArcEndClearOfCorners(_) => Err(Aborts),
    }
}

/// A volume's refusal as a finding's standing
/// ([`ValidationError::VolumeUncomputable`]'s docs): a face or a ringed
/// curved face whose measurement lane is not built is unbuilt; corrupt
/// structure, a bad band and a definite inconsistency abort.
fn mass_props_refusal(
    source: &crate::props::MassPropsError,
) -> Result<geom_brep::ladder::Refusal, geom_brep::ladder::Aborts> {
    use crate::props::MassPropsError;
    use geom_brep::ladder::{Aborts, Refusal};
    use geom_brep::props::PropsError;
    match source {
        MassPropsError::Face {
            source: PropsError::Unimplemented | PropsError::NotIsoRectangle { .. },
            ..
        }
        | MassPropsError::RingOnCurvedFace { .. } => Ok(Refusal::Limit),
        _ => Err(Aborts),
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

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)] // a row's failure mechanism
mod standing_tests {
    use crate::boolean::BooleanError;
    use crate::entity::{EdgeKey, FaceKey, VertexKey};
    use crate::{NotFinished, TieRefused, ValidationError};
    use geom_brep::ladder::{Aborts, Refusal};
    use geom_core::{Band, Indeterminate, MarginDiag};

    fn in_band() -> ValidationError {
        ValidationError::TiedVertexUnread {
            vertex: VertexKey::default(),
            edges: [EdgeKey::default(), EdgeKey::default()],
            cause: TieRefused::InBand(Indeterminate {
                margin: MarginDiag::value(1.8e-9),
                band: Band::new(1e-9, 1e-8).expect("a well-formed band"),
                predicate: Some("tied_vertex_parting"),
                terminal_sliver: false,
            }),
        }
    }

    fn higher_order() -> ValidationError {
        ValidationError::TiedVertexUnread {
            vertex: VertexKey::default(),
            edges: [EdgeKey::default(), EdgeKey::default()],
            cause: TieRefused::HigherOrder,
        }
    }

    fn definite() -> ValidationError {
        ValidationError::MergeableFacesAtRest {
            edge: EdgeKey::default(),
            faces: [FaceKey::default(), FaceKey::default()],
        }
    }

    /// The standing a boolean's gate refusal over `findings` stands as.
    fn standing(findings: Vec<ValidationError>) -> Result<Refusal, Aborts> {
        BooleanError::ResultInvalid {
            findings: NotFinished::new(findings),
        }
        .refusal()
    }

    /// **A result refused in band refuses typed, ranked by its margin**:
    /// the operands' ill-conditioning, not a kernel fault.
    #[test]
    fn a_gate_refusal_in_band_refuses_typed() {
        let Ok(Refusal::Margin(cause)) = standing(vec![in_band(), in_band()]) else {
            panic!("in band: {:?}", standing(vec![in_band()]));
        };
        assert_eq!(
            cause.margin,
            MarginDiag::value(1.8e-9),
            "the finding's own margin"
        );
    }

    /// **A tie that reads Zero at both bounds refuses unbuilt**: tier 3
    /// reads no tie past second order.
    #[test]
    fn a_gate_refusal_zero_unbuilt_refuses_unbuilt() {
        assert_eq!(
            standing(vec![higher_order()]),
            Ok(Refusal::Limit),
            "Zero-unbuilt"
        );
        assert_eq!(
            standing(vec![in_band(), higher_order()]),
            Ok(Refusal::Limit),
            "an unbuilt finding ranks before one in band, as a ladder ranks a limit"
        );
    }

    /// **A definite finding beside in-band ones still aborts**, whichever
    /// order the gate made them in: the row a rule that takes any typed
    /// finding as the refusal's standing gets wrong.
    #[test]
    fn a_definite_finding_beside_in_band_ones_aborts() {
        for findings in [
            vec![in_band(), definite()],
            vec![definite(), in_band()],
            vec![higher_order(), in_band(), definite()],
        ] {
            assert_eq!(standing(findings.clone()), Err(Aborts), "{findings:?}");
        }
        assert_eq!(standing(vec![definite()]), Err(Aborts), "definite alone");
    }

    /// **A finding's standing agrees with its ending**: every sample
    /// whose words at rest end in the defect ending aborts. A standing
    /// that typed such a finding would offer a recourse its own sentence
    /// denies.
    #[test]
    fn a_finding_that_ends_as_a_defect_aborts() {
        let mut defects = 0;
        for (name, finding) in crate::test_support_samples::validation_error_samples() {
            let words = finding.render(geom_brep::recourse::Reading::AtRest);
            if words.contains(geom_core::KERNEL_OR_FILE_DEFECT_ENDING) {
                defects += 1;
                assert_eq!(finding.refusal(), Err(Aborts), "{name}: {words}");
            }
        }
        assert!(
            defects > 20,
            "the samples reach the defect ending: {defects}"
        );
    }
}

/// MEASURE PROBE (not for main): logs each boolean gate refusal's standing.
#[allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, missing_docs)]
pub(crate) fn gate_probe(findings: NotFinished) -> NotFinished {
    if let Ok(path) = std::env::var("GATE_STANDING_LOG") {
        use std::io::Write;
        let names: Vec<String> = findings
            .as_slice()
            .iter()
            .map(|f| {
                let d = format!("{f:?}");
                let head: String = d.chars().take_while(|c| c.is_alphanumeric()).collect();
                match f {
                    ValidationError::TiedVertexUnread { cause, .. } => format!("{head}({})", format!("{cause:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>()),
                    _ => head,
                }
            })
            .collect();
        let thread = std::thread::current().name().unwrap_or("?").to_owned();
        let standing = match findings.refusal() {
            Ok(r) => format!("{r:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>(),
            Err(_) => "Aborts".to_owned(),
        };
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{thread}\t{standing}\t{}", names.join(","));
        }
    }
    findings
}
