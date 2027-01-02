//! **The door's symbolic rungs** (D10, FORK-S4F): what an asking row
//! reads of the document ([`reads_of`]) replayed in the `Sym` lane with
//! every continuous variable a symbol of its own
//! ([`crate::analysis::var_env_symbolic`]), profile geometry elaborated
//! in that lane ([`crate::eval::ProfileLane`]), and each row read off
//! the replay: first off what its cells are read in alone
//! ([`Session::by_its_cells`]), and then at the node that decided it
//! ([`Session::by_its_node`]).
//!
//! - **The carrier-pair verdict** ([`Rung::CarrierVerdict`]): for a row
//!   that decided two faces one carrier, the kernel's own verdict
//!   ([`topo::boolean::carrier_pair_decided`]) run on the two cells'
//!   carriers as the replay built them, read at each cell's name. The
//!   verdict reads each kind modulo its own symmetry, so the door adds
//!   no reduction of its own.
//! - **The deciding margin's identity** ([`Rung::MarginIdentity`]): the
//!   same decision, read in the replay, zero as a polynomial in the
//!   symbols; for a traced sweep the first rung left at its heading,
//!   first that heading along the traced face's axis ([`swept_along`]);
//!   and for two faces whose parts are mated by a flag or a pivot, the two
//!   read against that pose ([`mated::against`]), before the verdict on
//!   the placed copies.
//!
//! The replay is a deferring session ([`deferred`]): it takes every
//! decision as the numeric channel takes it, so its branches are the
//! build's, and the identity tier is run only on the margins a rung
//! asks about.
//!
//! **A proof answers for the Zeros it rests on** ([`Standing`]): a closed
//! form taken because a margin read Zero marks its numbers with that
//! Zero ([`geom_core::sym::resting`]), and whichever rung proves a row,
//! every Zero the proof read must be an identity too.
//!
//! Either is a theorem for every value at which the construction takes
//! the decisions it took here (ERROR-DESIGN E12). A replay that refuses,
//! escalates or takes other decisions at the row's node proves nothing.
//!
//! **A theorem about the expression the replay saw.** A computed value
//! the kernel re-enters as a constant (`T::from_f64` of a computed
//! `f64`) is a different function of the variables than the one it came
//! from, so a proof whose expression crosses such a site can be false.
//! Each site is marked with the row that owes its fix (a
//! `// from_f64: owed(…)` marker, `scripts/gates/from-f64-allowlist.sh`),
//! and the re-valuation row (`editor-core/tests/revalue_corpus.rs`) is what
//! catches one.
//!
//! A row of the replay is the f64 row's when it was decided at the same
//! node, at the same site, as the same ordinal among that site's rows
//! there, between cells of the same names. An at-rest row is matched
//! by no ordinal (the census is not re-run): its cells are read off the
//! replay's copies by name, which stand where the f64 run's do because
//! the deferring session takes every decision as the numeric channel
//! takes it.
//!
//! **What else the session replayed changes no answer**, so a node no
//! asking row reads is left out. A variable's symbol is its document's
//! and its own id ([`crate::analysis::symbol_scope`]), an opaque value's
//! name is its node's scope and its place there
//! ([`geom_core::sym::MintScope`]), and an atom's id is a hash of what
//! it is an atom of, recorded in the session with the form that carries
//! it: none is a count over the session. What a node registers reaches
//! the nodes that read it and no other. The member budget is each cut's
//! own, and a node is charged to it whether or not the session holds the
//! node already.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use geom_brep::CarrierRelation;
use geom_core::sym::deferred;
use geom_core::sym::resting::Rests;
use geom_core::{Band, BandError, Sym, SymBudget, SymRules, Tol};
use topo::FaceKey;

use super::{
    Canceled, Component, Decided, Heading, NamedCell, Reading, Recourse, Rung, Unreplayed,
    cut::Cut, mated,
};
use crate::eval::{EvalOptions, Halted, ReadEvaluation, Underway};
use crate::names::{EntityKey, EntityRef, Entry};
use crate::node::RecipeNodeId;
use crate::program::ProfileProgram;

/// **The door's one strength**: the tier's budget, with the drive's
/// retry ladder. A margin whose form outgrows it is not proved, and
/// fails fast. Derived from the filleted box's eight mitre rows
/// (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`), the
/// largest form the door has to hold: in lowest terms their feet
/// distance reaches zero with no held half past 395 terms (78 below
/// the line) and no product past 30 810 term pairs, and at 448 terms
/// and above every row proves; at 384 and below every row freezes.
/// 512 is that size with headroom for a corner the box does not
/// exercise. Measured per row through both walks at the CI test profile
/// (opt-level 1), before the arithmetic's costs were cut: 0.58–1.07 s
/// at 512 against 0.35–0.45 s for a row that freezes at 256; the door
/// now proves each in 0.12–0.18 s. A filleted disc's supports and
/// joints prove here in 13 ms each. Over the corpus the door at 512 takes 109 s at that
/// profile against 61 s for the door at 256 before lowest terms (the
/// item's paired census).
const BUDGET: SymBudget = SymBudget {
    max_terms: 512,
    max_degree: crate::drive::DEFAULT_SYM_MAX_DEGREE,
};

/// **The replay with every variable a symbol, as one session**: the
/// door's budget ([`BUDGET`]) with the drive's retry ladder, DEFERRING
/// (a margin's form is built only where a reader asks for its
/// discharge), on `base`, the caller's environment — which binds every
/// variable a symbol or varies a box; its profile geometry is
/// elaborated in the lane, as every evaluation's is
/// ([`crate::eval::ProfileLane`]). Every
/// reader of a replay opens it here — the door (`symbols`), its census,
/// and the re-valuation instrument (`editor-core/tests/revalue_corpus.rs`,
/// its own degenerate boxes) — so the instrument reads exactly what
/// the door replays.
///
/// Deferring is what makes the replay's branches the build's (the
/// module docs): an in-band margin is taken as the numeric channel takes
/// it and discharged when a rung asks, where an eager session would
/// answer it at the decision. The memory reading that also argued for
/// it (`plate_param` eager at 4096 terms past 4.9 GB and not done at
/// 120 s, here 136 MB in 1.07 s,
/// `work/inlane/the-sym-profile-lowering-exhausts-memory-under-the-revalue-instrument.md`)
/// was taken while an eager session walked every definite margin's form
/// as well, which no session does now; it is not re-taken.
pub fn with_replay_session<R>(
    base: EvalOptions,
    f: impl FnOnce(&EvalOptions) -> R,
) -> (R, geom_core::SymCounts) {
    deferred::with_deferred_session(
        BUDGET,
        SymRules::shipped(),
        crate::drive::DEFAULT_SYM_RETRY,
        || f(&base),
    )
}

/// The scalar the door replays at: `f64` arithmetic, every variable a
/// symbol.
pub(super) type Lane = Sym<f64>;

/// **What the replay leaves of a row it does not prove**.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Left {
    /// Why.
    pub(super) replay: Unreplayed,
    /// What would prove it, no particular edit named.
    pub(super) recourse: Recourse,
    /// For two cells with an axis, the first component of one axis, one
    /// radius and one sense it did not establish.
    pub(super) component: Option<Component>,
    /// The two variables whose difference each open Zero of the row is a
    /// constant times ([`gap`]): read as one, they prove it.
    pub(super) gap: Option<[crate::VarId; 2]>,
    /// The pose a mate reads off each of the row's two faces
    /// ([`pose_kinds`]).
    pub(super) reads: [Option<crate::VarKind>; 2],
}

impl Left {
    /// A row left for `replay`, its gap and its faces unread.
    fn of((replay, recourse): (Unreplayed, Recourse)) -> Self {
        Self {
            replay,
            recourse,
            component: None,
            gap: None,
            reads: [None; 2],
        }
    }

