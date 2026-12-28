//! Margin-statistics collection for the K-value experiments — a
//! recording wrapper, not telemetry infrastructure (Q1's "ambiguity
//! constant K" residue). One recorder serves every crate's decisions;
//! there is no second one.
//!
//! Every decision the kernel makes goes through one funnel, [`decide`]:
//! it notes the predicate's static name in a thread-local, classifies
//! the margin through [`Decide`] (`sign_within`, or `hull_bound_within`
//! for a margin marked [`HullBound`](crate::HullBound)),
//! and attaches the name to any indeterminate outcome. Each deciding
//! crate re-exports or wraps this funnel as its single greppable
//! `sign_within` call site (the `geom-brep` funnel pattern), so a
//! [`Probe`]-lane run tags every sample with its real predicate name —
//! `<unnamed>` is unreachable from shipped decide paths.
//!
//! Every classifying door — [`decide`], [`decide_reported`],
//! [`decide_flagged`], [`decide_magnitude`], the
//! gates ([`decide_positive`], [`decide_negative`], [`decide_nonzero`]),
//! the one-sided doors ([`decide_bound`], [`decide_bound_flagged`]), and
//! the least-band doors [`prove`] (a proof's inequality, logged) and
//! [`choose`] (a heuristic's choice, unlogged) —
//! delegates to one private `classify`. The name write and the verdict
//! push therefore happen in exactly one place, so no door can carry one
//! channel and miss the other, and the doors classify identically
//! because they are the same code and not because several bodies are
//! kept level.
//!
//! **A door's signature is its roster entry.** The least-band gate
//! (`scripts/gates/least-band-on-a-door.sh`) and the ledger census
//! (`geom-core/tests/flagged_census.rs`) read the doors off this file's
//! `pub` signatures, so a door takes its band as a parameter whose type
//! names `Band` (or a name this file gives it, by `type` or `use … as`),
//! and its ledger row as one parameter of a text type (`&str`, `String`,
//! or an alias this file gives one) or one whose name holds `row`, never
//! inside a struct argument. Every other `pub` fn
//! here that takes a band or such a parameter is named as a non-door in
//! the reader that would otherwise take it for one.
//!
//! **Two test dials** read the funnel and are compiled only where a
//! test asks for them, with no branch in it otherwise: the staged-ceiling
//! dial (`identity-pass-testing`, `IDENTITY_PASS`) and the margin
//! watch (`margin_watch`, `test-support`), which reads every
//! classified margin equal bit for bit to a value a row names.
//!
//! Cost on the production path: one thread-local `Cell` write per
//! decision, plus — **inside an open [`Bracket`](crate::scope::Bracket)** — one `Vec` push per
//! outcome, definite or not (see `decide`'s own contract below). That
//! caveat is not hypothetical: `editor_core`'s evaluator brackets
//! **every node evaluation** (NAMING-DESIGN N5, so the verdict-diff
//! engine can attribute flips), and retains the result on the node. So
//! production *does* record, on the one path that asks to.
//!
//! **The frame stack is [`crate::scope`]'s.** The verdict log, its
//! brackets, the detached runs a parallel walk splices back, the roles
//! and the decision count are kept there; the funnel here writes to the
//! innermost frame through it, and keeps the probe recorder.
//!
//! Recording happens through the [`Probe`] scalar: a transparent `f64`
//! wrapper whose `Decide` implementation logs `(predicate, margin,
//! band, outcome)` to a thread-local sink before delegating. Running
//! validation at `T = Probe` therefore yields the complete per-predicate
//! margin distribution of the run — the data `docs/K-REPORT.md` pulls —
//! with **zero** instrumentation in the validation code itself and
//! bit-identical decisions to `f64` (delegation is exact). The sink is
//! thread-local and explicitly installed ([`start_recording`] /
//! [`take_samples`]), so tests never race and production never records.
//!
//! **The recorder is pinned to this crate from both directions — and it
//! is the IMPL that is pinned, not the type.** `Probe` records by
//! implementing [`Decide`], and that impl can live nowhere else.
//! *Below* geom-core: `Decide`'s supertrait
//! [`SpanLocate`](crate::spline::SpanLocate) is sealed by a
//! `pub(crate)` module whose impl list is the kernel's scalar set, so a
//! downstream type cannot decide. *Above* it: naming `Decide` at all
//! means depending on geom-core, and geom-core would have to depend
//! back — a dependency cycle, which cargo refuses outright.
//!
//! **The `Probe` type is NOT pinned**, and conflating the two is easy
//! enough to be worth a sentence. Nothing stops the newtype being
//! defined in a crate above this one and re-exported here; its five
//! `core::ops` impls are the only things that would travel with it, and
//! every kernel-trait impl — `Real`, `Bounds`, `CertifiedEnclosure`,
//! `SpanLocate`, `Decide` — stays, because a local trait on a foreign
//! type is legal and the reverse is not. That move relocates a newtype
//! and leaves the recorder exactly where it was.
//!
//! What keeps the scalar out of shipped builds is the `probe` feature,
//! not the crate boundary; geom-core's manifest carries the
//! monomorphization measurement that gate was cut on.

use core::cell::Cell;
#[cfg(feature = "probe")]
use core::cell::RefCell;

use crate::decision::{Mint, Names, Predicate};
use crate::predicate::{
    Against, Band, Decide, Decided, Indeterminate, Margin, MarginDiag, MarginTerms, Sign, SizedPass,
};
use crate::real::Real;
use crate::scope::{
    Detached, Verdict, attempt_depth, count_decision, current_role, detached, hand_on_in_attempt,
    record_escalation, record_verdict, splice, splice_superseded, unlogged, unlogged_escalations,
    with_attempts,
};
// Only `Probe`'s impls name this.
#[cfg(feature = "probe")]
use crate::real::Bounds;
#[cfg(feature = "probe")]
use crate::tolerance::Tol;

thread_local! {
    /// The name of the predicate currently being decided (set by the
    /// funnel just before classification; read by [`Probe`]).
    ///
    /// **Deliberately NOT behind the `probe` feature**, even though only
    /// `Probe` reads it. `decide` writes it unconditionally, and the
    /// whole point of the gate is that the funnel's code path is
    /// byte-identical with the feature on and off — a `cfg` here would
    /// make the production decision path differ between build
    /// configurations, which D9 does not permit. The cost is the one
    /// `Cell` write this module has always documented.
    static CURRENT: Cell<Predicate> = const { Cell::new(crate::UNNAMED_PREDICATE) };
    /// The installed sample sink, if any.
    #[cfg(feature = "probe")]
    pub(crate) static SINK: RefCell<Option<Vec<MarginSample>>> = const { RefCell::new(None) };
}

/// Classifies `margin` against `band`, noting `name` for the recorder
/// and attaching it to any indeterminate outcome — the shared body of
/// every public door below.
///
/// This is the only place either recording channel is written, which
/// is why the doors delegate rather than each carrying a copy: the
/// `CURRENT` write is the recorder's name channel (read by `Probe`),
/// and the frame push is the evaluation-artifact channel (the frame is
/// opened and closed by a [`Bracket`](crate::scope::Bracket), and read by the verdict-diff
/// engine and the subdivision driver). A door cannot acquire one and
/// miss the other, and an outcome cannot reach one channel of the
/// frame and miss the other: a definite sign is a [`Verdict`], an
/// indeterminate one an [`Escalation`](crate::scope::Escalation), in one decision order.
fn classify<T: Decide, A: MarginTerms>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    classify_quoting(name, margin, band, |source| source)
}

/// The one classification body, and the one place a door reads a margin.
/// [`classify`] is this with the escalation left as classified, and
/// [`classify_bound`] with the band read as a claim's; a row whose
/// refusal quotes another reading of the same decision
/// ([`decide_across`]'s far row, which quotes the bracket's floor) has it
/// minted as `quote` restates it. `quote` keeps the predicate, the band
/// and the classifier's verdict on subdivision, and the verdict channel
/// never sees it.
fn classify_quoting<T: Decide, A: MarginTerms>(
    name: Predicate,
    margin: Margin<T, A>,
    against: impl Into<Against>,
    quote: impl FnOnce(Indeterminate) -> Indeterminate,
) -> Result<Decided, Indeterminate> {
    count_decision();
    // The name is SCOPED to this classification: it is restored on the
    // way out, so a decision taken outside any named door (a bare
    // `sign_within`, a comparison inside a builder) is recorded under
    // the unnamed default and never charged to whichever predicate
    // happened to classify last. M10-8's shape report was charging each
    // replay's first decisions to the previous replay's last predicate
    // until this was scoped (`AssertionRead::Bound` read 9 decisions for 1).
    let prev = CURRENT.with(|c| c.replace(name));
    let outcome = margin
        .sign_within(against)
        .map_err(|e| e.with_predicate(name));
    CURRENT.with(|c| c.set(prev));
    // THE STAGED-CEILING DIAL, and it exists only under the test-only
    // `identity-pass-testing` feature ([`IDENTITY_PASS`]): with the
    // feature off there is no branch here at all, which is the whole
    // reason it is a cargo feature rather than a runtime flag.
    #[cfg(feature = "identity-pass-testing")]
    let outcome = match outcome {
        Err(e) if identity_pass(name) => Ok(Decided {
            sign: Sign::Zero,
            margin: e.margin,
        }),
        o => o,
    };
    // THE MARGIN WATCH ([`margin_watch`]), under the test-only
    // `test-support` feature: with the feature off there is no branch.
    #[cfg(feature = "test-support")]
    margin_watch::note(
        name,
        match &outcome {
            Ok(decided) => decided.margin,
            Err(source) => source.margin,
        },
    );
    // Both channels of the innermost open bracket: a definite sign as
    // a verdict, an indeterminate outcome as an escalation.
    match outcome {
        Ok(decided) => {
            record_verdict(Verdict {
                predicate: name,
                sign: decided.sign,
                role: current_role(),
            });
            Ok(decided)
        }
        Err(source) => Err(record_escalation(quote(source))),
    }
}

/// **A test-only watch's slot on this thread**: the `WATCH` cell, the
/// open watch read to carry it into a parallel job (`current`), and the
/// guard that sets a job's carried watch and restores the job thread's
/// own on drop (`carried`). Each watch module ([`margin_watch`],
/// [`door_watch`]) expands it over its own `Shared`, and [`Watches`]
/// carries them all into [`par_map`](crate::scope::par_map)'s jobs as one value.
#[cfg(feature = "test-support")]
macro_rules! watch_slot {
    () => {
        thread_local! {
            static WATCH: RefCell<Option<Shared>> = const { RefCell::new(None) };
        }

        /// The watch open on this thread, to carry into a parallel job.
        pub(crate) fn current() -> Option<Shared> {
            WATCH.with(|w| w.borrow().clone())
        }

        /// A parallel job's carried watch, restored on drop.
        pub(crate) struct Carried(Option<Shared>);

        /// Sets `shared` as this thread's watch until the guard drops.
        pub(crate) fn carried(shared: Option<Shared>) -> Carried {
            Carried(WATCH.with(|w| w.replace(shared)))
        }

        impl Drop for Carried {
            fn drop(&mut self) {
                let prev = self.0.take();
                WATCH.with(|w| *w.borrow_mut() = prev);
            }
        }
    };
}
#[cfg(feature = "test-support")]
use watch_slot;

/// **Every test-only watch open on the spawning thread**, carried into a
/// parallel job as one value ([`par_map`](crate::scope::par_map)).
#[cfg(feature = "test-support")]
#[derive(Clone)]
pub(crate) struct Watches {
    margin: Option<margin_watch::Shared>,
    door: Option<door_watch::Shared>,
}

#[cfg(feature = "test-support")]
impl Watches {
    /// The watches open on this thread.
    pub(crate) fn current() -> Self {
        Self {
            margin: margin_watch::current(),
            door: door_watch::current(),
        }
    }

    /// Sets them as this thread's until the guards drop.
    pub(crate) fn carry(&self) -> (margin_watch::Carried, door_watch::Carried) {
        (
            margin_watch::carried(self.margin.clone()),
            door_watch::carried(self.door.clone()),
        )
    }
}

