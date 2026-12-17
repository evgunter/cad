//! Margin-statistics collection for the K-value experiments — a
//! recording wrapper, not telemetry infrastructure (Q1's "ambiguity
//! constant K" residue). One recorder serves every crate's decisions;
//! there is no second one.
//!
//! Every decision the kernel makes goes through one funnel, [`decide`]:
//! it notes the predicate's static name in a thread-local, classifies
//! the margin through the one sanctioned door ([`Decide::sign_within`]),
//! and attaches the name to any indeterminate outcome. Each deciding
//! crate re-exports or wraps this funnel as its single greppable
//! `sign_within` call site (the `geom-brep` funnel pattern), so a
//! [`Probe`]-lane run tags every sample with its real predicate name —
//! `<unnamed>` is unreachable from shipped decide paths.
//!
//! Every classifying door — [`decide`], [`decide_reported`],
//! [`decide_flagged`], [`decide_magnitude`], the
//! gates ([`decide_positive`], [`decide_negative`], [`decide_nonzero`]),
//! and the least-band doors [`prove`] (a proof's inequality, logged) and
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

use crate::predicate::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, MarginTerms, Sign, SizedPass,
};
use crate::real::Real;
use crate::scope::{
    Verdict, count_decision, current_role, record_escalation, record_verdict, unlogged,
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
    static CURRENT: Cell<&'static str> = const { Cell::new(crate::UNNAMED_PREDICATE) };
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
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    classify_quoting(name, margin, band, |source| source)
}