    /// A row the replay holds no form of: nothing the door could read,
    /// so the recourse is the assertion, unless the replay ran out of
    /// member budget before it.
    pub(super) fn unread(replay: Unreplayed) -> Self {
        let recourse = match replay {
            Unreplayed::Exhausted => Recourse::MemberBudget,
            _ => Recourse::Assert,
        };
        Self::of((replay, recourse))
    }
}

/// A rung that proved a row, or what the replay leaves of it.
type Proved = Result<Rung, Left>;

/// **What a row's cells leave where they do not prove it**
/// ([`Session::by_its_cells`]), for the node that decided it to go on
/// from ([`Session::by_its_node`]): plain data, so it is kept, and the
/// verdict on the cells is not taken twice.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct FromCells {
    /// What the row is left with whatever its own margin proves: its
    /// verdict is proven on a Zero that is not, or was not read.
    settled: Option<Box<Left>>,
    /// The first component not established, of two cells with an axis.
    component: Option<Component>,
    /// The verdict's own open Zeros, as a variable edit reads them
    /// ([`gap`]): `None` where it left none, and the deciding margin's
    /// are read.
    gap: Option<Option<[crate::VarId; 2]>>,
}

#[cfg(test)]
impl FromCells {
    /// A row's cells leaving it at `component`.
    pub(super) fn left_at(component: Option<Component>) -> Self {
        Self {
            component,
            ..Self::default()
        }
    }
}

/// **A row the door answers without a replay**: what its site alone says
/// of its faces, and why it is not replayed.
pub(super) fn unread(row: &Decided, why: Unreplayed) -> Left {
    // The site alone says a pair it read is planes.
    let planes = row.site == topo::DecisionSite::PlaneLadder;
    Left {
        reads: [planes.then_some(crate::VarKind::Plane); 2],
        ..Left::unread(why)
    }
}

/// **The door's replay session**: what the rows ask is replayed cut by
/// cut ([`super::cut`]), each node served to the next cut that holds it.
///
/// A served node is the document's node as it is written now, since every
/// cut of one session is cut from one document: the memo compares its
/// keys within a run, and what is kept from run to run is compared as it
/// is written ([`super::kept`]).
pub(super) struct Session<'s> {
    opts: &'s EvalOptions,
    /// The band it decides at.
    band: Result<Band, BandError>,
    tol: Tol,
    cancel: &'s crate::CancelToken,
    /// The last replay, which remembers those before it.
    last: RefCell<Option<Last>>,
}

/// A session's last replay.
struct Last {
    /// The cut it is of.
    cut: Arc<Cut>,
    /// What was asked for.
    readers: BTreeSet<RecipeNodeId>,
    replay: Rc<Replay>,
}

/// **A replay of what some rows read**, which may have run out of its
/// member budget before some of it.
pub(super) struct Replay(Result<ReadEvaluation<Lane>, Underway<Lane>>);

impl Replay {
    /// `ran`, which as a memo holds what `before`, the replay it was
    /// served from, does beside its own.
    ///
    /// # Errors
    ///
    /// [`Canceled`] for a run that was.
    fn of(
        ran: Result<ReadEvaluation<Lane>, Underway<Lane>>,
        before: Option<&Self>,
    ) -> Result<Self, Canceled> {
        match ran {
            Ok(ev) => Ok(Self(Ok(match before {
                Some(before) => ev.remembering(before.prior()),
                None => ev,
            }))),
            Err(run) if matches!(run.halted(), Some(Halted::Exhausted { .. })) => {
                Ok(Self(Err(run)))
            }
            Err(_) => Err(Canceled),
        }
    }

    /// `read` over what the replay holds of `readers` and what they read;
    /// `None` where it ran out before one of them.
    fn over<R>(
        &self,
        readers: &[RecipeNodeId],
        read: impl FnOnce(&ReadEvaluation<Lane>) -> R,
    ) -> Option<R> {
        match &self.0 {
            Ok(ev) => Some(read(ev)),
            Err(run) => run.reads(readers).ok().map(|ev| read(&ev)),
        }
    }

    /// The replay, for a later one to be served from.
    fn prior(&self) -> &dyn crate::PriorRun<Lane> {
        match &self.0 {
            Ok(ev) => ev,
            Err(run) => run,
        }
    }
}

/// **`then` run with the door's session open** ([`with_replay_session`]),
/// for cuts of `doc`, each held to `stop`'s budgets.
///
/// Every variable of `doc`, and of each of `parts`, and every length of a
/// table that a size reads, is made a symbol
/// first and in the order of its ids, so the order two of them stand in
/// is the same whichever rows are asked. A symbol the session
/// has not seen makes it forget the forms it has built, so a cut that
/// brought the first of one would have every form of the cuts before it
/// built again. No proof reads one that its cut does not hold.
pub(super) fn in_session<'p, R>(
    doc: &crate::ProfileDoc,
    parts: impl Iterator<Item = (&'p crate::DocRef, &'p crate::ProfileDoc)>,
    tol: Tol,
    stop: &crate::Stop,
    then: impl FnOnce(&Session<'_>) -> R,
) -> R {
    let symbols = stop.options(EvalOptions {
        symbols: true,
        ..EvalOptions::default()
    });
    with_replay_session(symbols, |opts| {
        let own = core::iter::once((crate::analysis::symbol_scope(doc.id(), None), doc));
        let parts = parts.map(|(part, doc)| {
            (
                crate::analysis::symbol_scope(doc.id(), Some(&part.pin)),
                doc,
            )
        });
        for (scope, doc) in own.chain(parts) {
            for (var, free) in doc.free_vars() {
                if let crate::FreeVar::Continuous { .. } = free {
                    // Refused only by a lane that carries no axis, which
                    // this one does, and each cut's own replay would say
                    // so.
                    let _ = <Lane as crate::analysis::AxisScalar>::axis_of_in(scope, var, 0.0, 0.0);
                }
            }
            for row in doc.row_lengths() {
                let _ = <Lane as crate::analysis::AxisScalar>::symbol(row.symbol_in(scope));
            }
        }
        then(&Session {
            opts,
            band: Band::linear(tol),
            tol,
            cancel: &stop.cancel,
            last: RefCell::new(None),
        })
    })
    .0
}