/// **THE DOOR WATCH** (`test-support`): which attempt answered each
/// question [`read_in_turn`] answered, for a row that compares a leaf's
/// route with its witness's (the record holds the answer and not the
/// route, so only an instrument can say which attempt it was). Carried
/// into the jobs of a recorded parallel map ([`par_map`](crate::scope::par_map)) as the margin
/// watch is. With the feature off there is no watch and no branch.
#[cfg(feature = "test-support")]
pub mod door_watch {
    use crate::decision::Predicate;
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    /// One answered question: its name, and the index of the attempt
    /// that answered it in the question's order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Answered {
        /// The question.
        pub name: Predicate,
        /// The answering attempt's index.
        pub at: usize,
    }

    pub(crate) type Shared = Arc<Mutex<Vec<Answered>>>;

    super::watch_slot!();

    /// **A door watch open on this thread**: dropping it closes it.
    #[must_use = "a watch reads nothing once dropped"]
    pub struct Watch(Shared);

    /// Opens a door watch on this thread, replacing any open one.
    pub fn watch() -> Watch {
        let shared = Arc::new(Mutex::new(Vec::new()));
        WATCH.with(|w| *w.borrow_mut() = Some(Arc::clone(&shared)));
        Watch(shared)
    }

    impl Watch {
        /// Closes the watch and hands back what it saw, in answer order
        /// on each thread.
        #[must_use]
        pub fn finish(self) -> Vec<Answered> {
            let seen = self.0.lock().map(|v| v.clone()).unwrap_or_default();
            drop(self);
            seen
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            WATCH.with(|w| *w.borrow_mut() = None);
        }
    }

    pub(super) fn note(name: Predicate, at: usize) {
        WATCH.with(|w| {
            if let Some(shared) = w.borrow().as_ref()
                && let Ok(mut seen) = shared.lock()
            {
                seen.push(Answered { name, at });
            }
        });
    }
}

/// **THE MARGIN WATCH** (`test-support`, beside the staged-ceiling dial
/// `identity-pass-testing`): a row's reading of every margin the funnel
/// classifies whose value is one it names, under whatever predicate
/// classified it, so a row can say that nothing decided a given number
/// without knowing the name it would be decided under (the `[sizes]`
/// claim that no reader of a torus decides its ring's halves again).
///
/// **Its limit**: it matches a classified margin to a watched value BIT
/// FOR BIT (a value's `f64`, or either bound of an enclosure), so a
/// decision of the same fact spelled differently (`R − r` read as
/// `−(r − R)`, or with a term added, `R − r − d`) is not a match and
/// escapes it. A row reading it names the spellings it watches.
///
/// It is the calling thread's, carried into the jobs of a recorded
/// parallel map ([`par_map`](crate::scope::par_map)) as their role is. With the feature off
/// there is no watch and no branch in the funnel.
#[cfg(feature = "test-support")]
pub mod margin_watch {
    use crate::MarginDiag;
    use crate::decision::Predicate;
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    /// One watched margin the funnel classified.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Hit {
        /// The predicate that classified it.
        pub predicate: Predicate,
        /// The watched value it read.
        pub margin: f64,
    }

    pub(crate) struct Inner {
        values: Vec<u64>,
        hits: Vec<Hit>,
    }

    pub(crate) type Shared = Arc<Mutex<Inner>>;

    super::watch_slot!();

    /// **A watch open on this thread**: its hits are read by
    /// [`Watch::finish`], and dropping it closes it.
    #[must_use = "a watch reads nothing once dropped"]
    pub struct Watch(Shared);

    /// Opens a watch for `values` on this thread, replacing any open one.
    pub fn watch(values: &[f64]) -> Watch {
        let shared = Arc::new(Mutex::new(Inner {
            values: values.iter().map(|v| v.to_bits()).collect(),
            hits: Vec::new(),
        }));
        WATCH.with(|w| *w.borrow_mut() = Some(Arc::clone(&shared)));
        Watch(shared)
    }

    impl Watch {
        /// Closes the watch and hands back its hits, in classification
        /// order on each thread.
        #[must_use]
        pub fn finish(self) -> Vec<Hit> {
            let hits = self
                .0
                .lock()
                .map(|inner| inner.hits.clone())
                .unwrap_or_default();
            drop(self);
            hits
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            WATCH.with(|w| *w.borrow_mut() = None);
        }
    }

    /// The funnel's note of one classified margin.
    pub(crate) fn note(name: Predicate, margin: MarginDiag) {
        let Some((lo, hi)) = margin.bounds() else {
            return;
        };
        WATCH.with(|w| {
            if let Some(shared) = w.borrow().as_ref()
                && let Ok(mut inner) = shared.lock()
            {
                for x in [lo, hi] {
                    if inner.values.contains(&x.to_bits()) {
                        inner.hits.push(Hit {
                            predicate: name,
                            margin: x,
                        });
                        break;
                    }
                }
            }
        });
    }
}

/// **THE STAGED-CEILING DIAL** (`identity-pass-testing`, a test-only
/// cargo feature — see this crate's manifest for why it is a feature
/// and not a flag): the comma-separated predicate names whose
/// INDETERMINATE answers pass as `Zero`.
///
/// It exists for one measurement and is worth stating plainly because
/// it is the one thing this funnel must never do in a run that decides
/// anything: it lets a document be driven AS IF a named identity
/// residual were discharged, so "what would bound this document next"
/// is a measurement instead of a guess. It walked the two-hole plate
/// from `7.812e2 · ε` to `2.630e8 · ε` — four identity residuals, of
/// which the first three were worth 2× between them and the fourth
/// 1.68·10⁵×, and then a REAL assertion margin
/// (`work/sym/plate-ceiling-is-now-the-scaffold-pushforward`); with the
/// form-level algebra (rule D with A1's `atan2` fold for the chart's
/// phase) all four are discharged and the shipped tier sits AT the
/// walk's end — 0.2368, 0.2630, 0.2631 of the real study at the three
/// ε rows with nothing passed, and passing any residual moves it by
/// nothing (`m10_9_r2_probes_interval::r2_evidence_plate_ceiling_with_identities_passed`).
/// The dial stays: it is how the NEXT document's walk is measured.
///
/// Process-global and empty by default. An evidence row sets it, reads
/// its ceiling, and clears it; it is never set in a gating run, and
/// with the feature off none of this compiles.
#[cfg(feature = "identity-pass-testing")]
static IDENTITY_PASS: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// Sets [`IDENTITY_PASS`] (empty clears it). Test-only.
///
/// `doc(hidden)` for the reason `topo`'s failure-injection doors carry
/// it: the doc job runs `--all-features`, so a rendered page here would
/// advertise, in this crate's public API, the one call that makes the
/// funnel answer `Zero` where it could not decide. It exists for the
/// evidence rows named in [`IDENTITY_PASS`]'s docs and for nothing else.
#[doc(hidden)]
#[cfg(feature = "identity-pass-testing")]
pub fn identity_pass_set(list: &str) {
    // A poisoned lock is recovered rather than re-panicked: this is
    // an evidence dial, and a test that panicked while holding it has
    // already reported its own failure.
    *IDENTITY_PASS
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = list.to_owned();
}

/// Whether the pass list names this predicate. Test-only.
#[cfg(feature = "identity-pass-testing")]
fn identity_pass(name: Predicate) -> bool {
    let list = IDENTITY_PASS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    !list.is_empty() && list.split(',').any(|n| n.trim() == name.name())
}

/// The gated body: classify through the funnel, then apply the sign
/// requirement the calling predicate's question depends on. A definite
/// verdict the requirement rejects is an [`Indeterminate`] carrying the
/// margin the classifier decided — never a fabricated one: a gate's
/// rejection is a measured sign the question cannot use, not poison —
/// recorded on the same frame and in the same decision order as the
/// escalation `classify` itself would have produced.
///
/// Both outcomes of one gated decision reach the frame: the funnel's
/// definite verdict, because the classifier really did decide, and the
/// gate's escalation beside it. The verdict channel is therefore
/// unchanged by gating, which is what keeps two runs' verdict logs
/// comparable across this seam.
fn classify_gated<T: Decide, A: MarginTerms, R>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
    admits: fn(Sign) -> Option<R>,
) -> Result<R, Indeterminate> {
    classify_gated_reported(name, margin, band, passes, admits).map(|(verdict, _)| verdict)
}

/// [`classify_gated`], keeping the reporting margin a passing verdict
/// was decided on.
fn classify_gated_reported<T: Decide, A: MarginTerms, R>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
    admits: fn(Sign) -> Option<R>,
) -> Result<(R, MarginDiag), Indeterminate> {
    // `admits` both TESTS the verdict and carries it into the caller's
    // own vocabulary, in one function: a gate that answered `bool` here
    // would leave every caller converting an already-tested sign a
    // second time, with an arm for the answer this door escalated — the
    // shape these doors exist to remove, reproduced one level up.
    let decided = classify(name, margin, band)?;
    match admits(decided.sign) {
        Some(verdict) => Ok((verdict, decided.margin)),
        None => Err(mint_rejection(name, decided, band, passes)),
    }
}

/// **A gate's rejection of a verdict the funnel already reached**, for a
/// site that decides several readings through the funnel and passes on
/// the first one a gate admits — the members of a schedule. Gating each
/// member would log an escalation for every member a later one rescues;
/// the site decides each one through [`decide_reported`] or
/// [`decide_magnitude_reported`] and, where none passes, hands the one
/// its refusal quotes here, so the log holds one escalation for the one
/// refusal. The rejection is the gate doors' own (`mint_rejection`): the
/// decided margin, tagged with the decided sign and the signs `passes`
/// admits ([`MarginDiag::rejected_sign`]).
///
/// # Panics
///
/// Where `decided` is no verdict classification reaches on its margin
/// against `band`, or one `passes` admits: neither is a rejection.
pub fn gate_rejection<N: Names>(
    name: N,
    decided: Decided,
    band: Band,
    passes: SizedPass,
) -> N::Escalation {
    let key = name.predicate();
    let Decided { sign, margin } = decided;
    if !margin.admits_verdict(sign, band) || passes.admits(sign) {
        unreachable!(
            "`{key}` handed the gate a {sign:?} verdict on {margin:e} against the band \
             ({:e}, {:e}) with pass set {passes:?}: a rejection is of a verdict the funnel \
             reached on that margin, and one the gate does not pass",
            band.zero(),
            band.escalate()
        )
    }
    name.escalation(mint_rejection(key, decided, band, passes), Mint(()))
}

/// The one mint of a gate's rejection, and its record on the frame.
fn mint_rejection(
    name: Predicate,
    decided: Decided,
    band: Band,
    passes: SizedPass,
) -> Indeterminate {
    let Decided { sign, margin } = decided;
    record_escalation(Indeterminate {
        margin: margin.rejected_by(sign, passes),
        band,
        predicate: Some(name),
        terminal_sliver: false,
    })
}

/// **The straddle door**: a `lower` and an `upper` bound on ONE quantity,
/// each decided through the funnel, that straddle the band — the lower
/// decided below the upper's verdict: Zero against Positive, Negative
/// against Zero, or Negative against Positive. No verdict of either
/// bound answers for the quantity, so the pair is an indeterminacy, and
/// its margin is the enclosure the two bounds give: from the lower of
/// their lower ends to the higher of their upper ends. It is recorded on
/// the frame like every other escalation, under `name`, the site's own
/// straddle row, so it is charged to neither bound's predicate.
/// Subdivision may cure it, as it may any straddling enclosure, so it is
/// never a terminal sliver.
///
/// # Panics
///
/// Where either bound is no verdict classification reaches on its margin
/// against `band`, or the lower bound's verdict is not below the
/// upper's: two bounds that agree leave the quantity decided, and a lower
/// bound decided above its upper one is no bound.
pub fn straddle<N: Names>(name: N, lower: Decided, upper: Decided, band: Band) -> N::Escalation {
    let key = name.predicate();
    let margin = lower
        .margin
        .hull(upper.margin)
        .filter(|_| {
            lower.sign < upper.sign
                && lower.margin.admits_verdict(lower.sign, band)
                && upper.margin.admits_verdict(upper.sign, band)
        })
        .unwrap_or_else(|| {
            unreachable!(
                "`{key}` handed the straddle door a lower bound {:?} on {:e} and an upper \
                 bound {:?} on {:e} against the band ({:e}, {:e}): a straddle is two decided \
                 bounds, the lower decided below the upper",
                lower.sign,
                lower.margin,
                upper.sign,
                upper.margin,
                band.zero(),
                band.escalate()
            )
        });
    let source = record_escalation(Indeterminate {
        margin,
        band,
        predicate: Some(key),
        terminal_sliver: false,
    });
    name.escalation(source, Mint(()))
}