/// The one classification body. [`classify`] is this with the
/// escalation left as classified; a row whose refusal quotes another
/// reading of the same decision ([`decide_across`]'s far row, which
/// quotes the bracket's floor) has it minted as `quote` restates it.
/// `quote` keeps the predicate, the band and the classifier's verdict on
/// subdivision, and the verdict channel never sees it.
fn classify_quoting<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
    quote: impl FnOnce(Indeterminate) -> Indeterminate,
) -> Result<Decided, Indeterminate> {
    count_decision();
    // The name is SCOPED to this classification: it is restored on the
    // way out, so a decision taken outside any named door (a bare
    // `sign_within`, a comparison inside a builder) is recorded under
    // the unnamed default and never charged to whichever predicate
    // happened to classify last. M10-8's shape report was charging each
    // replay's first decisions to the previous replay's last predicate
    // until this was scoped (`assert_bound` read 9 decisions for 1).
    let prev = CURRENT.with(|c| c.replace(name));
    let outcome = margin.sign_within(band).map_err(|e| e.with_predicate(name));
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
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    /// One watched margin the funnel classified.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Hit {
        /// The predicate that classified it.
        pub predicate: &'static str,
        /// The watched value it read.
        pub margin: f64,
    }

    pub(crate) struct Inner {
        values: Vec<u64>,
        hits: Vec<Hit>,
    }

    pub(crate) type Shared = Arc<Mutex<Inner>>;

    thread_local! {
        static WATCH: RefCell<Option<Shared>> = const { RefCell::new(None) };
    }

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

    /// The funnel's note of one classified margin.
    pub(crate) fn note(name: &'static str, margin: MarginDiag) {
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
fn identity_pass(name: &str) -> bool {
    let list = IDENTITY_PASS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    !list.is_empty() && list.split(',').any(|n| n.trim() == name)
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
    name: &'static str,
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
    name: &'static str,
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
pub fn gate_rejection(
    name: &'static str,
    decided: Decided,
    band: Band,
    passes: SizedPass,
) -> Indeterminate {
    let Decided { sign, margin } = decided;
    if !margin.admits_verdict(sign, band) || passes.admits(sign) {
        unreachable!(
            "`{name}` handed the gate a {sign:?} verdict on {margin:e} against the band \
             ({:e}, {:e}) with pass set {passes:?}: a rejection is of a verdict the funnel \
             reached on that margin, and one the gate does not pass",
            band.zero(),
            band.escalate()
        )
    }
    mint_rejection(name, decided, band, passes)
}

/// The one mint of a gate's rejection, and its record on the frame.
fn mint_rejection(
    name: &'static str,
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
pub fn straddle(name: &'static str, lower: Decided, upper: Decided, band: Band) -> Indeterminate {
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
                "`{name}` handed the straddle door a lower bound {:?} on {:e} and an upper \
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
    record_escalation(Indeterminate {
        margin,
        band,
        predicate: Some(name),
        terminal_sliver: false,
    })
}

/// **One check named for the recorder and NOT logged**: [`unlogged`]
/// around a single classification. Its sites are a ruled decision that
/// is not part of what a certificate states, such as `geom_brep`'s
/// pcurve schedule on a `Harmonic` row, which cross-checks check 4's
/// closed form at the driver's point witness and not at the box leaf
/// (C4; ledger row F20), and limb 2's image-miss tell, which names a
/// refusal the certificate has already made (ledger row F21).
pub fn check_unlogged<T: Decide>(
    name: &'static str,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, Indeterminate> {
    unlogged(ledger_row, || classify(name, Margin::of(margin), band)).map(|d| d.sign)
}

/// The one classification funnel of the kernel: notes `name` for the
/// recorder, classifies `margin` against `band`, and names any
/// indeterminate outcome. Every deciding crate routes its predicates
/// through this function (directly or via a thin crate-local wrapper).
/// The shipped `sign_within` call outside [`Probe`] is the private
/// `classify` these doors delegate to — **exactly one**, which is what
/// makes the greppability claim true rather than approximately true;
/// each door carrying its own copy is what made it false before.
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
pub fn decide<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, Indeterminate> {
    classify(name, margin, band).map(|d| d.sign)
}

/// **[`decide`] for a decision on a size the user may intend that
/// passes only `passes`**: the same classification and record, with an
/// undecided reading tagged with the pass set, so its sized ending
/// offers a tighter tolerance only on the side a smaller tolerance
/// decides passing (D4 ¶1 (i)). A margin in band on a refused side
/// shows no size, and offers none.
///
/// # Errors
///
/// [`decide`]'s, its reading tagged with `passes`.
pub fn decide_passing<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
) -> Result<Sign, Indeterminate> {
    decide(name, margin, band).map_err(|e| e.undecided_passing(passes))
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
pub fn prove<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
) -> Result<Sign, Indeterminate> {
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
pub fn param_order<T: Decide>(name: &'static str, s: T, t: T) -> Result<Sign, Indeterminate> {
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
    name: &'static str,
    margin: Margin<T, A>,
    ledger_row: &'static str,
) -> Pick {
    choose_at(name, margin, ledger_row, Band::least())
}

/// [`choose`] on a band the caller names: an order that has always been
/// read on another band than the least (`geom-brep`'s
/// `chart_singularity` order of two distances, F53, on
/// [`Band::enclosure_sign`]) keeps it, and reads through the one door.
pub fn choose_at<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    ledger_row: &'static str,
    band: Band,
) -> Pick {
    match unlogged(ledger_row, || classify(name, margin, band)).map(|d| d.sign) {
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
pub fn decide_reported<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    classify(name, margin, band)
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
pub fn decide_flagged<T: Decide>(
    name: &'static str,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, Indeterminate> {
    // Nothing computes with the row at runtime, by design: it is read
    // from the source text by `geom-core/tests/flagged_census.rs`, which
    // is where a citation can be checked against the document it cites.
    let _ = ledger_row;
    classify(name, Margin::of(margin), band).map(|d| d.sign)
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
pub fn decide_flagged_reported<T: Decide>(
    name: &'static str,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Decided, Indeterminate> {
    let _ = ledger_row;
    classify(name, Margin::of(margin), band)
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
pub fn decide_positive<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), Indeterminate> {
    classify_gated(name, margin, band, SizedPass::Positive, |sign| match sign {
        Sign::Positive => Some(()),
        Sign::Zero | Sign::Negative => None,
    })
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
pub fn decide_negative<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), Indeterminate> {
    classify_gated(name, margin, band, SizedPass::Negative, |sign| match sign {
        Sign::Negative => Some(()),
        Sign::Zero | Sign::Positive => None,
    })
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
pub fn decide_nonzero<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<NonzeroSign, Indeterminate> {
    classify_gated(name, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
}

/// [`decide_nonzero`], keeping the reporting margin the passing sign was
/// decided on, as [`decide_magnitude_reported`] keeps it: for a verdict a
/// later refusal quotes.
///
/// # Errors
///
/// As [`decide_nonzero`].
pub fn decide_nonzero_reported<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(NonzeroSign, MarginDiag), Indeterminate> {
    classify_gated_reported(name, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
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
pub fn decide_magnitude<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Magnitude, Indeterminate> {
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
pub fn decide_magnitude_reported<T: Decide, A: MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(Magnitude, MarginDiag), Indeterminate> {
    let Decided { sign, margin } = classify(name, margin, band)?;
    match sign {
        Sign::Zero => Ok((Magnitude::Zero, margin)),
        Sign::Positive => Ok((Magnitude::Positive, margin)),
        Sign::Negative => unreachable!(
            "`{name}` decided a magnitude Negative (margin {margin:e}, band ({:e}, {:e})): the \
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
pub fn decide_across<T: Decide>(
    names: [&'static str; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<Sign, Indeterminate> {
    decide_across_reported(names, datum, swing, band).map(|(sign, _)| sign)
}

/// [`decide_across`] with the margin the `far` row was decided on: the
/// Zero verdict's own margin where the row reads Zero, the margin the
/// floor stood past otherwise.
///
/// # Errors
///
/// As [`decide_across`].
pub fn decide_across_reported<T: Decide>(
    [far, floor]: [&'static str; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<(Sign, MarginDiag), Indeterminate> {
    let swing = swing.abs();
    let Decided { sign, margin } =
        classify_quoting(far, Margin::of(datum.abs() + swing), band, |source| {
            quoting_floor(source, (datum.abs() - swing).max(T::zero()), band)
        })?;
    match sign {
        Sign::Zero => Ok((Sign::Zero, margin)),
        Sign::Positive => {
            let near = (datum - swing).max(T::zero()) + (datum + swing).min(T::zero());
            Ok(match decide_nonzero(floor, Margin::of(near), band)? {
                NonzeroSign::Positive => (Sign::Positive, margin),
                NonzeroSign::Negative => (Sign::Negative, margin),
            })
        }
        Sign::Negative => unreachable!(
            "`{far}` decided a far row Negative (margin {margin:e}, band ({:e}, {:e})): a \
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
    let quoted = Indeterminate {
        margin: floor,
        ..source
    };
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
pub fn gate_measured<T: Real>(
    name: &'static str,
    value: T,
    band: Band,
) -> Result<T, Indeterminate> {
    if value.is_poison() {
        return Err(record_escalation(Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: Some(name),
            terminal_sliver: false,
        }));
    }
    Ok(value)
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
    pub predicate: &'static str,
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
pub(crate) fn current_predicate() -> &'static str {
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
    fn lo(self) -> f64 {
        self.0
    }

    fn hi(self) -> f64 {
        self.0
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
    fn certified_bracket(self) -> Option<(f64, f64)> {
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
    fn sign_within(self, band: Band) -> Result<Decided, Indeterminate> {
        let outcome = self.0.sign_within(band);
        let sample = match &outcome {
            Ok(decided) => SampleOutcome::Definite(decided.sign),
            Err(e) if e.margin.is_invalid() => SampleOutcome::Invalid,
            Err(_) => SampleOutcome::Indeterminate,
        };
        record(self.0, band, sample);
        outcome
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::scope::*;
    use crate::tolerance::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn names(r: &Recorded) -> Vec<&'static str> {
        r.verdicts.iter().map(|v| v.predicate).collect()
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

    #[test]
    fn verdict_log_records_definite_signs_in_decision_order() {
        let b = band();
        let bracket = Bracket::open();
        assert_eq!(decide("vlog_a", Margin::of(1.0f64), b), Ok(Sign::Positive));
        assert_eq!(decide("vlog_b", Margin::of(-1.0f64), b), Ok(Sign::Negative));
        assert_eq!(decide("vlog_c", Margin::of(0.0f64), b), Ok(Sign::Zero));
        let log = bracket.finish();
        assert_eq!(
            log.verdicts,
            vec![
                Verdict {
                    predicate: "vlog_a",
                    sign: Sign::Positive,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: "vlog_b",
                    sign: Sign::Negative,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: "vlog_c",
                    sign: Sign::Zero,
                    role: Role::Choice,
                },
            ]
        );
        assert!(log.escalations.is_empty());
    }

    /// An indeterminate outcome is not a verdict; it is an escalation,
    /// recorded in the same frame with the `Indeterminate` the
    /// predicate produced, so a consumer reads it without matching on
    /// whatever error the op wrapped it in. With no bracket open,
    /// nothing records anywhere.
    #[test]
    fn indeterminate_outcomes_are_escalations_and_nothing_records_outside_a_bracket() {
        let b = band();
        assert_eq!(open_frames(), 0);
        // No bracket: decisions record nothing, and the stack stays empty.
        assert_eq!(decide("vlog_d", Margin::of(2.0f64), b), Ok(Sign::Positive));
        assert_eq!(open_frames(), 0);
        let bracket = Bracket::open();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let escalated = decide("vlog_e", Margin::of(mid), b).unwrap_err();
        assert_eq!(decide("vlog_f", Margin::of(-1.0f64), b), Ok(Sign::Negative));
        let log = bracket.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, "vlog_f");
        assert_eq!(log.escalations, vec![Escalation { source: escalated }]);
        assert_eq!(log.escalations[0].predicate(), "vlog_e");
        assert_eq!(log.escalations[0].source.predicate, Some("vlog_e"));
        assert_eq!(open_frames(), 0);
    }

    /// **The unlogged scope reaches neither channel of the caller's
    /// frame**: a verdict and an escalation taken inside it are gone,
    /// the decisions on either side of it are kept in order, and the
    /// scope's own frame is closed on the way out.
    #[test]
    fn an_unlogged_scope_discards_its_verdicts_and_escalations() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let bracket = Bracket::open();
        assert_eq!(
            decide("scope_before", Margin::of(1.0f64), b),
            Ok(Sign::Positive)
        );
        let inside = unlogged("F41", || {
            assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
            (
                decide("scope_verdict", Margin::of(-1.0f64), b),
                decide("scope_escalation", Margin::of(mid), b).is_err(),
                check_unlogged("scope_check", -1.0f64, b, "F41"),
            )
        });
        assert_eq!(
            inside,
            (Ok(Sign::Negative), true, Ok(Sign::Negative)),
            "the scope hands its readings back unchanged"
        );
        assert_eq!(
            decide("scope_after", Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        let log = bracket.finish();
        let names: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
        assert_eq!(names, ["scope_before", "scope_after"]);
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        assert_eq!(open_frames(), 0);
    }

    /// **The route scope forwards a refusal's escalations and nothing
    /// else**: a verdict taken inside [`unlogged_but_escalations`] is
    /// gone either way, and its escalation reaches the caller's frame
    /// where the scope's outcome is a refusal and not where it decided.
    /// Red where the scope drops a refusal's escalations ([`unlogged`]'s
    /// rule), forwards a decision's, or keeps its verdicts.
    #[test]
    fn a_route_scope_forwards_a_refusals_escalations_and_drops_its_verdicts() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for refused in [true, false] {
            let bracket = Bracket::open();
            assert_eq!(
                decide("route_before", Margin::of(1.0f64), b),
                Ok(Sign::Positive)
            );
            let inside = unlogged_but_escalations(
                "F54",
                || {
                    assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
                    (
                        decide("route_verdict", Margin::of(-1.0f64), b),
                        decide("route_escalation", Margin::of(mid), b).is_err(),
                    )
                },
                |_| refused,
            );
            assert_eq!(
                inside,
                (Ok(Sign::Negative), true),
                "the scope hands its readings back"
            );
            let log = bracket.finish();
            let names: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
            assert_eq!(names, ["route_before"], "refused {refused}");
            let escalated: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
            let want: &[Option<&str>] = if refused {
                &[Some("route_escalation")]
            } else {
                &[]
            };
            assert_eq!(escalated, want, "refused {refused}");
            assert_eq!(open_frames(), 0);
        }
    }

    /// The K stream does not move across the scope: its samples reach
    /// the caller's sink under their own predicate names.
    #[cfg(feature = "probe")]
    #[test]
    fn an_unlogged_scope_keeps_every_sample_under_its_name() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        start_recording();
        unlogged("F41", || {
            let _ = decide("scope_sample_a", Margin::of(Probe(1.0)), b);
            let _ = check_unlogged("scope_sample_b", Probe(mid), b, "F41");
        });
        let got: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.predicate, s.margin))
            .collect();
        assert_eq!(got, [("scope_sample_a", 1.0), ("scope_sample_b", mid)]);
    }

    /// **The nesting row**: an inner bracket records into its own
    /// frame and leaves the outer one exactly as it was, and the outer
    /// frame receives only the decisions made outside the inner one.
    #[test]
    fn a_nested_bracket_records_its_own_frame_and_leaves_the_outer_untouched() {
        let b = band();
        let outer = Bracket::open();
        decide("vlog_g", Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        assert_eq!(open_frames(), 2);
        decide("vlog_h", Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide("vlog_i", Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        assert_eq!(names(&inner_log), ["vlog_h"]);
        assert_eq!(names(&outer_log), ["vlog_g", "vlog_i"]);
        assert_eq!(open_frames(), 0);
    }

    /// A bracket dropped without `finish` still pops its frame: what it
    /// recorded is gone, and the frame beneath it is the innermost
    /// again.
    #[test]
    fn a_dropped_bracket_pops_its_frame() {
        let b = band();
        let outer = Bracket::open();
        {
            let _inner = Bracket::open();
            decide("vlog_j", Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 2);
        }
        assert_eq!(open_frames(), 1);
        decide("vlog_k", Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, "vlog_k");
        assert_eq!(open_frames(), 0);
    }

    /// A panic unwinding through a bracketed region pops the frame on
    /// the way out (the guard's `Drop` runs during unwinding), so the
    /// thread's stack is empty again once the panic is caught and the
    /// next bracket starts from a clean stack.
    #[test]
    fn a_panic_unwinding_through_a_bracket_pops_its_frame() {
        let b = band();
        let unwound = std::panic::catch_unwind(|| {
            let _bracket = Bracket::open();
            decide("vlog_l", Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 1);
            panic!("unwinding through the bracket");
        });
        assert!(unwound.is_err());
        assert_eq!(open_frames(), 0);
        let after = Bracket::open();
        decide("vlog_m", Margin::of(1.0f64), b).unwrap();
        let log = after.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, "vlog_m");
    }

    /// **Out-of-order closes are defined, in every profile.** The outer
    /// bracket closed first takes its own frame and discards the open
    /// inner one's; the inner guard, closed later on a stack that no
    /// longer holds its frame, pops nothing and returns an empty record
    /// — it never takes the frame beneath.
    #[test]
    fn an_outer_bracket_closed_first_discards_the_inner_frame_and_the_inner_pops_nothing() {
        let b = band();
        let base = Bracket::open();
        decide("vlog_base", Margin::of(1.0f64), b).unwrap();
        let outer = Bracket::open();
        decide("vlog_p", Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        decide("vlog_q", Margin::of(1.0f64), b).unwrap();
        let got_outer = outer.finish();
        assert_eq!(
            names(&got_outer),
            ["vlog_p"],
            "the outer returns its own frame only"
        );
        assert_eq!(open_frames(), 1);
        decide("vlog_after", Margin::of(1.0f64), b).unwrap();
        let got_inner = inner.finish();
        assert_eq!(got_inner, Recorded::default(), "the inner stole a frame");
        assert_eq!(open_frames(), 1);
        assert_eq!(names(&base.finish()), ["vlog_base", "vlog_after"]);
        assert_eq!(open_frames(), 0);
    }

    /// The same rule through `Drop`: dropping the outer guard while the
    /// inner is open truncates the inner away, and the inner finishes
    /// empty.
    #[test]
    fn dropping_the_outer_first_truncates_the_inner() {
        let b = band();
        let outer = Bracket::open();
        let inner = Bracket::open();
        decide("vlog_r", Margin::of(1.0f64), b).unwrap();
        drop(outer);
        assert_eq!(open_frames(), 0);
        assert_eq!(inner.finish(), Recorded::default());
        assert_eq!(open_frames(), 0);
    }

    /// **A stale guard at a reused depth does not steal.** Close the
    /// outer first, then open two fresh brackets so the stale guard's
    /// depth is occupied again: the stale close finds a different frame
    /// id there, returns empty, and the fresh brackets keep their own
    /// decisions. The id, not the depth, is what a close compares.
    #[test]
    fn a_stale_guard_at_a_reused_depth_pops_nothing_and_the_later_bracket_keeps_its_decision() {
        let b = band();
        let a = Bracket::open();
        let stale = Bracket::open();
        decide("vlog_stale_own", Margin::of(1.0f64), b).unwrap();
        let ra = a.finish();
        assert!(ra.verdicts.is_empty(), "the outer recorded nothing itself");
        let c = Bracket::open();
        let d = Bracket::open();
        decide("vlog_d_own", Margin::of(1.0f64), b).unwrap();
        assert_eq!(stale.finish(), Recorded::default());
        assert_eq!(open_frames(), 2, "the stale close moved the stack");
        assert_eq!(names(&d.finish()), ["vlog_d_own"]);
        assert!(names(&c.finish()).is_empty());
        assert_eq!(open_frames(), 0);
    }

    /// Escalations recorded in an inner frame stay there; the outer
    /// frame's escalation channel receives only its own.
    #[test]
    fn inner_escalations_do_not_leak_to_the_outer_frame() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let outer = Bracket::open();
        decide("vlog_outer_esc", Margin::of(mid), b).unwrap_err();
        let inner = Bracket::open();
        decide("vlog_inner_esc", Margin::of(mid), b).unwrap_err();
        decide("vlog_inner_ok", Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide("vlog_outer_ok", Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        let esc = |r: &Recorded| {
            r.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>()
        };
        assert_eq!(esc(&inner_log), ["vlog_inner_esc"]);
        assert_eq!(names(&inner_log), ["vlog_inner_ok"]);
        assert_eq!(esc(&outer_log), ["vlog_outer_esc"]);
        assert_eq!(names(&outer_log), ["vlog_outer_ok"]);
    }

    /// The guard cannot cross a thread (the `compile_fail` block on
    /// [`Bracket`]), but WORK can: a decision made on another thread
    /// while this thread holds a bracket lands in no frame at all, the
    /// stack being thread-local. This is the defect [`detached`] and
    /// [`splice`] exist to close — a walk that runs its units on rayon
    /// workers records nothing here unless each unit's recording is
    /// handed back as a value — and the row below is what that loss
    /// looks like with neither door used.
    #[test]
    fn work_on_another_thread_records_nowhere_while_this_thread_holds_a_bracket() {
        let b = band();
        let outer = Bracket::open();
        decide("vlog_here", Margin::of(1.0f64), b).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                decide("vlog_elsewhere", Margin::of(1.0f64), b).unwrap();
            });
        });
        assert_eq!(names(&outer.finish()), ["vlog_here"]);
    }

    /// An untouched bracket finishes to the default record.
    #[test]
    fn an_untouched_bracket_finishes_default() {
        assert_eq!(Bracket::open().finish(), Recorded::default());
    }

    /// A second bracket opened beside the first is a NESTED one, not a
    /// replacement: the first keeps everything it recorded.
    #[test]
    fn opening_a_second_bracket_does_not_drop_the_first_frame() {
        let b = band();
        let first = Bracket::open();
        decide("vlog_n", Margin::of(1.0f64), b).unwrap();
        let second = Bracket::open();
        decide("vlog_o", Margin::of(1.0f64), b).unwrap();
        assert_eq!(second.finish().verdicts.len(), 1);
        let log = first.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, "vlog_n");
    }
    /// **A detached run's recording survives the thread it was taken
    /// on** — the composing door's whole reason. The decision is made
    /// on another thread, where no frame of this one's stack exists;
    /// the recording comes back as a value and [`splice`] puts it in
    /// the caller's frame.
    #[test]
    fn a_detached_run_on_another_thread_splices_into_this_frame() {
        let b = band();
        let outer = Bracket::open();
        decide("vlog_before", Margin::of(1.0f64), b).unwrap();
        let recording = std::thread::scope(|s| {
            s.spawn(|| detached(|| decide("vlog_on_a_worker", Margin::of(1.0f64), b)).1)
                .join()
                .unwrap()
        });
        assert_eq!(
            names(recording.recorded()),
            ["vlog_on_a_worker"],
            "the detached frame did not capture the worker's decision"
        );
        splice(recording);
        decide("vlog_after", Margin::of(1.0f64), b).unwrap();
        assert_eq!(
            names(&outer.finish()),
            ["vlog_before", "vlog_on_a_worker", "vlog_after"],
            "the spliced recording did not land in the caller's decision order"
        );
    }

    /// **An unlogged scope holds no log, however long its walk.** A
    /// hundred thousand decisions under [`unlogged`], definite and in
    /// band, with marks and a parallel map of detached runs spliced back,
    /// leave its frame empty all the way through. An outer bracket sees
    /// none of them, as before. Red where the scope's frame keeps what it
    /// drops (the at-rest gate on a near-tangent sliver ran its process
    /// out of memory that way:
    /// `work/embedgate/the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver.md`).
    #[test]
    fn an_unlogged_scope_holds_no_log_however_long_its_walk() {
        let b = band();
        let outer = Bracket::open();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let most = unlogged("F41", || {
            let mut most = (0, 0, 0);
            for i in 0..100_000_u32 {
                let _ = decide(
                    "unlogged_long",
                    Margin::of(if i % 7 == 0 { mid } else { 1.0f64 }),
                    b,
                );
                mark_outcome(
                    TestSite::new("unlogged_long_mark", "the test marks every other"),
                    i % 2 == 0,
                );
                if i % 10_000 == 0 {
                    for recording in map_detached(&[0_u32; 8], |_| {
                        decide("unlogged_worker", Margin::of(1.0f64), b)
                    })
                    .into_iter()
                    .map(|(_, r)| r)
                    {
                        splice(recording);
                    }
                }
                let now = innermost_sizes();
                most = (most.0.max(now.0), most.1.max(now.1), most.2.max(now.2));
            }
            most
        });
        assert_eq!(most, (0, 0, 0), "the unlogged frame kept a record");
        assert!(
            outer.finish().verdicts.is_empty(),
            "the outer bracket saw the scope's verdicts"
        );
    }

    /// **Every frame counts the decisions taken under it, whatever it
    /// keeps**, and each count reaches the frame it was opened in once:
    /// a nested bracket's as it closes or is dropped, a detached run's as
    /// it is spliced (not before, so a run detached on this thread is not
    /// counted twice), a trial's though its record is dropped. A relog
    /// replays a record and takes no decision, so it counts none.
    #[test]
    fn a_frame_counts_its_decisions_whatever_it_keeps() {
        let b = band();
        let outer = Bracket::open();
        assert_eq!(decisions(), 0);
        let inside = unlogged("F41", || {
            for _ in 0..10 {
                let _ = decide("counted", Margin::of(1.0f64), b);
            }
            decisions()
        });
        assert_eq!(inside, 10, "an unlogged frame counts what it drops");
        assert_eq!(
            decisions(),
            10,
            "its count reaches the frame it was opened in"
        );
        {
            let _dropped = Bracket::open();
            let _ = decide("counted", Margin::of(1.0f64), b);
        }
        assert_eq!(decisions(), 11, "a dropped bracket's count arrives too");
        let (_, run) = detached(|| {
            let _ = decide("counted", Margin::of(1.0f64), b);
            let _ = decide("counted", Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            11,
            "a detached run's count waits for its splice"
        );
        splice(run);
        assert_eq!(decisions(), 13, "and arrives with it, once");
        for (_, run) in map_detached(&[0_u32; 4], |_| decide("counted", Margin::of(1.0f64), b)) {
            splice(run);
        }
        assert_eq!(
            decisions(),
            17,
            "each worker's count arrives with its splice"
        );
        trial(&[1], || {
            let _ = decide("counted", Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            18,
            "a trial's record is dropped, its work counted"
        );
        let (_, unspliced) = detached(|| {
            let _ = decide("counted", Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            18,
            "an unspliced run's count waits for its drop"
        );
        drop(unspliced);
        assert_eq!(decisions(), 19, "and its drop charges it here");
        let record = outer.finish();
        let again = Bracket::open();
        relog(&record);
        assert_eq!(decisions(), 0, "a relog takes no decision");
        drop(again.finish());
        assert_eq!(decisions(), 0, "no frame open, nothing counted");
    }

    /// **A bracket opened under an unlogged scope still records**, its
    /// detached runs too: a reader inside the scope reads its own log.
    #[test]
    fn a_bracket_inside_an_unlogged_scope_still_records() {
        let b = band();
        let got = unlogged("F41", || {
            let inner = Bracket::open();
            decide("inner_own", Margin::of(1.0f64), b).unwrap();
            splice(detached(|| decide("inner_detached", Margin::of(1.0f64), b)).1);
            names(&inner.finish())
        });
        assert_eq!(got, ["inner_own", "inner_detached"]);
    }

    /// **The escalations-only scope keeps its escalations, and no
    /// verdict**: refused, it relogs them to the outer frame.
    #[test]
    fn an_escalations_scope_keeps_escalations_alone() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let outer = Bracket::open();
        unlogged_but_escalations(
            "F41",
            || {
                for _ in 0..1_000 {
                    decide("esc_scope_ok", Margin::of(1.0f64), b).unwrap();
                }
                let _ = decide("esc_scope_band", Margin::of(mid), b);
                let (v, e, m) = innermost_sizes();
                assert_eq!((v, e, m), (0, 1, 0), "the scope kept a verdict or a mark");
            },
            |()| true,
        );
        let got = outer.finish();
        assert!(got.verdicts.is_empty());
        assert_eq!(
            got.escalations.len(),
            1,
            "the refusal's escalation was relogged"
        );
    }

    /// The order is the SPLICER's, not the schedule's: recordings
    /// appended in the order the calls are made, whatever order they
    /// were taken in. This is what makes an arena-order fold over
    /// slots produce a serial walk's log.
    #[test]
    fn splice_appends_in_the_order_the_calls_are_made() {
        let b = band();
        let second = detached(|| decide("vlog_slot_1", Margin::of(1.0f64), b)).1;
        let first = detached(|| decide("vlog_slot_0", Margin::of(1.0f64), b)).1;
        let outer = Bracket::open();
        splice(first);
        splice(second);
        assert_eq!(names(&outer.finish()), ["vlog_slot_0", "vlog_slot_1"]);
    }

    /// A detached run does not touch the frame it was opened under:
    /// the caller's own decisions before and after are its own, and the
    /// detached ones reach it only through [`splice`].
    #[test]
    fn a_detached_run_leaves_the_open_frame_alone() {
        let b = band();
        let outer = Bracket::open();
        decide("vlog_mine", Margin::of(1.0f64), b).unwrap();
        let (_, recording) = detached(|| decide("vlog_theirs", Margin::of(1.0f64), b));
        let log = outer.finish();
        assert_eq!(names(&log), ["vlog_mine"]);
        assert_eq!(names(recording.recorded()), ["vlog_theirs"]);
    }

    /// Both channels travel: an indeterminate outcome taken inside a
    /// detached run splices back as an escalation, not as a dropped
    /// decision.
    #[test]
    fn a_detached_escalation_splices_as_an_escalation() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| decide("vlog_esc", Margin::of(mid), b));
        let outer = Bracket::open();
        splice(recording);
        let log = outer.finish();
        assert!(log.verdicts.is_empty(), "an escalation recorded a verdict");
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            ["vlog_esc"]
        );
    }

    /// **A superseded splice carries the verdicts and not the
    /// escalations**, in the caller's decision order: the verdict
    /// populations are what [`splice`] would have produced, and the
    /// escalation log is what it would have produced less this run's.
    #[test]
    fn a_superseded_splice_drops_only_the_escalations() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| {
            let _ = decide("vlog_superseded", Margin::of(mid), b);
            decide("vlog_decided", Margin::of(1.0f64), b).unwrap();
        });
        let outer = Bracket::open();
        let _ = decide("vlog_live", Margin::of(mid), b);
        splice_superseded(recording);
        decide("vlog_after", Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(names(&log), ["vlog_decided", "vlog_after"]);
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            ["vlog_live"],
            "the superseded escalation reached the frame, or the live one left it"
        );
    }

    /// The K stream does not move across a superseded splice: its
    /// samples, the escalated one included, reach the caller's sink.
    #[cfg(feature = "probe")]
    #[test]
    fn a_superseded_splice_keeps_every_sample() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| {
            let _ = Probe(mid).sign_within(b);
            let _ = Probe(1.0).sign_within(b);
        });
        start_recording();
        splice_superseded(recording);
        let got: Vec<f64> = take_samples().iter().map(|s| s.margin).collect();
        assert_eq!(got, [mid, 1.0], "a superseded splice lost a sample");
    }

    /// A sample reads its sign alone exactly where it was decided at
    /// `Band::least()`; at the run's linear band its margin has a scale.
    #[cfg(feature = "probe")]
    #[test]
    fn a_sample_decided_at_the_least_band_reads_sign_only() {
        start_recording();
        let _ = Probe(0.5).sign_within(Band::least());
        let _ = Probe(0.5).sign_within(band());
        let got: Vec<bool> = take_samples()
            .iter()
            .map(MarginSample::reads_sign_only)
            .collect();
        assert_eq!(
            got,
            [true, false],
            "the least band and the linear band, in order"
        );
    }

    /// **The sample population does not shrink**: a detached run's
    /// samples reach the caller's sink, and the outer sink is back in
    /// place while the run is going on — a run cannot record into it.
    #[cfg(feature = "probe")]
    #[test]
    fn a_detached_run_splices_its_samples_into_the_callers_sink() {
        let b = band();
        let (_, recording) = detached(|| Probe(1.0).sign_within(b));
        assert_eq!(
            recording.samples().len(),
            1,
            "the detached sink took no sample"
        );
        start_recording();
        let _ = Probe(2.0).sign_within(b);
        splice(recording);
        let _ = Probe(3.0).sign_within(b);
        let got: Vec<f64> = take_samples().iter().map(|s| s.margin).collect();
        assert_eq!(
            got,
            [2.0, 1.0, 3.0],
            "the spliced samples did not land in the caller's order"
        );
    }

    /// A detached run taken with no sink installed on the caller's
    /// thread still records its own samples — which is the worker's
    /// case exactly.
    #[cfg(feature = "probe")]
    #[test]
    fn a_detached_run_records_samples_with_no_outer_sink() {
        let b = band();
        assert!(take_samples().is_empty(), "a sink was left installed");
        let (_, recording) = detached(|| Probe(7.0).sign_within(b));
        assert_eq!(recording.samples().len(), 1);
        assert!(
            take_samples().is_empty(),
            "the detached sink was left installed on the caller"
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
            let got = straddle("lane_straddle", lower, upper, band);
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
            assert_eq!(got.predicate, Some("lane_straddle"));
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
            "lane_straddle",
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::enclosure(-0.5 * z, 0.25 * z),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::enclosure(2.0 * p, 3.0 * p),
            },
            band,
        );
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
            let got = std::panic::catch_unwind(|| straddle("lane_straddle", lower, upper, band));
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
            let got =
                decide_positive("lane_gate", Margin::of(0.25 * band.zero()), band).unwrap_err();
            (got, bracket.finish())
        };
        let bracket = Bracket::open();
        let got = gate_rejection(
            "lane_gate",
            read(Sign::Zero, 0.25 * band.zero()),
            band,
            SizedPass::Positive,
        );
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
            let got =
                std::panic::catch_unwind(|| gate_rejection("lane_gate", decided, band, passes));
            let Err(cause) = got else {
                panic!("{decided:?} under {passes:?}: logged as a rejection");
            };
            let said = cause.downcast::<String>().map(|s| *s).unwrap_or_default();
            assert!(said.contains("a rejection is of a verdict"), "{said}");
        }
    }
}