impl Session<'_> {
    /// `cut`, replayed as far as `readers` and what they read, its parts
    /// resolved through `resolver`. No more is replayed for a row than it
    /// asks, though an earlier row asked more: the member budget is
    /// charged for what is asked, and is the row's own.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    fn replay(
        &self,
        cut: &Arc<Cut>,
        readers: BTreeSet<RecipeNodeId>,
        resolver: Option<Arc<dyn crate::part::PartResolver>>,
    ) -> Result<Rc<Replay>, Canceled> {
        if let Some(last) = &*self.last.borrow()
            && Arc::ptr_eq(&last.cut, cut)
            && readers == last.readers
        {
            return Ok(Rc::clone(&last.replay));
        }
        let before = self.last.take();
        let before = before.as_ref().map(|last| &*last.replay);
        let asked: Vec<RecipeNodeId> = readers.iter().copied().collect();
        let opts = EvalOptions {
            resolver,
            ..self.opts.clone()
        };
        let ran = crate::eval::evaluate_reads::<Lane>(
            cut.doc(),
            &asked,
            before.map(Replay::prior),
            self.cancel,
            &opts,
            self.tol,
        );
        let replay = Rc::new(Replay::of(ran, before)?);
        *self.last.borrow_mut() = Some(Last {
            cut: Arc::clone(cut),
            readers,
            replay: Rc::clone(&replay),
        });
        Ok(replay)
    }

    /// **Whether what `row`'s cells are read in proves it**: the rung
    /// that does, or what they leave the node that decided it, which is
    /// to be asked ([`Self::by_its_node`]). Asked of a row the first rung
    /// leaves, whose node stands on no part.
    ///
    /// Both rungs are read off the bodies the cells came in through, so
    /// the operation that decided the row is not replayed.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn by_its_cells(
        &self,
        cut: &Arc<Cut>,
        row: &Decided,
        read: &Reading,
    ) -> Result<Result<Rung, FromCells>, Canceled> {
        // Neither rung reads any other row.
        let one = matches!(
            row.relation,
            topo::Relation::SameOriented | topo::Relation::SameOpposite
        );
        if read.heading.is_none() && !one {
            return Ok(Err(FromCells::default()));
        }
        let readers = cells_read(cut.doc(), row, read).into_iter().collect();
        let replay = self.replay(cut, readers, None)?;
        Ok(self.read_cells((cut.doc(), &replay), row, read))
    }

    /// [`Self::by_its_cells`], read off `replay`. One that ran out before
    /// the cells leaves nothing of them, and the node is asked.
    fn read_cells(
        &self,
        (doc, replay): (&crate::ProfileDoc, &Replay),
        row: &Decided,
        read: &Reading,
    ) -> Result<Rung, FromCells> {
        replay
            .over(&cells_read(doc, row, read), |ev| {
                self.cells_prove((doc, ev), row, read)
            })
            .unwrap_or_else(|| Err(FromCells::default()))
    }

    /// [`Self::by_its_cells`], read off `ev`.
    fn cells_prove(
        &self,
        (doc, ev): (&crate::ProfileDoc, &ReadEvaluation<Lane>),
        row: &Decided,
        read: &Reading,
    ) -> Result<Rung, FromCells> {
        // A run whose tolerance makes no band takes no decision.
        let Ok(band) = self.band else {
            return Err(FromCells::default());
        };
        // The document's own Zeros: each mark is read off the bodies this
        // replay built.
        let standing = Standing::of((doc, ev), row, pose_kinds(ev, row));
        if read
            .heading
            .and_then(|heading| {
                swept_along(doc, ev, heading, pair_arm(ev, row, band)?, band, self.tol)
            })
            .is_some_and(|read| standing.settle(read).is_ok())
        {
            return Ok(Rung::MarginIdentity);
        }
        let settled = |left| FromCells {
            settled: Some(Box::new(left)),
            ..FromCells::default()
        };
        let read_gap = |read: Option<Rests>| read.and_then(|read| gap(doc, read));
        let shown = against(ev, row, read, &standing, band, self.tol);
        if shown == Some(mated::Against::Plane) {
            return Ok(Rung::MarginIdentity);
        }
        match carrier_verdict(ev, row, band, axis_stated(read, shown)) {
            Some(Ok(read)) => match standing.settle(read) {
                Ok(()) => Ok(Rung::CarrierVerdict),
                Err(left) => Err(settled(left)),
            },
            Some(Err(CarrierFail::Frame)) => Err(settled(Left {
                reads: standing.reads,
                ..Left::unread(Unreplayed::Frame)
            })),
            Some(Err(CarrierFail::Left(component, _, read))) => Err(FromCells {
                component: Some(component),
                gap: Some(read_gap(read)),
                ..FromCells::default()
            }),
            Some(Err(CarrierFail::Undischarged(_, Some(ball)))) => Err(FromCells {
                gap: Some(read_gap(Some(ball))),
                ..FromCells::default()
            }),
            Some(Err(CarrierFail::Undischarged(_, None))) | None => Err(FromCells::default()),
        }
    }

    /// **Whether `row`'s own margin proves it**, read at the node that
    /// decided it, for a row its cells leave with `cells`: the rung that
    /// does, or what the replay leaves of the row. `at` is its ordinal
    /// among `node`'s rows at its site.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn by_its_node(
        &self,
        cut: &Arc<Cut>,
        at: (RecipeNodeId, &Decided, usize),
        cells: &FromCells,
    ) -> Result<Proved, Canceled> {
        let readers = reads_of(cut.doc(), at.0, at.1).into_iter().collect();
        let replay = self.replay(cut, readers, None)?;
        at_node((cut.doc(), &replay), at, cells, self.cancel)
    }

    /// **The carrier verdict on an at-rest row's two copies**, or the two
    /// read against the pose the mates make one, the copies' parts resolved
    /// through `resolver`: the census is not re-run, so nothing else is
    /// read of it.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn by_its_copies(
        &self,
        cut: &Arc<Cut>,
        row: &Decided,
        read: &Reading,
        resolver: Option<Arc<dyn crate::part::PartResolver>>,
    ) -> Result<Proved, Canceled> {
        let readers = cells_read(cut.doc(), row, read);
        let replay = self.replay(cut, readers.iter().copied().collect(), resolver)?;
        if self.cancel.is_canceled() {
            return Err(Canceled);
        }
        let proven = replay.over(&readers, |ev| {
            prove_at_rest((cut.doc(), ev), row, read, (self.band, self.tol))
        });
        Ok(proven.unwrap_or_else(|| Err(Left::unread(Unreplayed::Exhausted))))
    }

    /// `doc`, a cut with an edit made, replayed as far as `readers` and
    /// what they read, served what `held`, an earlier such replay of it,
    /// holds, or else what this session replayed.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn edited(
        &self,
        doc: &crate::ProfileDoc,
        readers: &[RecipeNodeId],
        held: Option<&Replay>,
        resolver: Option<Arc<dyn crate::part::PartResolver>>,
    ) -> Result<Replay, Canceled> {
        let last = self.last.borrow();
        let before = held.or(last.as_ref().map(|last| &*last.replay));
        let opts = EvalOptions {
            resolver,
            ..self.opts.clone()
        };
        let ran = crate::eval::evaluate_reads(
            doc,
            readers,
            before.map(Replay::prior),
            self.cancel,
            &opts,
            self.tol,
        );
        Replay::of(ran, before)
    }

    /// Whether `replay` proves `row` off its two cells alone
    /// ([`Self::by_its_cells`]), and what they leave where it does not;
    /// `None` for a row no replay is read for ([`asks`]).
    pub(super) fn proves_by_its_cells(
        &self,
        (doc, replay): (&crate::ProfileDoc, &Replay),
        (node, row): (RecipeNodeId, &Decided),
        read: &Reading,
    ) -> Option<Result<Rung, FromCells>> {
        asks(doc, node, row).then(|| self.read_cells((doc, replay), row, read))
    }

    /// **Whether `replay` proves a row its cells leave with `cells`** at
    /// the node that decided it, as [`Self::by_its_node`] would.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn proves(
        &self,
        (doc, replay): (&crate::ProfileDoc, &Replay),
        at: (RecipeNodeId, &Decided, usize),
        cells: &FromCells,
    ) -> Result<bool, Canceled> {
        Ok(at_node((doc, replay), at, cells, self.cancel)?.is_ok())
    }
}

/// [`prove_at_node`] over `replay`, which leaves the row unread where it
/// ran out before what the row reads.
fn at_node(
    (doc, replay): (&crate::ProfileDoc, &Replay),
    at: (RecipeNodeId, &Decided, usize),
    cells: &FromCells,
    cancel: &crate::CancelToken,
) -> Result<Proved, Canceled> {
    let proven = replay.over(&reads_of(doc, at.0, at.1), |ev| {
        prove_at_node((doc, ev), at, cells, cancel)
    });
    proven.unwrap_or_else(|| Ok(Err(Left::unread(Unreplayed::Exhausted))))
}