/// **One check named for the recorder and NOT logged**: a single
/// classification under an unlogged frame that keeps its escalations
/// alone (`scope::unlogged_escalations`), which reach no frame of the
/// caller's outside an attempt. Its sites are a ruled decision that
/// is not part of what a certificate states, such as `geom_brep`'s
/// pcurve schedule on a `Harmonic` row, which cross-checks check 4's
/// closed form at the driver's point witness and not at the box leaf
/// (C4; ledger row F20), and limb 2's image-miss tell, which names a
/// refusal the certificate has already made (ledger row F21).
///
/// A check's outcome is a reading: inside an attempt of [`read_in_turn`]
/// its escalation is handed to the frame around it (and nothing else of
/// it is), so the door sees an answer built past it. A choice's scope
/// ([`choose`], an [`unlogged`] reader of choices) hands on nothing: no
/// outcome of it is a reading.
pub fn check_unlogged<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, N::Escalation> {
    let key = name.predicate();
    let (read, escalations) =
        unlogged_escalations(ledger_row, || classify(key, Margin::of(margin), band));
    hand_on_in_attempt(escalations);
    read.map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// **Why an attempt of [`read_in_turn`] did not answer**.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttemptEnd {
    /// It met a reading the band did not decide over the run's scalar,
    /// on this margin: a narrower box may decide it.
    Undecided(Indeterminate),
    /// It met a reading that did not settle and carries no margin (an
    /// enclosure straddling zero by its own rounding): a narrower box may
    /// settle it, and there is no margin to record.
    Unsettled,
    /// **A claim that the attempt read nothing at every member of the
    /// run's box**: a graze, a limit no tolerance moves, a face that
    /// offers no aim, each read off decisions definite over the box. The
    /// claim stands only where the attempt's frame holds no escalation
    /// ([`read_in_turn`]); a reader that makes it owes the argument that
    /// nothing outside the funnel decided it.
    Unread,
}

impl From<Indeterminate> for AttemptEnd {
    fn from(source: Indeterminate) -> Self {
        Self::Undecided(source)
    }
}

/// An attempt's ending is where its escalation leaves the family.
impl<D: crate::decision::Decision> From<crate::decision::Escalation<D>> for AttemptEnd {
    fn from(escalation: crate::decision::Escalation<D>) -> Self {
        Self::Undecided(escalation.erased())
    }
}

/// **An attempt of [`read_in_turn`] that ended without answering**: why,
/// and what the reader keeps of it for a refusal's payload
/// ([`Unanswered`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Ended<R> {
    /// Why it did not answer.
    pub ending: AttemptEnd,
    /// What the reader keeps of it, should no attempt answer.
    pub report: R,
}

/// **A question no attempt of [`read_in_turn`] answered**: each
/// attempt's ending beside its report, for a refusal's payload. It is
/// never an answer: a caller that goes on from it by other means is a
/// reader of the door's kind outside it.
#[derive(Debug, Clone, PartialEq)]
pub enum Unanswered<R> {
    /// Some attempt ended on a reading a narrower box may decide. The
    /// escalation is the question's own and is on the open frame.
    Escalated {
        /// The escalation recorded ([`read_in_turn`] says which).
        escalation: Indeterminate,
        /// Each attempt's ending and report, in the question's order.
        attempts: Vec<(AttemptEnd, R)>,
    },
    /// No attempt ended on a margin: each read nothing, or did not
    /// settle on no margin (an enclosure that straddles by its own
    /// rounding). Nothing is recorded. It is no claim that the question
    /// reads nothing at every member: an [`AttemptEnd::Unsettled`]
    /// ending is one a narrower box may settle. The caller refuses in
    /// its own type; a driver reads that refusal as a typed failure of
    /// the node, which it bisects as it bisects any failure it does not
    /// prove definite over the box (`editor_core::drive`'s
    /// `Unsettled::Failed`), so no escalation is needed for the leaf to
    /// be refined. Before this door the side reader's volume ran on the
    /// node's own frame: a volume that straddled left its two decided
    /// end checks there, and where the witness's side came from the
    /// volume too, one of them turned against the witness's and the
    /// drive refused the leaf as a flip (`FlipCrossing`), though a
    /// straddle is no flip. Here those checks leave with the attempt,
    /// nothing turns, and the leaf bisects.
    Unrecorded {
        /// Each attempt's ending and report, in the question's order.
        attempts: Vec<(AttemptEnd, R)>,
    },
}

impl<R> Unanswered<R> {
    /// Each attempt's ending and report, in the question's order.
    #[must_use]
    pub fn into_attempts(self) -> Vec<(AttemptEnd, R)> {
        match self {
            Self::Escalated { attempts, .. } | Self::Unrecorded { attempts } => attempts,
        }
    }
}

/// **THE READER DOOR**: one question read off sufficient readings tried
/// in turn, where the first that answers decides it, and the record
/// holds the answer once and nothing of the route (ERROR-DESIGN E6). It
/// is the one place code may catch an undecided reading and try
/// another.
///
/// Each item of `attempts` is read by `attempt` under a frame of its own
/// that is dropped whatever it ends in, so no verdict or mark of any
/// attempt, abandoned or answering, reaches the frame open around the
/// door, and no escalation of an abandoned one; its K samples reach the
/// sink, which is no record.
///
/// **No leaf certifies on an answer read from a sign not definite over
/// it.** Every undecided reading the funnel classifies inside an attempt
/// is in its frame (`classify` and the gate doors mint into it;
/// [`check_unlogged`] hands its escalation on while an attempt is open).
/// An attempt that answers over a frame holding escalations caught an
/// undecided reading and answered past it: its answer is the reader's,
/// and those escalations are recorded beside it, so the node holds them
/// and the leaf does not certify (the driver reads a node's first
/// escalation as its reason). An attempt that ends over a frame holding
/// one ended undecided on the first: a claim of [`AttemptEnd::Unread`]
/// or [`AttemptEnd::Unsettled`] does not hide the reading. A reading
/// whose escalation a definite reading superseded inside the attempt
/// ([`splice_superseded`], a ladder answering past a kept rung) is not
/// in the frame, and the answer does not rest on it.
///
/// **What is recorded**: the answer, once; of the answering attempt, its
/// escalations and nothing else; of an abandoned attempt, nothing.
///
/// **The recorded answer is all the reader hands its caller.** The
/// answer is a [`Sign`]: the door records it as one verdict under
/// `name`, in the caller's role, and returns that sign and nothing
/// else. A reader whose answer is more than a sign, or that hands back a
/// value beside it, reads through [`read_in_turn_with`]. Where no attempt answers, the reports are for a refusal's
/// payload ([`Unanswered`]).
///
/// **Unanswered**: every attempt was read, serially on this thread,
/// since only an answer stops the turn. Where some attempt ended
/// [`AttemptEnd::Undecided`], ONE escalation is recorded, the question's:
/// named `name`, on the margin of the first such ending in the
/// question's own order, terminal (no subdivision decides it) only
/// where every undecided ending was terminal and no attempt declared
/// [`AttemptEnd::Unsettled`], whatever its frame held: an attempt that
/// says it did not settle is one a narrower box may settle, though the
/// reading its frame caught was terminal. The set of endings is the run's, not the
/// order's, so the escalation is a function of what the run's scalar
/// reads. Otherwise nothing is recorded ([`Unanswered::Unrecorded`]).
///
/// **What an attempt can carry out of the door.** `R`, an ended
/// attempt's report, reaches the caller only inside [`Unanswered`], so
/// only where no attempt answered: it is a refusal's payload, never an
/// input to an answer. `F`, a fault, stops the door: the caller refuses
/// on it. A capture the attempt writes (a `Cell`, a `&mut`) is outside
/// what the door can see, so the door's contract is the caller's to
/// keep there: an attempt hands nothing out through a capture that the
/// caller builds from. The earlier attempts' endings and reports are
/// what a later attempt may read ([`read_in_turn_after`]).
///
/// **Edges.** An empty `attempts` records nothing and answers
/// [`Unanswered::Unrecorded`] with no attempt. `name` is the record's
/// key: a `name` equal to a funnel predicate's would put the door's
/// answer and escalation under that predicate, two questions under one
/// name, so a caller names its question for itself (`topo`'s
/// `side_reader::SideAtInfinityRead::Side`). An attempt may end [`AttemptEnd::Undecided`]
/// on an [`Indeterminate`] the funnel did not mint (built by hand, or
/// carried from another run): the door takes it at its word, as the
/// ending and, where it is the first, as the question's escalation's
/// margin; nothing checks where it came from. A [`check_unlogged`]
/// inside a [`choose`] or [`unlogged`] scope inside an attempt finds
/// that scope's frame, the innermost, keeping nothing, so its hand-on is
/// refused there (`scope::hand_on_in_attempt`): the attempt does not see
/// the escalation, and an answer may stand past it.
/// Such a nesting is a reading taken inside a choice, which the door
/// cannot tell from a choice's own decision
/// (`work/attempts/a-check-unlogged-nested-in-a-choice-scope-inside-an-attempt-is-dropped-with-that-scope.md`).
///
/// An attempt that returns `Err(fault)` stops the door with that fault:
/// a refusal of the question itself (a corrupt input), not a reading.
/// The escalations the faulting attempt met are recorded, since the
/// fault may rest on them; nothing else of any attempt is.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
pub fn read_in_turn<I, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I) -> Result<Result<Sign, Ended<R>>, F>,
) -> Result<Result<Sign, Unanswered<R>>, F> {
    read_in_turn_after(name, attempts, |item, _| attempt(item))
}

/// **The earlier attempts of a [`read_in_turn_after`] question, as a
/// later attempt may read them**: yes-or-no questions, never a value
/// (the door's doc says why, and what the view cannot hold).
#[derive(Clone, Copy)]
pub struct Earlier<'a, R>(&'a [(AttemptEnd, R)]);

impl<R> Earlier<'_, R> {
    /// How many attempts ended before this one.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no attempt ended before this one.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether some earlier attempt's ending and report answer `yes`.
    pub fn any(&self, mut yes: impl FnMut(&AttemptEnd, &R) -> bool) -> bool {
        self.0.iter().any(|(ending, report)| yes(ending, report))
    }
}

/// **[`read_in_turn`], each attempt able to route on how the earlier
/// ones ended**: the one door, for a reader whose later attempt depends
/// on why the earlier ones did not answer (`topo`'s side reader reads
/// the volume only where no ray kept a pair). An attempt is handed
/// [`Earlier`], a view that answers yes-or-no questions about the
/// earlier attempts' endings and reports and hands out no value of
/// either. A later attempt may ROUTE on it (whether to read at all,
/// which way to read), never answer from it: an answer read off an
/// abandoned attempt's report rests on that attempt's readings, which
/// the record does not hold, and condition 1 fails. The view narrows
/// the hand-off to bits; it cannot stop an attempt from turning a bit
/// into its answer, so that is the caller's to keep, as a capture is.
/// The ending's kind alone does not route the side reader: a ray that
/// kept a pair and one set aside on an unordered crossing both end
/// undecided, and only the first skips the volume. Everything else is
/// [`read_in_turn`]'s.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
pub fn read_in_turn_after<I, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I, Earlier<'_, R>) -> Result<Result<Sign, Ended<R>>, F>,
) -> Result<Result<Sign, Unanswered<R>>, F> {
    let read = read_in_turn_with(name, attempts, |item, earlier| {
        Ok(attempt(item, earlier)?.map(Answered::<Sign, ()>::bare))
    })?;
    Ok(read.map(|answered| answered.answer))
}

/// **What an answer of the reader door says on the record**: the verdict
/// under the question's name, and the verdicts beside it that tell which
/// answer it is where a sign alone does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Says {
    /// The question's verdict.
    pub sign: Sign,
    /// The verdicts after it, each under a name of its own.
    pub beside: [Option<(Predicate, Sign)>; 2],
}

/// **An answer the reader door can record whole**
/// ([`read_in_turn_with`]): a choice what the build does next rests on.
///
/// The implementor owes three things the door cannot check:
/// - [`Self::says`] tells any two values apart. A distinction it leaves
///   out is a choice off the record, on which two runs can part unseen.
/// - Two answers that are a change of the thing read differ by the sign
///   under one name, so the change reads as a turn. Names that come and
///   go between two answers read as a parting.
/// - The type holds nothing that is no choice: a value goes beside it
///   ([`Value`]).
pub trait Answer: Copy + Eq {
    /// What the record says of this answer.
    fn says(self) -> Says;

    /// Whether this answer carries a value beside it. It is a function of
    /// the answer, so a value's absence says nothing the record does not.
    fn carries(self) -> bool {
        false
    }
}

impl Answer for Sign {
    fn says(self) -> Says {
        Says {
            sign: self,
            beside: [None, None],
        }
    }
}

/// **A value, and not a choice**: what a reader may hand back beside its
/// answer off the record, as any computed value is. A decision its caller
/// takes on it is classified and recorded where it is taken.
///
/// It is implemented for the scalars, a margin's diagnostic and tuples of
/// them, and for no `bool`, enum or bare `Option`, so an unrecorded choice
/// does not fit it by accident: a value that may be absent is a type of its
/// own, whose doc says that no choice is taken on its absence unrecorded.
/// What it cannot see is a choice spelled as a number, or
/// which of several values was handed on: a reader whose attempts can
/// hand on different values says which in its [`Answer`].
pub trait Value {}
impl<T: Real> Value for T {}
impl Value for MarginDiag {}
impl Value for () {}
impl<A: Value, B: Value> Value for (A, B) {}
impl<A: Value, B: Value, C: Value> Value for (A, B, C) {}

