//! **The door's symbolic rungs** (D10, FORK-S4F): what the asking rows
//! read of the document ([`reads_of`]) replayed in the `Sym` lane with
//! every continuous variable a symbol of its own
//! ([`crate::analysis::var_env_symbolic`]), profile geometry elaborated
//! in that lane ([`crate::eval::ProfileLane`]), and each row read twice off
//! the replay.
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
//!   first that heading along the traced face's axis ([`swept_along`]).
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
//! the nodes that read it and no other. The one thing the whole document
//! shares is the member budget, which the nodes replayed are charged to
//! alone.

use std::collections::BTreeMap;

use geom_brep::CarrierRelation;
use geom_core::sym::deferred;
use geom_core::sym::resting::Rests;
use geom_core::{Band, BandError, Sym, SymBudget, SymRules, Tol};
use topo::FaceKey;

use super::{
    Canceled, Component, Heading, NamedCell, NamedCoincidence, Recourse, Rung, Unreplayed,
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
type Lane = Sym<f64>;

/// **What the replay leaves of a row it does not prove**.
#[derive(Clone, Debug)]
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

/// One value per row, in the shape of the nodes handed to [`rungs`].
type PerRow<T> = [Vec<T>];

/// A rung that proved a row, or what the replay leaves of it.
type Proved = Result<Rung, Left>;

/// **The symbolic rungs for each row the first rung left**
/// (`left`, in the shape of `nodes`), each row's two axes read as the
/// mates state them where `axes_one` holds, and a traced sweep's heading
/// read where `headings` names one ([`swept_along`]): in the order given, a rung that
/// proved the row or why the replay could not, and `None` for a row
/// the first rung proved. `nodes` holds each deciding node with its
/// rows in decision order, which is what a row's ordinal is counted in.
///
/// The replay resolves the parts a document instances only for an
/// at-rest row it reads off placed copies ([`reads_copies`]). A row of
/// a node that stands on a part ([`stands_on_a_part`]) is
/// [`Unreplayed::ThroughAPart`] without a replay: resolving the parts at
/// `Sym` costs seconds and has not bought such a row a proof
/// (`work/intent/an-unmated-row-on-a-part-resolves-parts-at-sym-for-seconds.md`).
/// Where no left row asks the replay anything, nothing is replayed, and
/// otherwise the nodes the asking rows name and what those read
/// ([`reads_of`]), once for all of them. `then` is handed the answers with that replay
/// still open ([`Open`]).
pub(super) fn rungs<R>(
    doc: &crate::doc::Doc<ProfileProgram>,
    nodes: &[(RecipeNodeId, &[NamedCoincidence])],
    (left, axes_one, headings): (&PerRow<bool>, &PerRow<bool>, &PerRow<Option<Heading>>),
    resolver: Option<&std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: Tol,
    stop: &crate::Stop,
    then: impl FnOnce(Vec<Vec<Option<Proved>>>, Open<'_>) -> Result<R, Canceled>,
) -> Result<R, Canceled> {
    let cancel = &stop.cancel;
    if cancel.is_canceled() {
        return Err(Canceled);
    }
    // What each row asks: `None` a row the first rung proved, `Some(Err)`
    // one answered without a replay, `Some(Ok(()))` one the replay reads.
    let asks: Vec<Vec<Option<Result<(), Left>>>> = nodes
        .iter()
        .zip(left)
        .map(|(&(node, rows), left)| {
            let on_a_part = rows
                .iter()
                .any(|row| row.site != topo::DecisionSite::CensusAtRest)
                && stands_on_a_part(doc, node);
            rows.iter()
                .zip(left)
                .map(|(row, &left)| {
                    left.then(|| {
                        let unread = |why| {
                            // The site alone says a pair it read is planes.
                            let planes = row.site == topo::DecisionSite::PlaneLadder;
                            Err(Left {
                                reads: [planes.then_some(crate::VarKind::Plane); 2],
                                ..Left::unread(why)
                            })
                        };
                        if row.site == topo::DecisionSite::CensusAtRest {
                            // The census is not re-run: its row is read
                            // off the copies.
                            if reads_copies(row) {
                                Ok(())
                            } else {
                                unread(Unreplayed::NotReplayed)
                            }
                        } else if on_a_part {
                            unread(Unreplayed::ThroughAPart)
                        } else {
                            Ok(())
                        }
                    })
                })
                .collect()
        })
        .collect();
    let parts = nodes.iter().zip(&asks).any(|(&(_, rows), asks)| {
        rows.iter()
            .zip(asks)
            .any(|(row, ask)| matches!(ask, Some(Ok(()))) && reads_copies(row))
    });
    let read: Vec<RecipeNodeId> = nodes
        .iter()
        .zip(&asks)
        .zip(headings)
        .flat_map(|((&(node, rows), asks), headings)| {
            rows.iter()
                .zip(asks)
                .zip(headings)
                .filter(|((_, ask), _)| matches!(ask, Some(Ok(()))))
                .flat_map(move |((row, _), &heading)| reads_of(doc, node, row, heading))
        })
        .collect();
    let symbols = stop.options(EvalOptions {
        symbols: true,
        resolver: resolver.filter(|_| parts).cloned(),
        ..EvalOptions::default()
    });
    let (out, _) = with_replay_session(symbols, |opts| {
        // Replayed at the first row that asks, and only then.
        let mut ev: Option<Replay> = None;
        let band = Band::linear(tol);
        let mut out = Vec::with_capacity(nodes.len());
        for (((&(node, rows), asks), axes_one), headings) in
            nodes.iter().zip(asks).zip(axes_one).zip(headings)
        {
            let mut ordinals = BTreeMap::new();
            let mut answers = Vec::with_capacity(rows.len());
            for (((row, ask), &stated), &heading) in
                rows.iter().zip(asks).zip(axes_one).zip(headings)
            {
                let ordinal = ordinals.entry(row.site).or_insert(0usize);
                let at = core::mem::replace(ordinal, *ordinal + 1);
                answers.push(match ask {
                    None => None,
                    Some(Err(left)) => Some(Err(left)),
                    Some(Ok(())) => {
                        let ev = match &mut ev {
                            Some(ev) => &*ev,
                            None => {
                                let ran = crate::eval::evaluate_reads::<Lane>(
                                    doc, &read, None, cancel, opts, tol,
                                );
                                &*ev.insert(Replay::of(ran)?)
                            }
                        };
                        let proven = ev.over(&reads_of(doc, node, row, heading), |ev| {
                            prove_row(
                                (doc, ev),
                                (node, row, at),
                                (stated, heading),
                                (band, tol),
                                cancel,
                            )
                        });
                        Some(match proven {
                            Some(proven) => proven?,
                            None => Err(Left::unread(Unreplayed::Exhausted)),
                        })
                    }
                });
            }
            out.push(answers);
        }
        let open = Open {
            before: ev.as_ref(),
            opts,
            band,
            tol,
            cancel,
        };
        then(out, open)
    });
    out
}

/// **The replay a check was read off, its session still open**: an
/// edited document is replayed in it, every value the edit does not
/// change served from the replay it was read off.
#[derive(Clone, Copy)]
pub(super) struct Open<'s> {
    /// The document's own replay; `None` where no row asked for one.
    before: Option<&'s Replay>,
    /// What it was replayed under.
    opts: &'s EvalOptions,
    /// The band it decided at.
    band: Result<Band, BandError>,
    tol: Tol,
    cancel: &'s crate::CancelToken,
}

/// **A replay of what some rows read**, which may have run out of its
/// member budget before some of it.
pub(super) struct Replay(Result<ReadEvaluation<Lane>, Underway<Lane>>);

impl Replay {
    /// # Errors
    ///
    /// [`Canceled`] for a run that was.
    fn of(ran: Result<ReadEvaluation<Lane>, Underway<Lane>>) -> Result<Self, Canceled> {
        match &ran {
            Err(run) if !matches!(run.halted(), Some(Halted::Exhausted { .. })) => Err(Canceled),
            _ => Ok(Self(ran)),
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

impl Open<'_> {
    /// `doc`, the replayed document with an edit made, replayed as far as
    /// `readers` and what they read, served what `held`, an earlier such
    /// replay of it, holds; `None` where the document itself never was,
    /// so an edit costs no replay where its check had none.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn replay(
        &self,
        doc: &crate::doc::Doc<ProfileProgram>,
        readers: &[RecipeNodeId],
        held: Option<&Replay>,
    ) -> Result<Option<Replay>, Canceled> {
        let Some(before) = self.before else {
            return Ok(None);
        };
        let ran = crate::eval::evaluate_reads(
            doc,
            readers,
            Some(held.unwrap_or(before).prior()),
            self.cancel,
            self.opts,
            self.tol,
        );
        Replay::of(ran).map(Some)
    }

    /// **Whether `replay` proves `row` off its two cells alone**, for a
    /// row the first rung leaves: by its traced sweep's `heading`, or by
    /// the carrier verdict, its axes one by the mates where `stated`. Both
    /// are read off the bodies the cells came in through, so the operation
    /// that decided the row is not replayed.
    pub(super) fn proves_by_its_cells(
        &self,
        (doc, replay): (&crate::doc::Doc<ProfileProgram>, &Replay),
        (node, row): (RecipeNodeId, &NamedCoincidence),
        (stated, heading): (bool, Option<Heading>),
    ) -> bool {
        let Ok(band) = self.band else {
            return false;
        };
        if !asks(doc, node, row) {
            return false;
        }
        let mut readers = cells_of(doc, row);
        readers.extend(heading.map(|h| h.profile));
        let proven = replay.over(&readers, |ev| {
            // The edited document's own Zeros: each mark is read off the
            // bodies this replay built, and no residual is read here.
            let standing = Standing::of((doc, ev), row, [None; 2]);
            let whole = |read| standing.settle(read).is_ok();
            heading
                .and_then(|heading| {
                    swept_along(doc, ev, heading, pair_arm(ev, row, band)?, band, self.tol)
                })
                .is_some_and(whole)
                || matches!(carrier_verdict(ev, row, band, stated), Some(Ok(read)) if whole(read))
        });
        proven == Some(true)
    }

    /// **Whether `replay` proves `row`** as [`rungs`] would, for a row
    /// the first rung leaves: `at` its ordinal among `node`'s rows at its
    /// site, its axes one by the mates where `stated`, its heading unread
    /// where `heading`.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn proves(
        &self,
        (doc, replay): (&crate::doc::Doc<ProfileProgram>, &Replay),
        (node, row, at): (RecipeNodeId, &NamedCoincidence, usize),
        (stated, heading): (bool, Option<Heading>),
    ) -> Result<bool, Canceled> {
        if !asks(doc, node, row) {
            return Ok(false);
        }
        let proven = replay.over(&reads_of(doc, node, row, heading), |ev| {
            prove_row(
                (doc, ev),
                (node, row, at),
                (stated, heading),
                (self.band, self.tol),
                self.cancel,
            )
        });
        Ok(proven.transpose()?.is_some_and(|proven| proven.is_ok()))
    }
}

/// Whether the door reads `row` off a replay: an at-rest row of placed
/// copies' faces, and any other row whose node stands on no part.
fn asks(doc: &crate::doc::Doc<ProfileProgram>, node: RecipeNodeId, row: &NamedCoincidence) -> bool {
    if row.site == topo::DecisionSite::CensusAtRest {
        reads_copies(row)
    } else {
        !stands_on_a_part(doc, node)
    }
}

/// **Every node a proof of `row` reads**: the operations its cells were
/// taken in through, the profile its heading is read off, and, for any
/// row but an at-rest one, the node that decided it. A run of those
/// evaluates what they read in turn ([`crate::eval::evaluate_reads`]),
/// and a read of any other node stops the door
/// ([`ReadEvaluation::table`] and its siblings).
///
/// An at-rest row is read off its two copies alone, never at the node it
/// stands under: the first copy's placement, which reads nothing of the
/// second's, or a `⊔`, which reads every member. The heading's profile is
/// upstream of a cell of every row there is today, and is named because
/// the proof reads it.
pub(super) fn reads_of(
    doc: &crate::doc::Doc<ProfileProgram>,
    node: RecipeNodeId,
    row: &NamedCoincidence,
    heading: Option<Heading>,
) -> Vec<RecipeNodeId> {
    (row.site != topo::DecisionSite::CensusAtRest)
        .then_some(node)
        .into_iter()
        .chain(cells_of(doc, row))
        .chain(heading.map(|h| h.profile))
        .collect()
}

/// The operations `row`'s cells were taken in through.
pub(super) fn cells_of(
    doc: &crate::doc::Doc<ProfileProgram>,
    row: &NamedCoincidence,
) -> Vec<RecipeNodeId> {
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
fn reads_copies(row: &NamedCoincidence) -> bool {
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
fn stands_on_a_part(doc: &crate::doc::Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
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

/// The two symbolic rungs for one row, `at` its ordinal among its
/// node's rows at its site, its two axes read as the mates state them
/// where `stated` ([`carrier_verdict`]); a traced sweep's row whose
/// heading is `heading` is first read for that heading ([`swept_along`]);
/// an at-rest row is read off the copies by the carrier verdict alone
/// (the census is not re-run). Canceled before it discharges a margin.
fn prove_row(
    (doc, ev): (&crate::doc::Doc<ProfileProgram>, &ReadEvaluation<Lane>),
    (node, row, at): (RecipeNodeId, &NamedCoincidence, usize),
    (stated, heading): (bool, Option<Heading>),
    (band, tol): (Result<Band, BandError>, Tol),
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
    let standing = Standing::of((doc, ev), row, reads);
    if row.site == topo::DecisionSite::CensusAtRest {
        if let Some(why) = at_rest_unbuilt(ev, row) {
            return left(why);
        }
        // A run whose tolerance makes no band takes no decision.
        let Ok(band) = band else {
            return left(Unreplayed::Refused);
        };
        return Ok(match carrier_verdict(ev, row, band, stated) {
            Some(Ok(read)) => standing.settle(read).map(|()| Rung::CarrierVerdict),
            Some(Err(CarrierFail::Faces(why))) => Err(standing.open(numeric(why), None, None)),
            // A user reads this row's reason, and only the faces' margin
            // tells a coincidence of typed values from a form past the
            // budget: the ball's sums the carriers' data at a reach, and
            // can outgrow the budget where the faces' is read whole and is
            // not zero, which no budget would prove.
            Some(Err(CarrierFail::Ball(ball, faces))) => match ask_the_faces(faces) {
                Ok(()) => standing
                    .settle(Rests::on(faces))
                    .map(|()| Rung::CarrierVerdict),
                Err(why) => Err(standing.open(numeric(why), None, Some(ball))),
            },
            Some(Err(CarrierFail::Left(component, why, read))) => {
                Err(standing.open(unestablished(why), Some(component), read))
            }
            Some(Err(CarrierFail::Frame)) => return left(Unreplayed::Frame),
            None => return left(Unreplayed::OtherDecisions),
        });
    }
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
    if let (Some(heading), Ok(band)) = (heading, band)
        && let Some(arm) = pair_arm(ev, row, band)
        && let Some(read) = swept_along(doc, ev, heading, arm, band, tol)
        && standing.settle(read).is_ok()
    {
        return Ok(Ok(Rung::MarginIdentity));
    }
    let deciding = Rests::on(replayed.margin);
    let (mut component, mut residual) = (None, Some(deciding));
    if let Ok(band) = band {
        match carrier_verdict(ev, row, band, stated) {
            Some(Ok(read)) => return Ok(standing.settle(read).map(|()| Rung::CarrierVerdict)),
            Some(Err(CarrierFail::Frame)) => return left(Unreplayed::Frame),
            Some(Err(CarrierFail::Left(left, _, read))) => {
                (component, residual) = (Some(left), read);
            }
            // The row's reason is its deciding margin's, so the faces' is
            // not asked for one.
            Some(Err(CarrierFail::Ball(ball, _))) => residual = Some(ball),
            Some(Err(CarrierFail::Faces(_))) | None => {}
        }
    }
    if cancel.is_canceled() {
        return Err(Canceled);
    }
    Ok(match deferred::discharge_or_why(replayed.margin) {
        Ok(()) => standing.settle(deciding).map(|()| Rung::MarginIdentity),
        Err(why) => Err(standing.open(numeric(why), component, residual)),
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
        row: &NamedCoincidence,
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
fn pose_kinds(ev: &ReadEvaluation<Lane>, row: &NamedCoincidence) -> [Option<crate::VarKind>; 2] {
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
    }
}

/// **The Zeros that show a traced sweep runs along the face its piece
/// leaves**, the heading the trace statement leaves to the replay
/// ([`super::Traced::HeadingUnread`]): the face, read as the profile
/// reads it through its decided frame ([`ReadEvaluation::traced_faces_of`]), on a cylinder whose axis,
/// carried into the sketch's coordinates, has no component across the
/// sketch's `z`, the heading every extrude of the profile sweeps along.
/// Each component is decided Zero and discharged by the tier, so the
/// heading is the axis as a polynomial identity in the symbols: a
/// profile on a cap of the face's own extrude, whose normal and whose
/// wall's generator are both that extrude's heading. Each component is
/// a sine levered at `arm`, the reach of the two faces the row decided
/// ([`pair_arm`]), which a tilt of the sweep turns its wall across. A
/// face on any other carrier, or one the replay does not read, is not
/// shown so: `None`.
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
    let across = faces.get(heading.face).and_then(axis_in_sketch)?;
    // Unsourced lever: the pair's reach (`carrier_pair_arm`), entered as the
    // power of two at or above it. A positive constant factor leaves a
    // margin zero as a polynomial exactly where its sine is, so the tier
    // proves the sine's identity: the reach's own form outgrows the door's
    // budget, an opaque unknown keeps the product from discharging, and the
    // reach's own `f64` swells every coefficient it multiplies.
    // from_f64: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — a bound: the power of two
    //   at or above a decided pair's reach, a lever's scale: a positive constant factor, so the
    //   margin it levers is zero as a polynomial exactly where its sine is
    let arm = geom_core::Lever::unsourced(<Lane as geom_core::Real>::from_f64(libm::exp2(
        libm::log2(geom_core::interval::certified_hi(arm.length())).ceil(),
    )));
    let zero = |component: Lane| {
        geom_core::k_stats::decide_reported(
            ReplayRead::SweptAlong,
            geom_core::Margin::levered(component, arm),
            band,
        )
        .ok()
        .filter(|d| deferred::discharge(d.margin))
        .map(|d| Rests::on(d.margin))
    };
    Some(zero(across.x)?.and(zero(across.y)?))
}

/// **The arm a row's angular datum is levered at**: the reach of the
/// ball enclosing its two faces as the replay built them, read in the
/// frame the row's verdict is decided in, the arm the kernel's ladder
/// levers the pair's tilt at ([`topo::boolean::carrier_pair_arm`]).
/// `None` where a cell is no face the replay built, or the pair's
/// extent does not read.
fn pair_arm(
    ev: &ReadEvaluation<Lane>,
    row: &NamedCoincidence,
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
fn at_rest_unbuilt(ev: &ReadEvaluation<Lane>, row: &NamedCoincidence) -> Option<Unreplayed> {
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
    /// No ball answers for the pair, and its Zero over the faces is not
    /// discharged, for this reason.
    Faces(deferred::Undischarged),
    /// Its Zero over the ball enclosing the faces
    /// ([`topo::boolean::seated_carriers_over_ball`]) is not discharged:
    /// what that stands on, and the verdict's own margin over the faces,
    /// not asked.
    Ball(Rests, geom_core::MarginDiag),
    /// One cell's body could not be read into the other's frame.
    Frame,
    /// Two cylinders, read as one axis, one radius and one sense
    /// ([`one_cylinder`]): this component, the first, is not established,
    /// for this reason; and what all of them stand on, `None` where one
    /// was not read or no Zero would establish it.
    Left(Component, Unestablished, Option<Rests>),
}

/// **A verdict's margin over its faces, asked of the tier**, which expands
/// it: a range over both faces' covers, the dearest form the door reads
/// where it is not an identity.
fn ask_the_faces(faces: geom_core::MarginDiag) -> Result<(), deferred::Undischarged> {
    #[cfg(test)]
    FACES_ASKED.with(|asked| asked.set(asked.get() + 1));
    deferred::discharge_or_why(faces)
}

#[cfg(test)]
std::thread_local! {
    /// How often [`ask_the_faces`] ran on this thread.
    pub(super) static FACES_ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
/// both faces. The faces' own margin is a range over their covers: an
/// expression far larger than the carriers' data, which can be an identity
/// only where those data are, so it is not asked here beside the ball. It
/// is asked where no ball answers (a cylinder, a kind outside the ladder's
/// inventory, a ball in band), and by [`prove_row`] for a row at rest,
/// whose reason a user reads.
///
/// Two cylinders are also read by their axis and the numbers a rigid
/// motion keeps ([`one_cylinder`]), the axis as the mates state it
/// where `stated` (`[placement.placement]`: the door "reads by what its
/// mates state and replays where they state nothing"), so not as the
/// fold builds it. Either reading proves the row.
fn carrier_verdict(
    ev: &ReadEvaluation<Lane>,
    row: &NamedCoincidence,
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
    // The ball's margin is also the residual a variable edit is read from.
    // A margin not discharged is no proof, so the row goes on to its
    // deciding margin ([`Rung::MarginIdentity`]).
    let kernel = || match topo::boolean::seated_pair_decided((a_in, fa), (b_in, fb), band) {
        Ok(Ok(topo::boolean::PairVerdict::One(verdict))) if verdict.relation() == wanted => {
            let faces = verdict.margin();
            Some(match over_ball() {
                Some(ball) if deferred::discharge(ball) => Ok(Rests::on(ball)),
                Some(ball) => Err(CarrierFail::Ball(Rests::on(ball), faces)),
                None => ask_the_faces(faces)
                    .map(|()| Rests::on(faces))
                    .map_err(CarrierFail::Faces),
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
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use topo::test_support::{CylFrame, cyl_wall_sheet};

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