/// Whether the door reads `row` off a replay: an at-rest row of placed
/// copies' faces, and any other row whose node stands on no part.
fn asks(doc: &crate::doc::Doc<ProfileProgram>, node: RecipeNodeId, row: &Decided) -> bool {
    if row.site == topo::DecisionSite::CensusAtRest {
        reads_copies(row)
    } else {
        !stands_on_a_part(doc, node)
    }
}

/// **Every node a proof of `row` reads**: the operations its cells were
/// taken in through and, for any row but an at-rest one, the node that
/// decided it. A run of those evaluates what they read in turn ([`crate::eval::evaluate_reads`]),
/// and a read of any other node stops the door
/// ([`ReadEvaluation::table`] and its siblings).
///
/// An at-rest row is read off its two copies alone, never at the node it
/// stands under: the first copy's placement, which reads nothing of the
/// second's, or a `⊔`, which reads every member. The heading's extrude and
/// profile are asked for with the cells ([`Session::by_its_cells`]).
pub(super) fn reads_of(
    doc: &crate::doc::Doc<ProfileProgram>,
    node: RecipeNodeId,
    row: &Decided,
) -> Vec<RecipeNodeId> {
    (row.site != topo::DecisionSite::CensusAtRest)
        .then_some(node)
        .into_iter()
        .chain(cells_of(doc, row))
        .collect()
}

/// What the cells' own rungs read of `row` ([`Session::by_its_cells`]).
pub(super) fn cells_read(
    doc: &crate::doc::Doc<ProfileProgram>,
    row: &Decided,
    read: &Reading,
) -> Vec<RecipeNodeId> {
    let mut readers = cells_of(doc, row);
    // Each is a cell's own node or upstream of it, and is asked for by name
    // because the proof reads it.
    readers.extend(read.reads(doc));
    readers
}

/// The operations `row`'s cells were taken in through.
pub(super) fn cells_of(doc: &crate::doc::Doc<ProfileProgram>, row: &Decided) -> Vec<RecipeNodeId> {
    row.cells
        .iter()
        .flat_map(|cell| match cell {
            NamedCell::Entity { input, .. } | NamedCell::Tool { input, .. } => {
                doc.port_reaches(*input)
            }
            NamedCell::Piece { profile, .. } => vec![*profile],
        })
        .collect()
}

/// **Whether a row is read off placed copies**: an at-rest census row
/// the carrier verdict reads, two faces decided one carrier. The census
/// is not re-run, so any other at-rest row has no form the replay
/// builds ([`Unreplayed::NotReplayed`]).
pub(super) fn reads_copies(row: &Decided) -> bool {
    row.site == topo::DecisionSite::CensusAtRest
        && matches!(
            row.relation,
            topo::Relation::SameOriented | topo::Relation::SameOpposite
        )
        && matches!(row.cells.as_slice(), [a, b] if [a, b].iter().all(|cell| matches!(
            cell,
            NamedCell::Entity { name, .. } if name.kind == crate::names::EntityKind::Face
        )))
}

/// **Whether `node` stands on a part**: it, or a node upstream of it,
/// instances one.
pub(super) fn stands_on_a_part(doc: &crate::doc::Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![node];
    while let Some(at) = stack.pop() {
        if !seen.insert(at) {
            continue;
        }
        if matches!(doc.node(at), Some(crate::Node::InstantiatePart { .. })) {
            return true;
        }
        stack.extend(doc.upstream(at));
    }
    false
}

/// The carrier verdict on an at-rest row's copies
/// ([`Session::by_its_copies`]).
fn prove_at_rest(
    (doc, ev): (&crate::doc::Doc<ProfileProgram>, &ReadEvaluation<Lane>),
    row: &Decided,
    read: &Reading,
    (band, tol): (Result<Band, BandError>, Tol),
) -> Proved {
    let reads = pose_kinds(ev, row);
    let left = |why| {
        Err(Left {
            reads,
            ..Left::unread(why)
        })
    };
    let standing = Standing::of((doc, ev), row, reads);
    if let Some(why) = at_rest_unbuilt(ev, row) {
        return left(why);
    }
    // A run whose tolerance makes no band takes no decision.
    let Ok(band) = band else {
        return left(Unreplayed::Refused);
    };
    let shown = against(ev, row, read, &standing, band, tol);
    if shown == Some(mated::Against::Plane) {
        return Ok(Rung::MarginIdentity);
    }
    match carrier_verdict(ev, row, band, axis_stated(read, shown)) {
        Some(Ok(read)) => standing.settle(read).map(|()| Rung::CarrierVerdict),
        Some(Err(CarrierFail::Undischarged(why, ball))) => {
            Err(standing.open(numeric(why), None, ball))
        }
        Some(Err(CarrierFail::Left(component, why, read))) => {
            Err(standing.open(unestablished(why), Some(component), read))
        }
        Some(Err(CarrierFail::Frame)) => left(Unreplayed::Frame),
        None => left(Unreplayed::OtherDecisions),
    }
}

/// The margin that decided a row, read at its node
/// ([`Session::by_its_node`]). Canceled before it discharges it.
fn prove_at_node(
    (doc, ev): (&crate::doc::Doc<ProfileProgram>, &ReadEvaluation<Lane>),
    (node, row, at): (RecipeNodeId, &Decided, usize),
    cells: &FromCells,
    cancel: &crate::CancelToken,
) -> Result<Proved, Canceled> {
    if cancel.is_canceled() {
        return Err(Canceled);
    }
    let reads = pose_kinds(ev, row);
    let left = |why| {
        Ok(Err(Left {
            reads,
            ..Left::unread(why)
        }))
    };
    // A family's rows are its members', in member order, as a value's
    // are its own.
    let Some(coincidences) = ev.coincidences(node) else {
        return left(why_no_value(ev, node));
    };
    let Some(replayed) = coincidences
        .iter()
        .filter(|r| r.site == row.site)
        .nth(at)
        .filter(|r| r.cells == row.cells && r.relation == row.relation)
    else {
        return left(Unreplayed::OtherDecisions);
    };
    if let Some(left) = &cells.settled {
        return Ok(Err(Left::clone(left)));
    }
    let standing = Standing::of((doc, ev), row, reads);
    let deciding = Rests::on(replayed.margin);
    Ok(match deferred::discharge_or_why(replayed.margin) {
        Ok(()) => standing.settle(deciding).map(|()| Rung::MarginIdentity),
        Err(why) => Err(Left {
            component: cells.component,
            gap: cells.gap.unwrap_or_else(|| gap(doc, deciding)),
            reads,
            ..Left::of(numeric(why))
        }),
    })
}

/// **What a row is left with where a proof of it is not whole**, read
/// once for every rung.
struct Standing<'a> {
    doc: &'a crate::doc::Doc<ProfileProgram>,
    /// The Zeros the radii rest on, of a row that decides two cylinders
    /// one; `None` for any other row.
    radii: Option<Rests>,
    reads: [Option<crate::VarKind>; 2],
}