/// **An attempt's answer, and the value it carries**
/// ([`read_in_turn_with`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Answered<A, V> {
    /// The answer, recorded whole.
    pub answer: A,
    /// The value beside it, off the record: there exactly where the answer
    /// [carries](Answer::carries) one.
    pub value: Option<V>,
}

impl<A, V> Answered<A, V> {
    /// An answer that carries no value.
    pub const fn bare(answer: A) -> Self {
        Self {
            answer,
            value: None,
        }
    }

    /// An answer and the value it carries.
    pub const fn with(answer: A, value: V) -> Self {
        Self {
            answer,
            value: Some(value),
        }
    }
}

/// **[`read_in_turn_after`] for an answer that is more than a sign**: the
/// one door's body. The answer states its own verdicts ([`Answer::says`])
/// and the record holds exactly those, once, in the caller's role: the
/// question's under `name`, then the ones beside it. The value an attempt
/// computed comes back beside the answer, off the record ([`Value`]).
/// Everything else is [`read_in_turn`]'s.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
///
/// # Panics
///
/// Where an answer's value is there and the answer carries none, or the
/// reverse: a value's presence would be a choice off the record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the reader door's own attempts, each run under a frame of its own"
)]
pub fn read_in_turn_with<I, A: Answer, V: Value, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I, Earlier<'_, R>) -> Result<Result<Answered<A, V>, Ended<R>>, F>,
) -> Result<Result<Answered<A, V>, Unanswered<R>>, F> {
    let name = name.predicate();
    let mut ended: Vec<(AttemptEnd, R)> = Vec::new();
    // Whether every ending so far is terminal: an undecided one on its
    // margin's flag, one declared unsettled never, an unread one that
    // caught nothing always.
    let mut terminal = true;
    // The same, of whether each lies in the band.
    let mut in_band = true;
    for item in attempts {
        let depth = attempt_depth() + 1;
        let (read, run) = detached(|| with_attempts(depth, || attempt(item, Earlier(&ended))));
        #[cfg(feature = "probe")]
        SINK.with(|s| {
            if let Some(sink) = s.borrow_mut().as_mut() {
                sink.extend(run.samples().iter().cloned());
            }
        });
        // The attempt's escalations; the rest of its record is dropped,
        // and dropping the run charges its decisions to the frame open
        // around the door (`scope::Detached`'s `Drop`).
        let escalations = run.recorded().escalations.clone();
        drop(run);
        let read = match read {
            Ok(read) => read,
            Err(fault) => {
                for escalation in &escalations {
                    record_escalation(escalation.source);
                }
                return Err(fault);
            }
        };
        let undecided = escalations.first().map(|e| e.source);
        let (ending, report) = match read {
            Err(Ended { ending, report }) => (ending, report),
            Ok(read) => {
                assert!(
                    read.answer.carries() == read.value.is_some(),
                    "{name}: an answer's value is there exactly where the answer carries one"
                );
                // An answer over a reading the funnel did not decide rests
                // on it: its escalations stand on the frame beside the
                // answer, so no leaf certifies on it.
                for escalation in &escalations {
                    record_escalation(escalation.source);
                }
                let Says { sign, beside } = read.answer.says();
                for (predicate, sign) in
                    core::iter::once((name, sign)).chain(beside.into_iter().flatten())
                {
                    record_verdict(Verdict {
                        predicate,
                        sign,
                        role: current_role(),
                    });
                }
                #[cfg(feature = "test-support")]
                door_watch::note(name, ended.len());
                return Ok(Ok(read));
            }
        };
        let (last, inside) = match (ending, undecided) {
            (AttemptEnd::Undecided(source), _) | (AttemptEnd::Unread, Some(source)) => {
                (source.terminal_sliver, source.in_band())
            }
            (AttemptEnd::Unsettled, _) => (false, false),
            (AttemptEnd::Unread, None) => (true, true),
        };
        terminal &= last;
        in_band &= inside;
        // A claim of `Unread` or `Unsettled` does not hide a reading
        // its frame caught: the attempt ended undecided on the first.
        let ending = match (ending, undecided) {
            (AttemptEnd::Undecided(source), _) | (_, Some(source)) => AttemptEnd::Undecided(source),
            (other, None) => other,
        };
        ended.push((ending, report));
    }
    let first = ended.iter().find_map(|(ending, _)| match ending {
        AttemptEnd::Undecided(source) => Some(*source),
        AttemptEnd::Unsettled | AttemptEnd::Unread => None,
    });
    Ok(Err(match first {
        Some(first) => Unanswered::Escalated {
            escalation: record_escalation(
                match (terminal, in_band) {
                    (true, _) => first,
                    (false, true) => first.a_split_may_decide(),
                    (false, false) => first.beside_unsettled(),
                }
                .with_predicate(name),
            ),
            attempts: ended,
        },
        None => Unanswered::Unrecorded { attempts: ended },
    }))
}

/// **[`read_in_turn_with`] for a question one attempt answers**: the
/// attempt runs `readings` whole, whatever it reads in what order, and the
/// record holds the answer and none of them. Where it does not answer, the
/// reader's own refusal comes back, with whether an escalation was
/// recorded for it (`ending`'s, or the first the attempt caught).
///
/// # Errors
///
/// `readings`' refusal.
pub fn ask<A: Answer, V: Value, E>(
    name: impl Names,
    readings: impl FnOnce() -> Result<Answered<A, V>, E>,
    ending: impl Fn(&E) -> AttemptEnd,
) -> Result<Answered<A, V>, Refused<E>> {
    let read = read_in_turn_with(name, [readings], |readings, _| {
        Ok::<_, core::convert::Infallible>(readings().map_err(|report| Ended {
            ending: ending(&report),
            report,
        }))
    });
    let unanswered = match read {
        Ok(Ok(answered)) => return Ok(answered),
        Ok(Err(unanswered)) => unanswered,
        Err(never) => match never {},
    };
    let escalated = matches!(unanswered, Unanswered::Escalated { .. });
    let Some((_, refusal)) = unanswered.into_attempts().pop() else {
        unreachable!("the question's one attempt ended")
    };
    Err(Refused { refusal, escalated })
}

/// Why a question of [`ask`] was not answered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refused<E> {
    /// The reader's refusal.
    pub refusal: E,
    /// Whether the record holds an escalation for it. One that ended on no
    /// margin leaves none, and the caller says so on the record or argues
    /// why it need not.
    pub escalated: bool,
}

/// The one classification funnel of the kernel: notes `name` for the
/// recorder, classifies `margin` against `band`, and names any
/// indeterminate outcome. Every deciding crate routes its predicates
/// through this function (directly or via a thin crate-local wrapper).
/// Outside [`Probe`] a margin's sign is read inside the one private
/// `classify_quoting` these doors delegate to, and nowhere else. That is
/// what makes the funnel greppable.
///
/// The margin is a [`Margin<T>`] **by signature** (D4's margin
/// dimensional convention, clause (i)): the caller states its
/// dimensional argument by choosing a construction door at the site,
/// and every recorded margin is therefore a length in the kernel's
/// internal metres. The newtype is `#[repr(transparent)]` and the doors
/// perform exactly the operation they name, so classification and the
/// recorded stream are bit-identical to the pre-convention bare-`T`
/// seam.
///
/// Cost on the production path: exactly one thread-local `Cell` write
/// per decision (plus, inside an open [`Bracket`](crate::scope::Bracket), one `Vec` push per
/// outcome); the decision itself is `sign_within` verbatim, so
/// outcomes are bit-identical to an unfunneled classification.
///
/// # Errors
///
/// The [`Indeterminate`] from [`Decide::sign_within`], with `name`
/// attached.
pub fn decide<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, N::Escalation> {
    classify(name.predicate(), margin, band)
        .map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// **[`decide_reported`] for a decision on a size the user may intend that
/// passes only `passes`**: the same classification and record, with an
/// undecided reading tagged with the pass set, so its sized ending
/// offers a tighter tolerance only on the side a smaller tolerance
/// decides passing (D4 ¶1 (i)). A margin in band on a refused side
/// shows no size, and offers none.
///
/// # Errors
///
/// [`decide`]'s, its reading tagged with `passes`.
pub fn decide_passing<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
) -> Result<Decided, N::Escalation> {
    classify(name.predicate(), margin, band)
        .map_err(|e| name.escalation(e.undecided_passing(passes), Mint(())))
}

/// **What a claim that a length keeps to a bound answers**
/// ([`decide_bound`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The length is no more than the band's zero past its bound.
    Holds,
    /// The length is past its bound by the band's escalation or more.
    Fails,
}

/// **A claim that a length keeps to a bound**, `≤` or `≥`, decided one
/// sided (DESIGN `[verdicts.bound]`). `within` is how far the length
/// stands on the allowed side of its bound (`bound − value` for `≤`,
/// `value − bound` for `≥`), negative past it. The claim
///
/// - holds where no member of `within` is more than `zero` past the
///   bound, however near the bound it stands and however far inside it
///   others reach;
/// - fails where every member is `escalate` or more past it;
/// - is undecided otherwise.
///
/// For a claim whose answer Zero and definitely inside share, and for no
/// other: a question that those two answer differently (whether there is
/// a gap at all) is [`decide`]'s, whose band stands on both sides. `=` is
/// both claims at once, which is [`decide`]'s Zero.
///
/// **How it reads.** Once, by each scalar's one classifier, against the
/// band with its allowed side read as Zero
/// ([`Against`]), and by no comparison of this
/// door's. Where [`decide`] would answer, the sign is `decide`'s; where
/// the claim holds and `decide` would not answer, it is `Zero`; what stays
/// undecided is `decide`'s own refusal, whose
/// [`Indeterminate::terminal_sliver`] is then a sliver past the bound.
///
/// **What it leaves** is what one decision leaves at every instrument: one
/// verdict or one escalation under `name`, one sample at a probe build,
/// one entry in the symbolic shape report. A sample whose claim holds
/// between `zero` and `escalate` inside the bound is
/// `Definite(Sign::Zero)` at its own margin, above `band_zero`. **It is no
/// evidence about K**: no refusal stood there, and no choice of K moves
/// the answer. `tools/k-lint` flags nothing on it and leaves it out of its
/// tally of how much of ε a zero uses, and `margin_watch` reads it as
/// one hit at that margin.
///
/// **So `Holds` is logged by either sign**, and a node that places
/// something and read this door would part from its witness
/// (ERROR-DESIGN E6) over a box that reaches the bound; a claim checks
/// and places nothing, and is not in that comparison.
///
/// # Errors
///
/// [`decide`]'s, where some member may be more than `zero` past the bound
/// and some less than `escalate`, or the margin is invalid.
pub fn decide_bound<T: Decide, N: Names>(
    name: N,
    within: Margin<T>,
    band: Band,
) -> Result<Kept, N::Escalation> {
    classify_bound(name.predicate(), within, band).map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_bound`] on the finding lane: for a comparand whose ledger row
/// says that no construction door fits it, as [`decide_flagged`] is
/// [`decide`]'s. The obligation is [`decide_flagged`]'s.
///
/// # Errors
///
/// As [`decide_bound`].
pub fn decide_bound_flagged<T: Decide, N: Names>(
    name: N,
    within: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Kept, N::Escalation> {
    let _ = ledger_row;
    classify_bound(name.predicate(), Margin::of(within), band)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// The one-sided doors' body, over the one classification body.
fn classify_bound<T: Decide>(
    name: Predicate,
    within: Margin<T>,
    band: Band,
) -> Result<Kept, Indeterminate> {
    let claim = Against::a_claim(band);
    classify_quoting(name, within, claim, |source| source).map(|decided| match decided.sign {
        Sign::Positive | Sign::Zero => Kept::Holds,
        Sign::Negative => Kept::Fails,
    })
}

/// **A proof's inequality, read exactly**, and logged under `name`: the
/// sign of `margin` with no band but the least pair of positive `f64`s,
/// so only an enclosure that straddles zero fails to decide. It is for
/// an inequality a generator's argument rests on, such as a basin's
/// sine over its curvature or the order of two parameters, where a
/// refusal is an outcome a narrower box can answer. A gap in metres
/// asked whether it is in band is [`decide`]'s, read against the band;
/// it is `prove`'s only as a bound's own inequality against a fixed
/// level, such as a floor the band left undecided asked whether it
/// clears the band's zero exactly (`gap − zero`: the cell holds no point
/// within the zero band, `geom-brep`'s spline incidence `past_zero`).
/// There is no `Band` parameter, so such a margin cannot be read
/// against the band by mistake. A heuristic's choice between sound
/// candidates is neither: it is [`choose`]'s.
///
/// # Errors
///
/// [`decide`]'s, at the least band: an enclosure that holds zero.
pub fn prove<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
) -> Result<Sign, N::Escalation> {
    decide(name, margin, Band::least())
}

/// **Two parameters compared, read exactly** under `name`: [`prove`] of
/// `s − t`. A parameter is no distance the band resolves, so the band
/// plays no part, and only an enclosure that straddles fails to decide.
/// The one home of the question, read by `geom-brep`'s curve pair (its
/// walks' order and same-foot tests) and by `topo`'s join (whether an
/// edge's end lies on its spline's crease).
///
/// The difference is wrapped as [`Margin::of`], whose doc promises
/// metres, though a parameter is not one
/// (`work/onecopy/a-parameter-difference-is-decided-through-the-metres-margin-door.md`).
///
/// # Errors
///
/// [`prove`]'s, where an enclosure of `s − t` holds zero.
pub fn param_order<T: Decide, N: Names>(name: N, s: T, t: T) -> Result<Sign, N::Escalation> {
    prove(name, Margin::of(s - t))
}

/// What [`choose`] picks: the margin's side, or a tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The margin is decided positive.
    Positive,
    /// The margin is decided negative.
    Negative,
    /// The margin is decided zero, or straddles zero undecided. The door
    /// picks nothing here: the caller names its own tie rule at its site,
    /// and a rule that reads one candidate at a tie whatever the order
    /// is the caller's to argue (a difference of two readings is
    /// antisymmetric bit for bit at `f64`, so its exact zero is the only
    /// order-dependent tie there).
    Tie,
}

/// **A heuristic's choice between sound candidates**, read on the sign
/// alone and outside the log under its ledger row: the least band, as
/// [`prove`] reads, with no `Band` parameter; unlike it, not logged,
/// since no outcome is a reading. Either candidate is sound, so a choice
/// that escalated would hand the driver a cue no box answers. The row
/// (`ledger_row`, in `docs/predicate-dimension-audit.md`) argues why no
/// reader rests on the pick, and `geom-core`'s `flagged_census` checks it
/// exists. Its K samples still reach the sink under `name`.
///
/// A choice made inside a reader that decides several margins against a
/// band it is passed (F31's `Period::near` mark walk and
/// `Azimuth::near`'s cut side) is the compound form: that reader runs
/// inside [`unlogged`] under its row, at [`Band::least`].
pub fn choose<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    ledger_row: &'static str,
) -> Pick {
    choose_at(name, margin, ledger_row, Band::least())
}

/// [`choose`] on a band the caller names: an order that has always been
/// read on another band than the least (`geom-brep`'s
/// `chart_singularity` order of two distances, F53, on
/// [`Band::enclosure_sign`]) keeps it, and reads through the one door.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a choice's classification, which no reader rests on (its ledger row), outside the log"
)]
pub fn choose_at<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    ledger_row: &'static str,
    band: Band,
) -> Pick {
    let key = name.predicate();
    match unlogged(ledger_row, || classify(key, margin, band)).map(|d| d.sign) {
        Ok(Sign::Positive) => Pick::Positive,
        Ok(Sign::Negative) => Pick::Negative,
        Ok(Sign::Zero) | Err(_) => Pick::Tie,
    }
}

/// [`decide`], keeping the reporting margin the classifier decided on
/// ([`Decided`]): for a decision whose refusal quotes it — a sized
/// decision's tolerance offer (D4 ¶1 (i)), and a residual's definite
/// miss, which the import door reads against the file's ε_in.
/// Classification and recording are [`decide`]'s; the margin is a
/// reading of the decision ([`MarginDiag`]), quoted by a refusal or
/// recorded beside a Zero (`topo::Coincidence`), and never decides.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, N::Escalation> {
    classify(name.predicate(), margin, band).map_err(|e| name.escalation(e, Mint(())))
}

/// The classify seam's **finding lane** — [`decide`] for a shipped
/// comparand whose ledger row (`docs/predicate-dimension-audit.md`)
/// documents that **no construction door honestly fits**: the margin is
/// not (yet) a length, and wrapping it in a [`Margin`] door would
/// launder the very defect the ledger records. This function does NOT
/// construct a `Margin` — the margin stays bare `T` and never claims
/// the dimension it lacks.
///
/// Classification and recording are otherwise [`decide`]'s, so the K
/// stream is unchanged; the only difference reaching `classify` is that
/// [`decide`] unwraps a `Margin` and this door has none to unwrap.
///
/// `ledger_row` names the audit row that argues the absence (e.g.
/// `"F2"`, `"F13"`). It is an obligation, not telemetry: the value
/// reaches no recorder and no column, and `classify` never sees it.
/// What reads it is `geom-core/tests/flagged_census.rs`, which scans
/// the shipped trees. This lane is the greppable inventory of
/// clause-(i) debt, shrinking as the flagged families get their own
/// units, never a convenience door.
///
/// **Standing rule (the debt lane is tracked as issue #214): no new
/// `decide_flagged` site ships without citing a row that exists in
/// `docs/predicate-dimension-audit.md`.** An assertion in
/// `flagged_census.rs` carries it over `crates/*/src`; a new site under
/// an existing row is not a red, so the row's argument has to cover it. Fixtures
/// and demos are outside the scan and cite a prose reason rather than a
/// row.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_flagged<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, N::Escalation> {
    // Nothing computes with the row at runtime, by design: it is read
    // from the source text by `geom-core/tests/flagged_census.rs`, which
    // is where a citation can be checked against the document it cites.
    let _ = ledger_row;
    classify(name.predicate(), Margin::of(margin), band)
        .map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_flagged`], keeping the reporting margin the classifier
/// decided on ([`Decided`]) — [`decide_reported`]'s mirror on the
/// finding lane, for a flagged decision whose refusal quotes what it
/// saw. The obligation is [`decide_flagged`]'s, and so is the census:
/// `flagged_census.rs` counts this door's sites with that one's.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_flagged_reported<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Decided, N::Escalation> {
    let _ = ledger_row;
    classify(name.predicate(), Margin::of(margin), band).map_err(|e| name.escalation(e, Mint(())))
}

/// **The collapsed-arm gate**: [`decide`] for a predicate whose
/// question is only validly posed when the margin is DEFINITELY
/// POSITIVE — a lever arm, a metered extent, a subtended length. A
/// `Zero` or `Negative` answer is not a usable verdict for such a
/// caller: nothing is wrong with the classification, the quantity it
/// metered is simply not there, so the caller escalates rather than
/// guessing.
///
/// **That escalation is the funnel's, not the caller's**, which is the
/// whole reason this door exists. A caller that took `decide`'s
/// definite sign and minted an [`Indeterminate`] of its own handed its
/// caller an escalation the frame did not hold — a decision the log
/// could not see — and the log stayed right only for as long as every
/// such site remembered. Here the requirement travels INTO the funnel,
/// so the rejection is minted and recorded where every other escalation
/// is, and a caller never holds a sign it can reject in private.
///
/// The rejection carries the margin the classifier decided, tagged
/// with the decided sign and the signs this gate passes
/// ([`MarginDiag::rejected_sign`]). A decided `Zero` on the positive
/// side is band-decided where the quantity is a size the user may
/// intend (D4 ¶1 (i)), and its refusal offers the tolerance that margin
/// gives ([`Indeterminate::ending`]); a zero on the negative side stays
/// there at every smaller tolerance, and a decided `Negative` is
/// sign-certain, so neither offers one. Every gate below tags its
/// rejection the same way, with its own pass set.
///
/// The frame records both channels of one gated decision: the definite
/// verdict the classifier reached, and the gate's escalation beside it.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite non-positive sign, an [`Indeterminate`]
/// carrying the decided margin under `name`.
pub fn decide_positive<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::Positive, |sign| match sign {
        Sign::Positive => Some(()),
        Sign::Zero | Sign::Negative => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// **The mirrored gate**: [`decide_positive`] for a predicate whose
/// question is only validly posed when the margin is DEFINITELY
/// NEGATIVE — a signed reading whose sign other code interprets, so
/// the margin cannot be negated to reach [`decide_positive`] without
/// flipping what every consumer of the recorded sign reads (a
/// straight corner's `cos θ`, whose sized recourse passes on a
/// negative margin). Same posture, same recording.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite non-negative sign, an [`Indeterminate`]
/// carrying the decided margin under `name`.
pub fn decide_negative<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::Negative, |sign| match sign {
        Sign::Negative => Some(()),
        Sign::Zero | Sign::Positive => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

use crate::predicate::NonzeroSign;

/// **The collapsed-discriminant gate**: [`decide_positive`]'s sibling
/// for a predicate that reads a SIDE off the margin's sign and has no
/// side to read when the margin is definitely zero — two normals whose
/// tangent planes coincide cannot be paired. Same posture, same
/// recording: the gate's rejection is the funnel's escalation, on the
/// frame beside the verdict, carrying the margin decided zero.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite `Zero`, an [`Indeterminate`] carrying the
/// decided margin under `name`.
pub fn decide_nonzero<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<NonzeroSign, N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_nonzero`], keeping the reporting margin the passing sign was
/// decided on, as [`decide_magnitude_reported`] keeps it: for a verdict a
/// later refusal quotes.
///
/// # Errors
///
/// As [`decide_nonzero`].
pub fn decide_nonzero_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(NonzeroSign, MarginDiag), N::Escalation> {
    let key = name.predicate();
    classify_gated_reported(key, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// A definite sign a [`decide_magnitude`] decision can reach. `Negative`
/// is not one of its values: a magnitude has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Magnitude {
    /// The magnitude classified within the zero band.
    Zero,
    /// The magnitude classified definitely positive.
    Positive,
}

/// **The magnitude door**: [`decide`] for a quantity that is
/// nonnegative BY CONSTRUCTION — a norm, a `sqrt`, an `abs`, a sum or
/// product of those, or a `max` taken from zero — so its classified
/// sign is `Zero` or `Positive` and nothing else. Both are verdicts the caller acts on; neither is a rejection.
///
/// **The precondition is the caller's, and it is construction, not
/// mathematics.** A difference that is nonnegative only mathematically
/// (`|a| − |b|` where `|a| ≥ |b|`, a squared distance minus a radius
/// squared) can round negative at `f64` and enclose below zero at
/// `Interval`, so its `Negative` is reachable from input and it belongs
/// at [`decide`] or a gate. A quantity built only from operations
/// whose result is nonnegative at every scalar — `sqrt` of anything
/// (an enclosure's negative part is clamped, which classifies as
/// poison), `abs`, a square, a sum or product of nonnegatives, a `max`
/// with zero (elementwise at `Interval`, so its lower bound is `≥ 0`) —
/// cannot decide `Negative`: at `f64` its value is `≥ 0` or NaN, and at
/// `Interval` its lower bound is `≥ 0`, never `≤ −escalate`.
///
/// A decided `Negative` is therefore a kernel bug observable in a
/// branch (D9 row 4) and panics, naming the predicate, the band and the
/// margin it saw. The verdict is recorded on the frame before the
/// panic, as every decision's is.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin.
///
/// # Panics
///
/// On a definite `Negative`, which the precondition rules out.
pub fn decide_magnitude<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Magnitude, N::Escalation> {
    decide_magnitude_reported(name, margin, band).map(|(magnitude, _)| magnitude)
}

/// [`decide_magnitude`], keeping the reporting margin the classifier
/// decided on, as [`decide_reported`] keeps it: for a Zero a record
/// cites.
///
/// # Errors
///
/// As [`decide_magnitude`].
///
/// # Panics
///
/// As [`decide_magnitude`].
pub fn decide_magnitude_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(Magnitude, MarginDiag), N::Escalation> {
    let key = name.predicate();
    let Decided { sign, margin } =
        classify(key, margin, band).map_err(|e| name.escalation(e, Mint(())))?;
    match sign {
        Sign::Zero => Ok((Magnitude::Zero, margin)),
        Sign::Positive => Ok((Magnitude::Positive, margin)),
        Sign::Negative => unreachable!(
            "`{key}` decided a magnitude Negative (margin {margin:e}, band ({:e}, {:e})): the \
             quantity is nonnegative by construction (a norm, a sqrt, a max from zero), so no \
             finite margin and no sound enclosure of it lies at or below -escalate",
            band.zero(),
            band.escalate()
        ),
    }
}

/// **A two-sided row read across a region**: `datum` the row's signed
/// margin where its pivot reads it, and `swing` a LENGTH, the most a
/// term the caller admitted (a tilt levered at the row's own reach, or
/// a position the row is read beside) moves that reading at a point the
/// verdict serves; each caller derives its own. Across the region the reading stands inside
/// `datum ± swing`, so each verdict is decided on its own side of that
/// bracket, each the point deviation that flips it:
///
/// - `far`, `|datum| + swing`, the farthest a point of the region reads
///   from the flip: Zero ⇒ [`Sign::Zero`] at every point;
/// - otherwise `floor`, the bracket's reading nearest the flip (`datum`
///   shrunk toward zero by `swing`, zero where the bracket holds it): a
///   definite sign holds at every point. A floor decided Zero
///   beside a definite far straddles the band, and escalates through
///   the gate.
///
/// The two terms are never decided one at a time: each just inside the
/// band would sum to nearly twice it. At zero swing it is the plain
/// two-sided reading of `datum`, under two names.
///
/// **What a refusal offers** is what this band's bracket supports, and
/// nothing else. A smaller tolerance decides the row only by deciding
/// its floor past the band, so the far row left in band quotes the
/// floor's size, `|datum| − swing`, where it has one, not its own:
/// tightening below that size over `K` decides the floor, and the far
/// row with it, for a swing that does not grow as the tolerance
/// shrinks. Where the bracket holds zero at this band the floor has no
/// size: the refusal keeps the far reading and offers no tolerance.
/// That is not a statement that none decides. It is one for a swing
/// that is a fixed length, and for a datum of exactly zero. A swing the
/// caller scaled from the band (the join's stand-off, a multiple of ε)
/// shrinks with the tolerance, so a datum that is not zero is decided
/// at some smaller one, which this door cannot name: it is handed a
/// length, not how the length was made.
///
/// # Errors
///
/// The [`Indeterminate`] of the row left undecided, naming it: the far
/// row in its band, quoting the floor, or a floor decided Zero beside a
/// definite far row.
pub fn decide_across<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<Sign, N::Escalation> {
    decide_across_reported(names, datum, swing, band).map(|(sign, _)| sign)
}

/// [`decide_across`] with the margin the `far` row was decided on: the
/// Zero verdict's own margin where the row reads Zero, the margin the
/// floor stood past otherwise.
///
/// # Errors
///
/// As [`decide_across`].
pub fn decide_across_reported<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<(Sign, MarginDiag), N::Escalation> {
    across(names, datum, swing, band).map(|(served, far)| (served.sign, far))
}

/// [`decide_across`] with the margin its sign was decided on: the far
/// row's for a Zero, the floor's for a definite sign, which carries that
/// sign (the far row's is a magnitude). For a reader that agrees two such
/// readings and hands a pair that differs to [`straddle`].
///
/// # Errors
///
/// As [`decide_across`].
pub fn decide_across_served<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<Decided, N::Escalation> {
    across(names, datum, swing, band).map(|(served, _)| served)
}

/// [`decide_across`]'s one body: the sign with the margin it was decided
/// on, and the far row's margin.
fn across<T: Decide, N: Names>(
    [far, floor]: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<(Decided, MarginDiag), N::Escalation> {
    let swing = swing.abs();
    let far_key = far.predicate();
    let Decided { sign, margin } =
        classify_quoting(far_key, Margin::of(datum.abs() + swing), band, |source| {
            quoting_floor(source, (datum.abs() - swing).max(T::zero()), band)
        })
        .map_err(|e| far.escalation(e, Mint(())))?;
    match sign {
        Sign::Zero => Ok((Decided { sign, margin }, margin)),
        Sign::Positive => {
            let near = (datum - swing).max(T::zero()) + (datum + swing).min(T::zero());
            let (side, near) = decide_nonzero_reported(floor, Margin::of(near), band)?;
            let sign = match side {
                NonzeroSign::Positive => Sign::Positive,
                NonzeroSign::Negative => Sign::Negative,
            };
            Ok((Decided { sign, margin: near }, margin))
        }
        Sign::Negative => unreachable!(
            "`{far_key}` decided a far row Negative (margin {margin:e}, band ({:e}, {:e})): a \
             magnitude plus a swing's magnitude is nonnegative by construction",
            band.zero(),
            band.escalate()
        ),
    }
}

/// The far row's escalation `source` as [`decide_across`] words it:
/// quoting the bracket's `floor` (a magnitude, zero where the bracket
/// holds zero) where the floor's reading has a size to offer a
/// tolerance from, and otherwise the far reading itself, marked as
/// offering none. An unreadable far row keeps its own reading.
fn quoting_floor<T: Decide>(source: Indeterminate, floor: T, band: Band) -> Indeterminate {
    if source.margin.is_invalid() {
        return source;
    }
    let floor = match Margin::of(floor).sign_within(band) {
        Ok(Decided { margin, .. }) => margin,
        Err(in_band) => in_band.margin,
    };
    let quoted = source.on(floor);
    if quoted.offers_tolerance() {
        quoted
    } else {
        source.undecided_passing(SizedPass::Zero)
    }
}

/// **The measurement gate** — the funnel's door for a value an op is
/// about to REPORT rather than classify, when a poisoned aggregate
/// would otherwise ride out as a number no caller can tell from a
/// measurement.
///
/// It decides nothing and logs no verdict: there is no comparand here
/// and no sign to reach, so `name` lives only in the escalation this
/// gate may produce. What it buys is the same thing the sign gates buy
/// — the op does not mint its own [`Indeterminate`], so the escalation
/// is on the frame's log by construction.
///
/// # Errors
///
/// An [`Indeterminate`] carrying [`MarginKind::Invalid`](crate::MarginKind::Invalid) under `name`
/// when `value` is poison: the same payload the classifier produces for
/// a poisoned margin, because it is the same fact.
pub fn gate_measured<T: Real>(name: impl Names, value: T, band: Band) -> Result<T, Indeterminate> {
    if value.is_poison() {
        return Err(record_escalation(Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: Some(name.predicate()),
            terminal_sliver: false,
        }));
    }
    Ok(value)
}

/// **[`splice_superseded`], saying why** the outcome does not rest on what
/// `recording` left undecided: the form a step of a question asked through
/// the reader door uses, where the verdicts go with the attempt and an
/// escalation dropped is all that is left to get wrong.
pub fn supersede(recording: Detached, why: &'static str) {
    let _ = why;
    splice_superseded(recording);
}

/// **A step whose undecided readings stay unless `settled` says its
/// outcome does not rest on them**, and then `why` ([`supersede`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a step's run, its escalations kept unless its caller says why not"
)]
pub fn step<R>(why: &'static str, work: impl FnOnce() -> R, settled: impl FnOnce(&R) -> bool) -> R {
    let (out, recording) = detached(work);
    if settled(&out) {
        supersede(recording, why);
    } else {
        splice(recording);
    }
    out
}

/// **Whether `margin` is proved positive** ([`prove`]), as a step of a
/// question that holds an answer either way: "not proved" is no refusal,
/// and `why` says what answers then ([`step`]).
pub fn proved<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    why: &'static str,
) -> bool {
    matches!(
        step(why, || prove(name, margin), |_| true),
        Ok(Sign::Positive)
    )
}

/// How a recorded classification came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(feature = "probe")]
pub enum SampleOutcome {
    /// A definite sign.
    Definite(Sign),
    /// The margin landed in the ambiguity band.
    Indeterminate,
    /// The margin was poisoned (NaN).
    Invalid,
    /// **The symbolic tier answered** (`crate::sym`, ERROR-DESIGN E12):
    /// the margin's expression is zero wherever the construction takes
    /// the decisions it took, so `Zero` was proven and no enclosure was
    /// consulted. One outcome for every way the tier reaches a zero.
    ///
    /// A separate outcome rather than a `Definite(Sign::Zero)` row, and
    /// the distinction is the whole E12 evidence: this sample's margin
    /// was never CLASSIFIED against the band, so it is never a rule-1
    /// in-band landing and never evidence about K. What it is evidence
    /// about is the ratio of symbolic to numeric decisions, which is
    /// what the tier exists to move.
    Symbolic,
}

#[cfg(feature = "probe")]
impl SampleOutcome {
    /// **Every outcome, once** — the roster a consumer enumerates
    /// instead of writing its own `match`.
    ///
    /// `tests::all_lists_every_variant` matches on each variant to
    /// prove the list is complete, so adding one without listing it
    /// here reds a test rather than leaving a silent hole in whatever
    /// derives from it.
    pub const ALL: [Self; 6] = [
        Self::Definite(Sign::Negative),
        Self::Definite(Sign::Zero),
        Self::Definite(Sign::Positive),
        Self::Indeterminate,
        Self::Invalid,
        Self::Symbolic,
    ];

    /// **The one spelling of this outcome**, and the K sweep's CSV
    /// vocabulary.
    ///
    /// It exists because there were five hand-kept copies of this
    /// `match` — four in Rust test harnesses that write the CSV, one in
    /// `tools/k-lint` that reads it — and when the symbolic outcome arrived
    /// the writers learned it and the reader did not. The reader was
    /// right to refuse a token it did not know; nobody noticed, because
    /// the CI row that would have said so could not fail. A vocabulary
    /// that must agree across a tool boundary gets ONE definition and a
    /// test that pins the boundary
    /// (`k-lint`'s `tests/outcome_vocabulary.rs`).
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Definite(Sign::Negative) => "negative",
            Self::Definite(Sign::Zero) => "zero",
            Self::Definite(Sign::Positive) => "positive",
            Self::Indeterminate => "indeterminate",
            Self::Invalid => "invalid",
            Self::Symbolic => "symbolic",
        }
    }
}

/// One recorded classification: the raw material of a margin
/// distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(feature = "probe")]
pub struct MarginSample {
    /// The predicate that classified the margin (the funnel's name).
    pub predicate: Predicate,
    /// The classified margin, in the predicate's units (meters for
    /// the geometric predicates; radians·arm-metered margins where a
    /// predicate documents an angular band — see each crate's
    /// predicate inventory).
    pub margin: f64,
    /// The band's coincidence threshold.
    pub band_zero: f64,
    /// The band's escalation threshold (= K·zero).
    pub band_escalate: f64,
    /// The classification outcome.
    pub outcome: SampleOutcome,
}

#[cfg(feature = "probe")]
impl MarginSample {
    /// **Decided on its sign alone**: classified against
    /// [`Band::least`], whose thresholds are the two least positive
    /// `f64`s and carry no unit. Such a decision is an exact order or a
    /// heuristic's choice, not a coincidence question against ε, so the
    /// margin has no scale a model's size could set. `[tolerance.margins]`
    /// makes a margin a length where it is classified against ε. A
    /// reader that asks how margins scale with the model reads this
    /// sample's outcome and not its magnitude.
    #[must_use]
    pub fn reads_sign_only(&self) -> bool {
        let least = Band::least();
        self.band_zero == least.zero() && self.band_escalate == least.escalate()
    }
}

/// Installs a fresh, empty sample sink for the current thread (dropping
/// any samples already recorded).
#[cfg(feature = "probe")]
pub fn start_recording() {
    SINK.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Removes the sink and returns everything recorded since
/// [`start_recording`]. Returns an empty vector if recording was never
/// started on this thread.
#[cfg(feature = "probe")]
pub fn take_samples() -> Vec<MarginSample> {
    SINK.with(|s| s.borrow_mut().take()).unwrap_or_default()
}

/// Records one sample if a sink is installed (called by [`Probe`]).
#[cfg(feature = "probe")]
fn record(margin: f64, band: Band, outcome: SampleOutcome) {
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut() {
            sink.push(MarginSample {
                predicate: CURRENT.with(Cell::get),
                margin,
                band_zero: band.zero(),
                band_escalate: band.escalate(),
                outcome,
            });
        }
    });
}

/// **Re-tags the sample just recorded as `outcome`** —
/// [`SampleOutcome::Symbolic`], the symbolic tier's door into the SAME
/// funnel population (`crate::sym`'s `Decide` impl calls it where the
/// tier overrides the numeric answer).
///
/// A re-tag rather than a second `record`, and that is the whole design:
/// `Sym<T>` asks its base scalar first (its domain refusal is clause 1
/// of the theorem), so at `Probe` the base scalar has ALREADY pushed the
/// sample with the margin it classified. Re-tagging keeps that margin —
/// a real number a reader can compare against the band — and keeps the
/// count exact, where recording a second row would double-count one
/// decision and inventing a margin would fabricate one.
///
/// No sink, or nothing recorded (every scalar but `Probe`): a no-op.
///
/// **The sample is named by INDEX, taken before the base scalar ran**,
/// never by position afterwards. `sink.last_mut()` was the first
/// spelling and it was wrong: at `Sym<Interval>` the base scalar records
/// nothing, so "the last sample" was whatever some earlier `Probe`
/// decision had left there — an unrelated row, and re-labelling an
/// `Indeterminate` one would have erased a rule-1 landing from the
/// population that exists to count them. [`sink_mark`] answers where
/// this decision's own sample WOULD go; re-tagging that index and only
/// when the base scalar actually filled it ties the two together by
/// construction.
#[cfg(feature = "probe")]
pub(crate) fn retag_at(mark: Option<usize>, outcome: SampleOutcome) {
    let Some(at) = mark else { return };
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut()
            // Exactly one sample since the mark, and it is at `at`: the
            // base scalar recorded this decision and nothing else did.
            // Any other length means the base recorded nothing (a
            // non-`Probe` base, so there is no row of ours to re-tag)
            // or more than one, which no single `sign_within` can do —
            // and in either case the honest move is to leave the
            // population alone.
            && sink.len() == at + 1
            && let Some(mine) = sink.get_mut(at)
        {
            mine.outcome = outcome;
        }
    });
}

/// The predicate name of the decision in flight — what [`Probe`]
/// records a sample under, read here by `crate::sym`'s shape report.
pub(crate) fn current_predicate() -> Predicate {
    CURRENT.with(Cell::get)
}

/// **Where the next recorded sample will land**, or `None` when no sink
/// is installed — the index [`retag_at`] re-tags.
///
/// Read BEFORE the base scalar decides, so the index names this
/// decision's own row rather than whatever happens to be last later.
#[cfg(feature = "probe")]
pub(crate) fn sink_mark() -> Option<usize> {
    SINK.with(|s| s.borrow().as_ref().map(Vec::len))
}

/// A transparent `f64` wrapper that records every sign classification —
/// the K-experiment recording scalar (module docs).
///
/// `Real` delegates every operation to the `f64` implementation
/// (through `<f64 as Real>`, so libm routing and all f64 semantics are
/// inherited verbatim); `Decide` delegates and records. Decisions are
/// therefore bit-identical to a plain `f64` run by construction.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "probe")]
pub struct Probe(pub f64);

#[cfg(feature = "probe")]
impl core::ops::Add for Probe {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Sub for Probe {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Mul for Probe {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Div for Probe {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self(self.0 / rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Neg for Probe {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// A point, as `f64` is: the K recorder's value is the comparison the
/// construction makes, and no box is read.
#[cfg(feature = "probe")]
impl crate::sym::LaneBox for Probe {
    fn over_a_box(self) -> Option<crate::Interval> {
        None
    }
}

#[cfg(feature = "probe")]
impl Real for Probe {
    /// **Never the same**: the recording scalar's K samples are its
    /// purpose, so no certificate is read by its support here; each is
    /// derived where it is asked, and records its margins.
    fn same_value(self, other: Self) -> bool {
        let _ = (self, other);
        false
    }

    /// **INEXACT**, `f64`'s verbatim: the recording scalar's value
    /// channel IS an `f64` and every comparison it makes is that
    /// `f64`'s.
    const WITNESS: crate::real::Witness = <f64 as Real>::WITNESS;

    const NAME: &'static str = "telemetry probe";

    type Carries<C: Clone + core::fmt::Debug + Send + Sync + 'static> = C;

    fn certified<D: crate::CertifyHalf<Self>>(
        half: D,
    ) -> Result<Self::Carries<D::Record>, D::Finding> {
        half.run()
    }

    type Admits<C: Clone + core::fmt::Debug + Send + Sync + 'static> = crate::real::Admission<C>;

    fn admitted<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        held: &crate::real::Admission<C>,
    ) -> &C {
        held.value()
    }

    type Expression = crate::real::NoExpression;

    fn expression(self) -> Option<crate::real::NoExpression> {
        None
    }

    /// The probe itself: it records the decisions its value meets.
    type Value = Self;

    fn without_tangent(self) -> Self {
        self
    }

    fn view<F: crate::value_view::OverScalar>(
        x: &F::At<Self>,
    ) -> crate::value_view::ValueView<'_, F::At<Self>> {
        crate::value_view::ValueView::Same(x)
    }

    fn from_f64(x: f64) -> Self {
        Self(x)
    }

    fn from_computed(x: f64) -> Self {
        Self(x)
    }

    fn from_place(x: f64) -> Self {
        Self(x)
    }

    fn from_bound(b: crate::predicate::HeldBound) -> Self {
        Self(b.get())
    }

    fn told_reading(&self) -> crate::told::Reading {
        crate::told::Reading::value(self.0)
    }

    /// The recording scalar's value channel IS an `f64`, so the
    /// registered-identity witness is `f64`'s verbatim
    /// ([`Real::register_equal`]) — inexact ([`Real::WITNESS`] above
    /// is `f64`'s too), so its refusal is `Disputed` and it never
    /// answers `Contradicted`.
    fn register_equal(self, other: Self, tol: Tol) -> crate::sym::SymRegistration {
        self.0.register_equal(other.0, tol)
    }

    fn zero() -> Self {
        Self(<f64 as Real>::zero())
    }

    fn one() -> Self {
        Self(<f64 as Real>::one())
    }

    fn pi() -> Self {
        Self(<f64 as Real>::pi())
    }

    fn tau() -> Self {
        Self(<f64 as Real>::tau())
    }

    fn sqrt(self) -> Self {
        Self(Real::sqrt(self.0))
    }

    fn difference_dot(q: [Self; 3], o: [Self; 3], n: [Self; 3]) -> Self {
        Self(f64::difference_dot(
            q.map(|x| x.0),
            o.map(|x| x.0),
            n.map(|x| x.0),
        ))
    }

    fn axis_foot(
        at: [Self; 3],
        by: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        r: Self,
    ) -> crate::AxisFoot<Self> {
        let f = |p: [Self; 3]| p.map(|x| x.0);
        let foot = f64::axis_foot(f(at), f(by), f(o), f(k), r.0);
        crate::AxisFoot {
            radial: foot.radial.map(Self),
            offset: Self(foot.offset),
        }
    }

    fn harmonic_belly(curve: crate::StoredHarmonic<Self>, o: [Self; 3], n: [Self; 3]) -> Self {
        Self(f64::harmonic_belly(
            curve.map(|x| x.0),
            o.map(|x| x.0),
            n.map(|x| x.0),
        ))
    }

    fn quartic_sign_algebra(p: Self, q_hat: Self, s: Self) -> [Self; 2] {
        f64::quartic_sign_algebra(p.0, q_hat.0, s.0).map(Self)
    }

    fn abs(self) -> Self {
        Self(Real::abs(self.0))
    }

    fn is_poison(self) -> bool {
        Real::is_poison(self.0)
    }

    fn is_bounded(self) -> bool {
        Real::is_bounded(self.0)
    }

    fn powi(self, n: i32) -> Self {
        Self(Real::powi(self.0, n))
    }

    fn sin_cos(self) -> (Self, Self) {
        let (s, c) = Real::sin_cos(self.0);
        (Self(s), Self(c))
    }

    fn less_sin(self) -> Self {
        Self(Real::less_sin(self.0))
    }

    fn tan(self) -> Self {
        Self(Real::tan(self.0))
    }

    fn asin(self) -> Self {
        Self(Real::asin(self.0))
    }

    fn acos(self) -> Self {
        Self(Real::acos(self.0))
    }

    fn atan(self) -> Self {
        Self(Real::atan(self.0))
    }

    fn atan2(self, x: Self) -> Self {
        Self(Real::atan2(self.0, x.0))
    }

    fn min(self, other: Self) -> Self {
        Self(Real::min(self.0, other.0))
    }

    fn max(self, other: Self) -> Self {
        Self(Real::max(self.0, other.0))
    }

    fn floor(self) -> Self {
        Self(Real::floor(self.0))
    }

    fn copysign(self, sign: Self) -> Self {
        Self(Real::copysign(self.0, sign.0))
    }

    fn select_le_zero(self, when_le: Self, when_gt: Self) -> Self {
        Self(Real::select_le_zero(self.0, when_le.0, when_gt.0))
    }
}

/// `Probe` brackets itself exactly, like `f64` (it IS an f64 with a
/// recorder attached; delegation is exact, so the bracket is the
/// value). Needed so `Bounds`-bounded construction sugar (e.g. the
/// profile fillet constructor) runs at the recording scalar.
#[cfg(feature = "probe")]
impl Bounds for Probe {
    fn ends(self) -> Option<crate::Ends> {
        Bounds::ends(self.0)
    }
}

/// `Probe` certifies exactly as `f64` does, and for the same reason: it
/// IS an `f64` with a recorder attached, so its value is its whole
/// domain-violation channel and it refuses on NaN and only on NaN.
/// Delegating rather than restating the test is what keeps the two in
/// step: a `--features probe` build that refused where the `f64` build
/// certifies, or certified where it refuses, is precisely the divergence
/// D9 forbids of this scalar.
#[cfg(feature = "probe")]
impl crate::real::CertifiedEnclosure for Probe {
    fn bracket_read(self) -> crate::Interval {
        crate::real::CertifiedEnclosure::bracket_read(self.0)
    }

    const DOOR: bool = false;

    /// No door: the enclosure is its read.
    fn door_bracket(self) -> Option<(f64, f64)> {
        None
    }

    fn certified_bracket(self) -> Option<crate::Ends> {
        crate::real::CertifiedEnclosure::certified_bracket(self.0)
    }

    fn carried<C: Clone + core::fmt::Debug + Send + Sync + 'static>(record: C) -> C {
        record
    }

    fn held<C: Clone + core::fmt::Debug + Send + Sync + 'static>(held: &C) -> &C {
        held
    }

    fn admit<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        value: C,
        _: crate::real::door::AdmitDoor,
    ) -> crate::real::Admission<C> {
        crate::real::Admission::of(value)
    }
}

/// `Probe` locates spans through its `f64` (module docs of
/// [`crate::spline::locate`]): it IS an `f64` with a recorder, and span
/// selection is structure selection, not a recorded decision — no
/// margin sample is emitted (span choice never drives topology). The
/// one branch it takes, locating nothing at NaN, is a poison test on
/// the value, not a margin compared against a band, so it records
/// nothing either.
#[cfg(feature = "probe")]
impl crate::spline::SpanLocate for Probe {
    fn locate_spans<'a>(
        self,
        knots: &'a crate::spline::KnotVector,
    ) -> Option<crate::spline::SpanSet<'a>> {
        crate::spline::SpanLocate::locate_spans(self.0, knots)
    }

    fn enclosure_hull(self, _other: Self) -> Self {
        // Unreachable through the evaluators (single-span locator, like
        // f64); total anyway — poison, never a fabricated value.
        Self(f64::NAN)
    }

    fn point_value(self) -> Option<f64> {
        crate::spline::SpanLocate::point_value(self.0)
    }

    fn plain_constant(self) -> Option<f64> {
        crate::spline::SpanLocate::plain_constant(self.0)
    }

    fn split_projective<A: crate::spline::ProjectiveSplit<Self>>(arm: A) -> A::Out {
        arm.projective()
    }
}

#[cfg(feature = "probe")]
impl Decide for Probe {
    fn sign_within(self, against: impl Into<Against>) -> Result<Decided, Indeterminate> {
        let against = against.into();
        let outcome = self.0.sign_within(against);
        let sample = match &outcome {
            Ok(decided) => SampleOutcome::Definite(decided.sign),
            Err(e) if e.margin.is_invalid() => SampleOutcome::Invalid,
            Err(_) => SampleOutcome::Indeterminate,
        };
        record(self.0, against.band(), sample);
        outcome
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::scope::*;
    use crate::tolerance::Tol;

    crate::decisions! {
        /// What this file's rows decide.
        enum StatsAsked {
            Claim,
            LaneGate,
            LaneStraddle,
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// How far inside its bound a claim's length stands, in ε:
    /// points, and enclosures between each two of them.
    fn margins() -> Vec<(f64, f64)> {
        let at = [
            -40.0, -10.5, -9.0, -3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 9.0, 10.5, 40.0,
        ];
        at.into_iter()
            .flat_map(|lo| at.into_iter().map(move |hi| (lo, hi)))
            .filter(|(lo, hi)| lo <= hi)
            .collect()
    }

    /// **[`decide_bound`] answers more than [`decide`] and never
    /// otherwise.** Over every enclosure, and at the points at `f64` too:
    /// it holds where the worst end is no more than ε past the bound,
    /// fails where the best is K·ε past, and is undecided between; where
    /// `decide` answers, the two agree; and a claim held both ways is
    /// exactly `decide`'s Zero, which is what `=` is. What it leaves
    /// undecided is `decide`'s own refusal, whole. Red where the claim is
    /// read against both sides, where the sides are swapped, or where a
    /// Zero does not hold.
    #[test]
    fn a_claim_on_a_bound_is_undecided_only_past_it() {
        use crate::interval::Interval;
        let (band, eps) = (band(), Tol::witness().eps());
        let mut settled = 0;
        for (lo, hi) in margins() {
            let within = Interval::from_bounds(lo * eps, hi * eps);
            let (one, two) = (
                decide_bound(StatsAsked::Claim, Margin::of(within), band),
                decide(StatsAsked::Claim, Margin::of(within), band),
            );
            let rule = crate::test_support::claim_on_a_bound((lo * eps, hi * eps), band);
            assert_eq!(one.as_ref().ok(), rule.as_ref(), "[{lo}, {hi}] ε inside");
            match (&one, &two) {
                (Ok(kept), Ok(sign)) => {
                    assert_eq!(*kept == Kept::Fails, *sign == Sign::Negative);
                }
                (Ok(kept), Err(_)) => {
                    assert_eq!(*kept, Kept::Holds, "[{lo}, {hi}]: only a hold is new");
                    settled += 1;
                }
                (Err(one), Err(two)) => assert_eq!(one, two, "[{lo}, {hi}]"),
                (Err(_), Ok(sign)) => panic!("[{lo}, {hi}] was decided {sign:?}"),
            }
            let mirror = decide_bound(StatsAsked::Claim, Margin::of(-within), band);
            assert_eq!(
                (one.as_ref().ok(), mirror.as_ref().ok())
                    == (Some(&Kept::Holds), Some(&Kept::Holds)),
                two == Ok(Sign::Zero),
                "[{lo}, {hi}]: `=` is both claims"
            );
            if lo == hi {
                let at_f64 = decide_bound(StatsAsked::Claim, Margin::of(lo * eps), band);
                assert_eq!(at_f64.ok(), one.ok(), "{lo} at f64");
            }
        }
        assert!(settled > 0, "no undecided margin was settled");
    }

    /// **The reading turns at the band's zero, to the ulp**: a margin that
    /// reaches past its bound by exactly `zero` holds however far inside
    /// it reaches, and one ulp further is undecided.
    #[test]
    fn a_claim_on_a_bound_turns_at_the_bands_zero() {
        use crate::interval::Interval;
        let z = band().zero();
        for hi in [z, 1.0] {
            let read = |lo: f64| {
                decide_bound(
                    StatsAsked::Claim,
                    Margin::of(Interval::from_bounds(lo, hi)),
                    band(),
                )
                .ok()
            };
            assert_eq!(read(-z), Some(Kept::Holds), "to {hi}");
            assert_eq!(read((-z).next_down()), None, "to {hi}");
        }
    }

    /// **A margin that did not evaluate decides no claim**, and one with
    /// no lower end holds none.
    #[test]
    fn a_claim_on_a_poisoned_margin_is_undecided() {
        use crate::interval::Interval;
        let read = |e: Result<Kept, crate::Escalation<StatsAsked>>| {
            e.map_err(|e| e.source().margin.is_invalid())
        };
        assert_eq!(
            read(decide_bound(
                StatsAsked::Claim,
                Margin::of(f64::NAN),
                band()
            )),
            Err(true)
        );
        let undefined = Interval::from_bounds(-2.0, -1.0).sqrt();
        assert_eq!(
            read(decide_bound(
                StatsAsked::Claim,
                Margin::of(undefined),
                band()
            )),
            Err(true)
        );
        let entire = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
        assert_eq!(
            read(decide_bound(StatsAsked::Claim, Margin::of(entire), band())),
            Err(false)
        );
    }

    /// **A claim logs one decision**, under its site's name: the sign the
    /// margin has, `Zero` where it holds with no sign of its own, and an
    /// escalation where the claim is undecided.
    #[test]
    fn a_claim_logs_one_decision() {
        let eps = Tol::witness().eps();
        let log = |within: f64| {
            let bracket = Bracket::open();
            let _ = decide_bound_flagged(StatsAsked::Claim, within * eps, band(), "F16");
            let r = bracket.finish();
            let signs: Vec<_> = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            (signs, r.escalations.len())
        };
        assert_eq!(
            log(40.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Positive)], 0)
        );
        assert_eq!(
            log(3.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Zero)], 0)
        );
        assert_eq!(
            log(0.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Zero)], 0)
        );
        assert_eq!(log(-3.0), (vec![], 1));
        assert_eq!(
            log(-40.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Negative)], 0)
        );
    }

    /// [`SampleOutcome::ALL`] lists every variant, proven by matching on
    /// each one: a variant added without a roster entry stops compiling
    /// here rather than leaving whatever derives from `ALL` silently
    /// short — which is exactly how `tools/k-lint`'s accepted-token list
    /// came to be missing the symbolic tier's token.
    #[cfg(feature = "probe")]
    #[test]
    fn all_lists_every_variant_and_every_token_is_distinct() {
        for o in SampleOutcome::ALL {
            // Exhaustive by construction: a new variant reds here.
            let seen = match o {
                SampleOutcome::Definite(Sign::Negative)
                | SampleOutcome::Definite(Sign::Zero)
                | SampleOutcome::Definite(Sign::Positive)
                | SampleOutcome::Indeterminate
                | SampleOutcome::Invalid
                | SampleOutcome::Symbolic => true,
            };
            assert!(seen, "{o:?} is listed in ALL");
        }
        let mut tokens: Vec<&str> = SampleOutcome::ALL.iter().map(|o| o.token()).collect();
        let before = tokens.len();
        tokens.sort_unstable();
        tokens.dedup();
        assert_eq!(
            tokens.len(),
            before,
            "two outcomes share a token, so a CSV reader cannot tell them apart: {tokens:?}"
        );
    }

    /// The decision door at the recording scalar delegates to `f64`
    /// exactly — `Probe` IS an `f64` with a recorder attached, and a
    /// door that answered differently under `--features probe` would be
    /// precisely the divergence the delegation exists to prevent. The
    /// door records nothing: it is a value operation, not a predicate.
    #[cfg(feature = "probe")]
    #[test]
    fn select_le_zero_delegates_to_f64_and_records_nothing() {
        let bracket = Bracket::open();
        for d in [-1.0f64, -0.0, 0.0, 1.0, f64::NAN] {
            let got = Real::select_le_zero(Probe(d), Probe(7.0), Probe(9.0));
            let want = <f64 as Real>::select_le_zero(d, 7.0, 9.0);
            assert_eq!(got.0.to_bits(), want.to_bits(), "at d = {d}");
        }
        assert!(
            bracket.finish().verdicts.is_empty(),
            "the door is not a predicate"
        );
    }

    /// A verdict and the point margin it was decided on.
    fn read(sign: Sign, m: f64) -> Decided {
        Decided {
            sign,
            margin: MarginDiag::value(m),
        }
    }

    /// **Two decided bounds that straddle the band are one escalation on
    /// the frame, carrying their enclosure**: a lower bound within the
    /// zero band below an upper past the escalation band, a lower past it
    /// on the negative side below an upper within it, and the two past it
    /// on opposite sides. Every reading sits at the band's own multiples,
    /// so each ε row places them alike.
    #[test]
    fn a_straddle_logs_the_enclosure_of_its_two_bounds() {
        let band = band();
        let (zero, past) = (0.5 * band.zero(), 3.0 * band.escalate());
        for (lower, upper) in [
            (read(Sign::Zero, zero), read(Sign::Positive, past)),
            (read(Sign::Zero, -zero), read(Sign::Positive, past)),
            (read(Sign::Negative, -past), read(Sign::Zero, zero)),
            (
                read(Sign::Negative, -past),
                read(Sign::Positive, 2.0 * past),
            ),
        ] {
            let bracket = Bracket::open();
            let got = straddle(StatsAsked::LaneStraddle, lower, upper, band).erased();
            let recorded = bracket.finish();
            let label = format!("{lower:?}, {upper:?}");
            let (crate::ErrorTextReading::Value(lo), crate::ErrorTextReading::Value(hi)) = (
                lower.margin.diagnostic_f64_for_error_text(),
                upper.margin.diagnostic_f64_for_error_text(),
            ) else {
                unreachable!("point readings")
            };
            assert_eq!(
                got.margin,
                MarginDiag::enclosure(lo, hi),
                "{label}: the enclosure"
            );
            assert_eq!(got.predicate, Some(StatsAsked::LaneStraddle.erased()));
            assert!(!got.terminal_sliver, "{label}: curable");
            assert!(recorded.verdicts.is_empty(), "the door classifies nothing");
            assert_eq!(
                recorded.escalations,
                vec![Escalation { source: got }],
                "{label}: on the frame, once"
            );
        }
    }

    /// Two enclosures hull to the lower of their lower ends and the higher
    /// of their upper ends.
    #[test]
    fn a_straddle_of_two_enclosures_spans_both() {
        let band = band();
        let (z, p) = (band.zero(), band.escalate());
        let got = straddle(
            StatsAsked::LaneStraddle,
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::enclosure(-0.5 * z, 0.25 * z),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::enclosure(2.0 * p, 3.0 * p),
            },
            band,
        )
        .erased();
        assert_eq!(got.margin, MarginDiag::enclosure(-0.5 * z, 3.0 * p));
    }

    /// **What the straddle door refuses, loudly**: two bounds that agree
    /// (both past the band on one side, or both within the zero band), a
    /// lower bound decided above its upper one, a verdict its margin does
    /// not support (a `Positive` within the band, a `Zero` past it), and a
    /// poisoned bound.
    #[test]
    fn the_straddle_door_refuses_what_is_no_straddle() {
        let band = band();
        let (zero, past) = (0.5 * band.zero(), 3.0 * band.escalate());
        let cases = [
            (read(Sign::Positive, past), read(Sign::Positive, 2.0 * past)),
            (read(Sign::Zero, -zero), read(Sign::Zero, zero)),
            (read(Sign::Positive, past), read(Sign::Zero, zero)),
            (read(Sign::Zero, zero), read(Sign::Positive, zero)),
            (read(Sign::Zero, past), read(Sign::Positive, 2.0 * past)),
            (
                Decided {
                    sign: Sign::Zero,
                    margin: MarginDiag::INVALID,
                },
                read(Sign::Positive, past),
            ),
        ];
        for (lower, upper) in cases {
            let got =
                std::panic::catch_unwind(|| straddle(StatsAsked::LaneStraddle, lower, upper, band));
            let Err(cause) = got else {
                panic!("{lower:?}, {upper:?}: logged as a straddle");
            };
            let said = cause.downcast::<String>().map(|s| *s).unwrap_or_default();
            assert!(said.contains("a straddle is two decided bounds"), "{said}");
        }
    }

    /// **A gate's rejection of a verdict already reached** records one
    /// escalation and no verdict, and carries the decided margin tagged
    /// with the decided sign — the shape [`decide_positive`] mints for
    /// the same verdict.
    #[test]
    fn a_gate_rejection_logs_once_with_the_decided_margin() {
        let band = band();
        let gated = {
            let bracket = Bracket::open();
            let got = decide_positive(StatsAsked::LaneGate, Margin::of(0.25 * band.zero()), band)
                .unwrap_err();
            (got.erased(), bracket.finish())
        };
        let bracket = Bracket::open();
        let got = gate_rejection(
            StatsAsked::LaneGate,
            read(Sign::Zero, 0.25 * band.zero()),
            band,
            SizedPass::Positive,
        )
        .erased();
        let recorded = bracket.finish();
        assert_eq!(got, gated.0, "the gate door's own rejection");
        assert_eq!(got.margin.rejected_sign(), Some(Sign::Zero));
        assert!(
            recorded.verdicts.is_empty(),
            "the verdict was recorded where it was reached"
        );
        assert_eq!(recorded.escalations, vec![Escalation { source: got }]);
        assert_eq!(gated.1.escalations, recorded.escalations);
    }

    /// **What the gate-rejection door refuses, loudly**: a verdict the
    /// pass set admits, and a verdict its margin does not support — a
    /// `Zero` past the band, a `Positive` within it, a `Negative` on a
    /// positive margin, and a poisoned margin.
    #[test]
    fn the_gate_rejection_door_refuses_what_is_no_rejection() {
        let band = band();
        let past = 3.0 * band.escalate();
        let cases = [
            (read(Sign::Positive, past), SizedPass::NonNegative),
            (read(Sign::Zero, past), SizedPass::Positive),
            (read(Sign::Positive, 0.5 * band.zero()), SizedPass::Negative),
            (read(Sign::Negative, past), SizedPass::Positive),
            (
                Decided {
                    sign: Sign::Zero,
                    margin: MarginDiag::INVALID,
                },
                SizedPass::Positive,
            ),
        ];
        for (decided, passes) in cases {
            let got = std::panic::catch_unwind(|| {
                gate_rejection(StatsAsked::LaneGate, decided, band, passes)
            });
            let Err(cause) = got else {
                panic!("{decided:?} under {passes:?}: logged as a rejection");
            };
            let said = cause.downcast::<String>().map(|s| *s).unwrap_or_default();
            assert!(said.contains("a rejection is of a verdict"), "{said}");
        }
    }
}