impl<'a> Standing<'a> {
    fn of(
        (doc, ev): (&'a crate::doc::Doc<ProfileProgram>, &ReadEvaluation<Lane>),
        row: &Decided,
        reads: [Option<crate::VarKind>; 2],
    ) -> Self {
        let radius = |cell| {
            let (body, face) = face_of(ev, cell)?;
            match body.body().face_surface(face).ok()? {
                geom::Surface::Cylinder { radius, .. } => Some(radius.get().rests()),
                _ => None,
            }
        };
        let radii = match (row.relation, row.cells.as_slice()) {
            (topo::Relation::SameOriented | topo::Relation::SameOpposite, [a, b]) => {
                radius(a).zip(radius(b)).map(|(a, b)| a.and(b))
            }
            _ => None,
        };
        Self { doc, radii, reads }
    }

    /// **The one conjunction every rung passes**: whether each Zero the
    /// proof `read` is an identity; what the row is left where one is
    /// not. A Zero a surface's form was chosen on marks the numbers it
    /// gave the surface, and a verdict that two surfaces are one reads
    /// every number that places either, so `read` holds each of them.
    /// Two cylinders are left their radius where a radius rests on the
    /// Zero, which a wall's other end does not share, else their axis.
    fn settle(&self, read: Rests) -> Result<(), Left> {
        deferred::rests_or_why(read).map_err(|why| {
            let component = self.radii.map(|radii| match deferred::rests_or_why(radii) {
                Err(_) => Component::Radius,
                Ok(()) => Component::Axis,
            });
            self.open(numeric(why), component, Some(read))
        })
    }

    /// The row left open: its first component `component`, and the edit
    /// that closes every Zero of `residual` at once, where they are one
    /// pair's difference ([`gap`]); `None` where the row's residual was
    /// not read whole.
    fn open(
        &self,
        why: (Unreplayed, Recourse),
        component: Option<Component>,
        residual: Option<Rests>,
    ) -> Left {
        Left {
            component,
            gap: residual.and_then(|read| gap(self.doc, read)),
            reads: self.reads,
            ..Left::of(why)
        }
    }
}

/// **The two variables every open Zero of `rests` is the difference
/// of**: where each one's form is a constant times the difference of one
/// pair of symbols ([`deferred::difference_of_two_symbols`]), each a
/// free variable of `doc` ([`crate::analysis::symbol_in`]), the two of
/// one kind. Their values are equal: each binds its value plus its
/// symbol ([`crate::analysis::var_env_symbolic`]), so the two values
/// cancelled in the form. `None` for any other set.
fn gap(doc: &crate::doc::Doc<ProfileProgram>, rests: Rests) -> Option<[crate::VarId; 2]> {
    let [a, b] = deferred::difference_of_two_symbols(rests)?;
    let scope = crate::analysis::symbol_scope(doc.id(), None);
    let var = |symbol| {
        doc.free_vars()
            .map(|(id, _)| id)
            .find(|&id| crate::analysis::symbol_in(scope, id) == symbol)
    };
    let (a, b) = (var(a)?, var(b)?);
    let kind = |v| doc.var(v).map(|held| held.kind());
    (kind(a)? == kind(b)?).then_some([a, b])
}

/// **The pose a mate reads off each of a row's two faces**: the plane of
/// a planar face, the axis of a face whose carrier has one
/// ([`topo::readback::face_carrier_kind`]). `None` for a face with
/// neither, a cell that is no face, and one the replay did not build.
fn pose_kinds(ev: &ReadEvaluation<Lane>, row: &Decided) -> [Option<crate::VarKind>; 2] {
    use crate::VarKind::{Axis, Plane};
    let kind = |cell| {
        let (body, face) = face_of(ev, cell)?;
        let kind = topo::readback::face_carrier_kind(body.body(), face).ok()?;
        let carrier = crate::pose::Carrier::Surface(kind);
        [Plane, Axis].into_iter().find(|&pose| carrier.has(pose))
    };
    match row.cells.as_slice() {
        [a, b] => [kind(a), kind(b)],
        _ => [None; 2],
    }
}

geom_core::decisions! {
    /// **What the replay decides of its own**, each Zero in the symbols.
    pub enum ReplayRead {
        /// A traced sweep's heading off its traced face's axis
        /// ([`swept_along`]).
        SweptAlong,
        /// [`one_cylinder`]'s second axis's offset at the foot of the
        /// pair's extent.
        OneCylinder,
        /// The difference of [`one_cylinder`]'s radii.
        OneCylinderRadius,
        /// [`one_cylinder`]'s axis parallelism: the axes' tilt
        /// `|da × db|`, levered at the pair's reach.
        OneCylinderAxis,
        /// What differs between a row's two carriers, each read against
        /// the pose the mates make one ([`mated::against`]).
        AgainstAMatedPose,
    }
}

/// **The Zeros that show a traced sweep runs along the face its piece
/// leaves**, the heading the trace statement leaves to the replay
/// ([`super::Traced::HeadingUnread`]): the face, read as the profile
/// reads it through its decided frame
/// ([`ReadEvaluation::traced_faces_of`]), on a cylinder whose axis,
/// carried into the sketch's coordinates, has no component across the
/// extrude's translation there ([`crate::extrude_translation`]): the
/// axis's height above the sketch times what the extrude leans by per
/// unit of its depth is all it leans by itself.
/// Both components are decided Zero and discharged by the tier, so the
/// heading is the axis as a polynomial identity in the symbols: a
/// profile on a cap of the face's own extrude, whose normal and whose
/// wall's generator are both that extrude's heading. The two together
/// are no shorter than the sine of the angle between the axis and the
/// heading. Each is levered at `arm`, the reach of the two faces the row
/// decided ([`pair_arm`]), which a tilt of the sweep turns its wall
/// across. A face on any other carrier, or one the replay does not read,
/// is not shown so: `None`.
fn swept_along(
    doc: &crate::doc::Doc<ProfileProgram>,
    ev: &ReadEvaluation<Lane>,
    heading: Heading,
    arm: geom_core::Lever<Lane>,
    band: Band,
    tol: Tol,
) -> Option<Rests> {
    let Some(Ok(faces)) = ev.traced_faces_of(doc, heading.profile, tol) else {
        return None;
    };
    let axis = faces.get(heading.face).and_then(axis_in_sketch)?;
    let env = crate::analysis::var_env_symbolic::<Lane, _>(doc).ok()?;
    let by = crate::extrude_translation(doc.node(heading.sweep)?, &env)?;
    let across = [
        axis.x - axis.z * (by.x / by.z),
        axis.y - axis.z * (by.y / by.z),
    ];
    let reach = longest(arm);
    let zero = |component: Lane| {
        let margin = geom_core::Margin::levered_at(component, reach);
        identically_zero(ReplayRead::SweptAlong, margin, band)
    };
    let [x, y] = across;
    Some(zero(x)?.and(zero(y)?))
}

/// **The arm a row's angular datum is levered at**: the reach of the
/// ball enclosing its two faces as the replay built them, read in the
/// frame the row's verdict is decided in, the arm the kernel's ladder
/// levers the pair's tilt at ([`topo::boolean::carrier_pair_arm`]).
/// `None` where a cell is no face the replay built, or the pair's
/// extent does not read.
fn pair_arm(
    ev: &ReadEvaluation<Lane>,
    row: &Decided,
    band: Band,
) -> Option<geom_core::Lever<Lane>> {
    let [a, b] = row.cells.as_slice() else {
        return None;
    };
    let ((a, fa), (b, fb)) = (face_of(ev, a)?, face_of(ev, b)?);
    let computing = crate::eval::Framed::computing_among([a, b])?;
    let (a_at, b_at) = (computing.seat(a).ok()?, computing.seat(b).ok()?);
    topo::boolean::carrier_pair_arm((a_at, fa), (b_at, fb), band).ok()
}

/// **`row`'s two faces read against the poses the mates make one**
/// ([`mated::against`]), angles levered at the faces' own reach, as
/// [`swept_along`]'s are. A reading that rests on a Zero which `standing`
/// does not settle shows nothing.
fn against(
    ev: &ReadEvaluation<Lane>,
    row: &Decided,
    read: &Reading,
    standing: &Standing<'_>,
    band: Band,
    tol: Tol,
) -> Option<mated::Against> {
    if read.mated.is_empty() {
        return None;
    }
    let reach = longest(pair_arm(ev, row, band)?);
    let settles = |rests| standing.settle(rests).is_ok();
    mated::against(
        ev,
        standing.doc,
        row,
        &read.mated,
        (reach, band),
        settles,
        tol,
    )
}

/// Whether a row's two axes are one apart from the replay's reading of the
/// two: by the mates, or as both are the axis of one mated pose.
fn axis_stated(read: &Reading, shown: Option<mated::Against>) -> bool {
    read.axis || shown == Some(mated::Against::Axis)
}

/// The Zero `margin` is where it is decided one and shown identically so;
/// `None` for any other.
pub(super) fn identically_zero<A: geom_core::predicate::MarginTerms>(
    name: ReplayRead,
    margin: geom_core::Margin<Lane, A>,
    band: Band,
) -> Option<Rests> {
    geom_core::k_stats::decide_reported(name, margin, band)
        .ok()
        .filter(|d| deferred::discharge(d.margin))
        .map(|d| Rests::on(d.margin))
}

/// **`arm` by its upper end**, for a Zero that the tier is asked to prove.
fn longest(arm: geom_core::Lever<Lane>) -> geom_core::Lever<f64> {
    // Unsourced lever: the pair's reach (`carrier_pair_arm`) by its upper
    // end, a bound that the margin carries. A Zero is claimed at the reach's
    // longest, and the component's own identity is what the tier proves: a
    // form that is zero stays zero under any factor.
    geom_core::Lever::unsourced(geom_core::interval::certified_hi(arm.length()))
}

/// A traced face's axis, where it is on a cylinder, carried into the
/// sketch's coordinates; `None` on any other carrier.
fn axis_in_sketch(face: &crate::trace::TracedFace<Lane>) -> Option<geom_core::Vec3<Lane>> {
    match &face.surface {
        Ok(geom::Surface::Cylinder { frame, .. }) => {
            Some(face.body_to_sketch.transform_vec(frame.axis()))
        }
        _ => None,
    }
}

/// A form the tier read and did not discharge: a coincidence of values
/// as far as the door can tell, its recourse one construction where the
/// tier read the form whole, the budget where the form outgrew it, and
/// the assertion where it keeps a value computed apart from the
/// variables, which no construction of them exposes. One that keeps a
/// place, a number the code chose, was read at that choice: it is no
/// coincidence to assert, and the advice is one construction, so that
/// the residual can be read without going through a chosen number
/// (advice, not a certificate that it will).
fn numeric(why: deferred::Undischarged) -> (Unreplayed, Recourse) {
    (
        Unreplayed::Numeric,
        match why {
            deferred::Undischarged::KeepsAPlace => Recourse::OneConstruction,
            deferred::Undischarged::KeepsAnOpaqueAtom => Recourse::Assert,
            deferred::Undischarged::OverTheBudget => Recourse::Budget,
            deferred::Undischarged::Otherwise => Recourse::OneConstruction,
        },
    )
}

/// **Why the replay built no copy an at-rest row's cell is in**: its
/// placement, or what that reads, refused, or it stands on a part the
/// replay resolves none for; a cell of no operation's output is a
/// refusal. `None` where every cell's copy was built.
fn at_rest_unbuilt(ev: &ReadEvaluation<Lane>, row: &Decided) -> Option<Unreplayed> {
    row.cells.iter().find_map(|cell| match cell {
        NamedCell::Entity { input, .. } => ev.table(*input).is_none().then(|| {
            ev.read_port(*input)
                .map_or(Unreplayed::Refused, |(at, _)| why_no_value(ev, at))
        }),
        NamedCell::Tool { .. } | NamedCell::Piece { .. } => None,
    })
}

/// Why the replay holds no value at `node`: a part it does not resolve
/// where that is what failed there or upstream, else a refusal.
fn why_no_value(ev: &ReadEvaluation<Lane>, node: RecipeNodeId) -> Unreplayed {
    match ev.node_error(node).map(|e| &e.kind) {
        Some(crate::eval::NodeErrorKind::Part {
            fault: crate::eval::PartFault::NoResolver,
            ..
        }) => Unreplayed::ThroughAPart,
        _ => Unreplayed::Refused,
    }
}

/// Why a carrier verdict the replay reads is not proven.
#[derive(Debug)]
enum CarrierFail {
    /// The Zero that would prove it ([`carrier_verdict`]) is not
    /// discharged, for this reason; and, where a ball enclosing the faces
    /// answers ([`topo::boolean::seated_carriers_over_ball`]), what the
    /// verdict over it stands on, itself not discharged.
    Undischarged(deferred::Undischarged, Option<Rests>),
    /// One cell's body could not be read into the other's frame.
    Frame,
    /// Two cylinders, read as one axis, one radius and one sense
    /// ([`one_cylinder`]): this component, the first, is not established,
    /// for this reason; and what all of them stand on, `None` where one
    /// was not read or no Zero would establish it.
    Left(Component, Unestablished, Option<Rests>),
}

/// Why [`one_cylinder`] did not establish a component.
#[derive(Clone, Debug, PartialEq)]
enum Unestablished {
    /// Its Zero is not discharged, or its datum is not Zero.
    Undischarged(deferred::Undischarged),
    /// The two faces' extent, which the axes' data are read over, does
    /// not read ([`topo::boolean::cylinder_pair_data`]), for the pair
    /// door's own reason.
    ExtentUnread(topo::boolean::PairUnread),
}

/// What a component [`one_cylinder`] did not establish leaves the row:
/// a coincidence of values ([`numeric`]), or the extent the axes' data
/// are read over unread, with its reason.
fn unestablished(why: Unestablished) -> (Unreplayed, Recourse) {
    match why {
        Unestablished::Undischarged(why) => numeric(why),
        Unestablished::ExtentUnread(unread) => (Unreplayed::Extent(unread), Recourse::Assert),
    }
}

/// **The kernel's carrier-pair verdict on the row's two cells**, where
/// the row decided two faces one carrier: the Zeros it stands on, its own
/// margin's proven, or why the first that is not keeps, or that one cell
/// could not be read into the frame the verdict is decided in; `None`
/// where the replay reads no such verdict (not two faces, a face it did
/// not build, or another relation decided). A meeting of cells at a
/// point is read by the margin that decided it, which the replay
/// computes from the cells' symbolic carriers ([`Rung::MarginIdentity`]).
///
/// The margin proven is the one over the ball enclosing the two faces
/// ([`topo::boolean::seated_carriers_over_ball`]) wherever that ball
/// decides the same relation. It proves the row because it is made of the
/// carriers' own data (two planes' normals and offset, two spheres'
/// centres and radii), so where it is zero in the symbols the two carriers
/// are one surface everywhere, at whatever reach the ball has, and so over
/// both faces. The faces' own margin is a range over their covers, which
/// can be an identity only where those data are, so beside a ball it is not
/// asked: where it is no identity, the tier's expansion of it is most of
/// what the door costs on a document of many pairs. It is asked where no
/// ball answers (a cylinder, a kind outside the ladder's inventory, a ball
/// in band), and for a row at rest whose ball does not discharge. Such a
/// row has no replayed margin that decided it, so what it tells its reader
/// is this verdict's reason, and the ball's can be the budget where the
/// faces' is read whole and is not zero, which no budget would prove.
///
/// Two cylinders are also read by their axis and the numbers a rigid
/// motion keeps ([`one_cylinder`]), the axis as the mates state it
/// where `stated` ([`axis_stated`]; `[placement.placement]`: the
/// door "reads by what its mates state and replays where they state
/// nothing"), so not as the fold builds it. Either reading proves the row.
fn carrier_verdict(
    ev: &ReadEvaluation<Lane>,
    row: &Decided,
    band: Band,
    stated: bool,
) -> Option<Result<Rests, CarrierFail>> {
    let wanted = match row.relation {
        topo::Relation::SameOriented => CarrierRelation::SameOriented,
        topo::Relation::SameOpposite => CarrierRelation::SameOpposite,
        _ => return None,
    };
    let [a, b] = row.cells.as_slice() else {
        return None;
    };
    let ((a, fa), (b, fb)) = (face_of(ev, a)?, face_of(ev, b)?);
    // Decided in the frame `[placement.frame]` conditions on (the cell
    // in its space's coordinates, else the first), each face read off its
    // own body and the other's data through their relative motion.
    let computing = crate::eval::Framed::computing_among([a, b])?;
    let (Ok(a_in), Ok(b_in)) = (computing.seat(a), computing.seat(b)) else {
        return Some(Err(CarrierFail::Frame));
    };
    let over_ball = || match topo::boolean::seated_carriers_over_ball((a_in, fa), (b_in, fb), band)
    {
        Ok(Some(Ok(geom_brep::CarrierVerdict::Holds { relation, margin })))
            if relation == wanted =>
        {
            Some(margin)
        }
        _ => None,
    };
    let at_rest = row.site == topo::DecisionSite::CensusAtRest;
    // The ball's margin is also the residual a variable edit is read from.
    // A margin not discharged is no proof, so a row an operation decided
    // goes on to its deciding margin ([`Rung::MarginIdentity`]).
    let kernel = || match topo::boolean::seated_pair_decided((a_in, fa), (b_in, fb), band) {
        Ok(Ok(topo::boolean::PairVerdict::One(verdict))) if verdict.relation() == wanted => {
            let ball = over_ball().map(|ball| (Rests::on(ball), deferred::discharge_or_why(ball)));
            Some(match ball {
                Some((ball, Ok(()))) => Ok(ball),
                Some((ball, Err(why))) if !at_rest => {
                    Err(CarrierFail::Undischarged(why, Some(ball)))
                }
                ball => deferred::discharge_or_why(verdict.margin())
                    .map(|()| Rests::on(verdict.margin()))
                    .map_err(|why| CarrierFail::Undischarged(why, ball.map(|(ball, _)| ball))),
            })
        }
        _ => None,
    };
    match one_cylinder((a_in, fa), (b_in, fb), wanted, band, stated) {
        None => kernel(),
        Some(Ok(read)) => Some(Ok(read)),
        Some(Err(left)) => match kernel() {
            Some(Ok(read)) => Some(Ok(read)),
            _ => Some(Err(left)),
        },
    }
}

/// **Two faces on cylinders, read as one axis, one radius and one
/// sense**: the axis as stated where `stated`, else the two axes one
/// line in the symbols; the radii's difference zero in the symbols (one
/// `Length` read twice); the material sides' bits giving `wanted`. The
/// Zeros the components stand on, or the first component not established,
/// why, and those Zeros where all were read; `None` where either face is
/// not on a cylinder. That each wall is a cylinder at all is the Zero
/// its radius is marked with, so the radii read it however the axis is.
///
/// Where the axis is decided, its tilt and offset and the radii's
/// difference are the kernel's own data (`topo::boolean::cylinder_pair_data`),
/// read over the pair's extent and decided under the replay's names; an
/// extent that does not read leaves the axis unestablished, with the pair
/// door's reason. Where the mates state the axis, the radii's difference
/// is read as it stands, with no extent. The sense is the replay's.
fn one_cylinder(
    (a, fa): (topo::Seat<'_, Lane>, FaceKey),
    (b, fb): (topo::Seat<'_, Lane>, FaceKey),
    wanted: CarrierRelation,
    band: Band,
    stated: bool,
) -> Option<Result<Rests, CarrierFail>> {
    use geom_brep::CarrierDesc::Cylinder;
    let (
        Some(Cylinder {
            radius: ra,
            outward: sa,
            ..
        }),
        Some(Cylinder {
            radius: rb,
            outward: sb,
            ..
        }),
    ) = (
        topo::face_normal::face_carrier_desc(a.body(), fa),
        topo::face_normal::face_carrier_desc(b.body(), fb),
    )
    else {
        return None;
    };
    // Where the axis is decided, the pair's data as the kernel's ladder
    // reads them (`topo::boolean::cylinder_pair_data`): the tilt
    // `|da × db|` levered at the pair's reach, the second axis's offset at
    // the foot of that extent, and the radii's difference, so the replay
    // and the kernel decide one cylinder's data alike. Where the mates
    // state the axis, nothing is read over the extent, and the radii's
    // difference is read as it stands.
    let components = if stated {
        vec![(
            Component::Radius,
            ReplayRead::OneCylinderRadius,
            geom_core::Margin::of(ra - rb),
        )]
    } else {
        let data = match topo::boolean::cylinder_pair_data((a, fa), (b, fb), band) {
            Ok(Some(data)) => data,
            Ok(None) => unreachable!("two faces on cylinders read a cylinder pair's data"),
            Err(unread) => {
                return Some(Err(CarrierFail::Left(
                    Component::Axis,
                    Unestablished::ExtentUnread(unread),
                    None,
                )));
            }
        };
        vec![
            (Component::Axis, ReplayRead::OneCylinderAxis, data.tilt),
            (Component::Axis, ReplayRead::OneCylinder, data.offset),
            (
                Component::Radius,
                ReplayRead::OneCylinderRadius,
                data.radius,
            ),
        ]
    };
    let (mut stands, mut left) = (Some(Rests::NONE), None);
    for (component, name, margin) in components {
        let decided = geom_core::k_stats::decide_reported(name, margin, band).ok();
        let why = decided.map_or(Err(deferred::Undischarged::Otherwise), |d| {
            deferred::discharge_or_why(d.margin)
        });
        stands = stands
            .zip(decided)
            .map(|(all, d)| all.and(Rests::on(d.margin)));
        if let Err(why) = why {
            left.get_or_insert((component, Unestablished::Undischarged(why)));
        }
    }
    // A sense is a bit, which no Zero establishes.
    if (sa == sb) != (wanted == CarrierRelation::SameOriented) {
        left.get_or_insert((
            Component::Sense,
            Unestablished::Undischarged(deferred::Undischarged::Otherwise),
        ));
        stands = None;
    }
    Some(match (left, stands) {
        (None, Some(stands)) => Ok(stands),
        (Some((component, why)), stands) => Err(CarrierFail::Left(component, why, stands)),
        (None, None) => unreachable!("a component not read is left"),
    })
}

/// The face `cell` names, as the replay built it: the body of the read
/// it came in through and its key there, read in that read's own table.
fn face_of<'e>(
    ev: &'e ReadEvaluation<Lane>,
    cell: &NamedCell,
) -> Option<(&'e crate::eval::Framed<Lane>, FaceKey)> {
    let NamedCell::Entity { input, name } = cell else {
        return None;
    };
    let Some(Entry::Unique(EntityRef {
        body,
        key: EntityKey::Face(face),
    })) = ev.table(*input)?.lookup(name)
    else {
        return None;
    };
    let body = ev.read_body(*input, *body).ok()?.ok()?;
    Some((body, *face))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use topo::test_support::{CylFrame, cyl_wall_sheet};

    fn inserted(
        doc: crate::ProfileDoc,
        node: crate::AuthoredNode,
    ) -> (crate::ProfileDoc, RecipeNodeId) {
        let edit = crate::DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let applied = crate::apply(&doc, &edit, Tol::witness()).expect("inserts");
        (applied.doc, applied.record.minted.expect("mints a node"))
    }

    /// **What a name's refusal says reaches no answer.** A cut holds none
    /// of the ids that the document minted and deleted, so a fillet of an
    /// edge of a deleted node is refused in other words there. What the
    /// replay leaves a row with is the same ([`why_no_value`]).
    #[test]
    fn a_refusals_words_reach_no_answer() {
        use crate::coincide::cut::{Cut, Seeds};
        let tol = Tol::witness();
        let doc = crate::ProfileDoc::empty_derived("refused-words", tol);
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let mut steps: Vec<_> = (square[1..].iter())
            .map(|&at| crate::ProgramTarget::Point(crate::test_support::len2(at)))
            .chain([crate::ProgramTarget::Start])
            .map(crate::ProgramStep::LineTo)
            .collect();
        steps.insert(
            0,
            crate::ProgramStep::Start(crate::test_support::len2(square[0])),
        );
        let profile = crate::Node::Profile(crate::ProfileProgram {
            loops: vec![crate::LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = inserted(doc, profile);
        let raised = |deep| crate::Node::Extrude {
            profile: profile.into(),
            distance: crate::test_support::len(deep),
            slide: crate::straight(),
        };
        let (doc, block) = inserted(doc, raised(1.0));
        let (doc, spare) = inserted(doc, raised(2.0));
        let Some(crate::Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let side = crate::ProfileEdgeRef::Piece {
            step: program.ids[0][1],
            role: crate::PieceRole::Leg,
            member: Vec::new(),
        };
        let edge = crate::StableName {
            kind: crate::names::EntityKind::Edge,
            node: spare,
            path: vec![crate::RoleSeg::RimEdge(crate::CapEnd::End, side.into())],
        };
        let body = crate::test_support::body_of(&doc, block);
        let round = crate::Node::fillet(body, crate::test_support::len(0.125), vec![edge]);
        let (doc, round) = inserted(doc, round);
        let gone = crate::DocEdit::DeleteNode { id: spare };
        let doc = crate::apply(&doc, &gone, tol).expect("deletes").doc;
        let seeds = Seeds {
            nodes: [round].into(),
            ..Seeds::default()
        };
        let cut = Cut::of(&doc, &seeds);
        let stop = crate::Stop::default();
        let refused = |doc: &crate::ProfileDoc| {
            in_session(doc, core::iter::empty(), tol, &stop, |session| {
                let replay = session.edited(doc, &[round], None, None).unwrap();
                let said = |ev: &ReadEvaluation<Lane>| {
                    let error = ev.node_error(round).expect("the fillet is refused");
                    (format!("{:?}", error.kind), why_no_value(ev, round))
                };
                replay.over(&[round], said).expect("within the budget")
            })
        };
        let ((here, left), (there, leaves)) = (refused(cut.doc()), refused(&doc));
        assert!(
            there.contains("NodeDeleted") && here.contains("ForeignNode"),
            "the premise: {here} on the cut, {there} whole"
        );
        assert_eq!((left, leaves), (Unreplayed::Refused, Unreplayed::Refused));
    }

    /// **The axis offset is one distance, as the kernel reads it, not
    /// three projections of it.** Two 2 cm walls of a 1 cm cylinder on
    /// parallel axes, the second slid `1.2·zero` along the diagonal of
    /// `x` and `y`. Each component of `(ob − oa) × db`, the reading the
    /// replay took until it read the kernel's data, is `0.85·zero`: Zero.
    /// The kernel's offset (`topo::boolean::cylinder_pair_data`,
    /// `Margin::norm3`) is the distance itself, `1.2·zero`: in the band,
    /// so the replay's offset escalates there, on the margin the kernel's
    /// ladder reads.
    #[test]
    fn the_axis_offset_is_one_distance_not_three_projections() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let d = 1.2 * band.zero();
        let slid = CylFrame {
            origin: geom_core::Point3::new(d / 2f64.sqrt(), d / 2f64.sqrt(), 0.0),
            ..CylFrame::canonical(0.01)
        };
        let (u, v) = ((0.2, 1.6), (0.0, 0.02));
        let (read, recording) = geom_core::k_stats::detached(|| {
            deferred::with_deferred_session(
                BUDGET,
                SymRules::shipped(),
                crate::drive::DEFAULT_SYM_RETRY,
                || {
                    let mut a = topo::Body::<Lane>::new();
                    let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(0.01), u, v, tol);
                    let mut b = topo::Body::<Lane>::new();
                    let fb = cyl_wall_sheet(&mut b, slid, u, v, tol);
                    one_cylinder(
                        (topo::Seat::own(&a), fa),
                        (topo::Seat::own(&b), fb),
                        CarrierRelation::SameOriented,
                        band,
                        false,
                    )
                },
            )
            .0
        });
        assert!(
            band.zero() < d && d < band.escalate() && d / 2f64.sqrt() <= band.zero(),
            "a distance in band whose projections are Zero: {d:e}"
        );
        let recorded = recording.recorded();
        let offset: Vec<_> = recorded
            .verdicts
            .iter()
            .filter(|v| v.predicate == ReplayRead::OneCylinder.erased())
            .collect();
        assert!(offset.is_empty(), "no projection decided Zero: {offset:?}");
        let escalated: Vec<_> = recorded
            .escalations
            .iter()
            .filter(|e| e.predicate() == ReplayRead::OneCylinder.erased())
            .map(|e| e.source.margin)
            .collect();
        let dx = d / 2f64.sqrt();
        assert_eq!(
            escalated,
            [geom_core::MarginDiag::value((dx * dx + dx * dx).sqrt())],
            "one offset, in band, the distance itself: {:?}",
            recorded.escalations
        );
        assert!(
            matches!(read, Some(Err(CarrierFail::Left(Component::Axis, ..)))),
            "the axis is not established: {read:?}"
        );
    }

    /// **The axis tilt is levered at the pair's reach, not at a metre.**
    /// Two 2 cm walls of a 1 cm cylinder, the second tilted about `y`
    /// through their shared axis point by `2·escalate`: at a metre that
    /// tilt reads past the band, and at the pair's reach (a few cm) it
    /// reads Zero. The replay's axis datum decides it Zero, so it reads
    /// it at the reach. The tilt is a number, not a symbol, so the Zero
    /// does not discharge, and the row keeps the axis unestablished either
    /// way: the lever shows in the verdict, not in the result.
    #[test]
    fn the_axis_tilt_is_levered_at_the_pairs_reach_not_a_metre() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let theta = 2.0 * band.escalate();
        let ((u, v), radius) = (((0.2, 1.6), (0.0, 0.02)), 0.01);
        let ((read, arm), recording) = geom_core::k_stats::detached(|| {
            deferred::with_deferred_session(
                BUDGET,
                SymRules::shipped(),
                crate::drive::DEFAULT_SYM_RETRY,
                || {
                    let mut a = topo::Body::<Lane>::new();
                    let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(radius), u, v, tol);
                    let mut b = topo::Body::<Lane>::new();
                    let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(radius, theta), u, v, tol);
                    let arm = topo::boolean::carrier_pair_arm(
                        (topo::Seat::own(&a), fa),
                        (topo::Seat::own(&b), fb),
                        band,
                    )
                    .map(|arm| geom_core::test_support::RawEnds::hi(arm.length()));
                    let read = one_cylinder(
                        (topo::Seat::own(&a), fa),
                        (topo::Seat::own(&b), fb),
                        CarrierRelation::SameOriented,
                        band,
                        false,
                    );
                    (read, arm)
                },
            )
            .0
        });
        let arm = arm.expect("two cylinder walls have a pair extent");
        assert!(
            theta * arm <= band.zero() && theta >= band.escalate(),
            "the tilt is Zero at the reach ({arm} m) and past the band at a metre: θ = {theta:e}"
        );
        let axis: Vec<_> = recording
            .recorded()
            .verdicts
            .iter()
            .filter(|v| v.predicate == ReplayRead::OneCylinderAxis.erased())
            .map(|v| v.sign)
            .collect();
        assert_eq!(axis, [geom_core::Sign::Zero], "one tilt, read at the reach");
        assert!(
            matches!(read, Some(Err(CarrierFail::Left(Component::Axis, ..)))),
            "a numeric tilt does not discharge: {read:?}"
        );
    }
}
