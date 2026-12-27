//! **The E6 subdivision driver**: `drive(doc, box, config)` →
//! [`ParamBoxVerdict`].
//!
//! The analysis lane's one answer to "does this document still build,
//! and build the SAME thing, over this parameter box". It subdivides
//! the box into leaves and puts every leaf in exactly one bucket:
//! **certified** (the leaf provably shares the witness build's
//! structure) or **refused**, typed and priced. Nothing is dropped and
//! nothing is partial — the [`Receipt`] identity below is the theorem.
//!
//! # The leaf protocol, and what "certified" is allowed to mean
//!
//! A leaf replays the recipe at `geom_core::Sym<`[`geom_core::Interval`]`>`
//! over the leaf's own parameter environment (E8: the committed witness
//! verbatim; the profile lift GUIDED, so profile geometry is a function
//! of the leaf's parameters and every consumed structure decision is
//! re-verified there). It certifies when, and only when:
//!
//! 1. **every predicate was definite** — no `k_stats` escalation, no
//!    guided typed abort, no node that failed for a reason this driver
//!    cannot prove definite; and
//! 2. **the leaf's CERTIFYING verdict vector equals the witness
//!    build's, EXACTLY** — same nodes, same outcomes, same predicates,
//!    same signs, in order. "Certifying" is one exclusion and it is
//!    named at [`crate::drive::certifying_vector`]: an `Assertion` node
//!    checks and never places (D10), so its rows are not in the
//!    comparison. An assertion the leaf could not decide is still an
//!    indeterminacy, and bisects under 1.
//!
//! **What a certified leaf has not had** (Ev on PR 6371, the box
//! scalars' switch at `topo::AtRestPolicy::leaf`): at the box scalars a
//! sweep door's body, and the body a `⊔` gathers its parts into, are
//! tier 2 alone, and tier 3 runs only where a consumer takes one as a
//! finished body (a Boolean's, a split's, a shell's or a blend's
//! operand). So a leaf whose document is sweeps alone has had tier 2,
//! not tier 3, over its box, and a leaf whose product is several parts
//! has not been asked how they stand to each other: parts that touch at
//! the witness may part or interfere elsewhere in a certified leaf. This
//! holds until the switch's rows land
//! (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`).
//!
//! **What the wrapper adds, and what it does not** (ERROR-DESIGN E12).
//! The numeric channel is `Interval`'s — `Sym<T>` computes every
//! operation at `T` and mints a DAG node beside it, except where a
//! construction chose a closed spelling on the structural question's
//! answer, or where a value was built from a bracket the door answered
//! for a value that moves (E12, "The structural question"). What changes
//! is how a margin is read. One whose expression is identically zero
//! in the document's parameters decides `Zero` before any enclosure is
//! consulted, at any box width. That is what lets a MACROSCOPIC box
//! certify at all; before it, the certification identities' enclosures
//! widened as `[0, c·w]` and a leaf went definite only below a fraction
//! of ε. A value that moves over the box is read through its expression:
//! its ends, whether it is valid, and the sign of one the number leaves
//! undecided or reads as invalid are each read on the intersection of
//! the number's enclosure and the expression's over the box (the read
//! door, `geom_core::SymRules::read_door`).
//! [`crate::drive::DriveConfig::symbolic`] is the dial; with
//! every symbolic rule off every decision falls to the numeric channel.
//! (The path is spelled in full because these module docs are merged
//! with the OUTER doc comment on `pub mod drive;` in `lib.rs`, so
//! rustdoc resolves their links in the crate root's scope rather than
//! this module's.)
//!
//! **The f64 witness pass is untouched**, deliberately: a point residual
//! is tight, so it still catches a constructor that does not build what
//! it claims — the failure an expression that is identically zero on
//! paper could otherwise hide.
//!
//! Clause 2 is an equality of [`geom_core::k_stats::Verdict`] rows,
//! which are float-free and scalar-independent by construction: the
//! same decisions at `f64` and at `Interval` produce the same rows.
//! **It is never a width heuristic.** An enclosure being narrow is not
//! evidence about topology, and a driver that certified on width would
//! certify precisely the leaves whose geometry it had failed to
//! resolve. The comparison is the certificate.
//!
//! Clause 1 holds of the questions that end on no margin as well. A search
//! may leave a candidate that no reading decides, and a reading may run out:
//! another member may answer it, so a leaf that holds one is split, whatever
//! the witness holds. A witness that holds one refuses the drive before any
//! leaf ([`crate::drive::DriveRefusal::WitnessDoesNotBuild`]), and one in band
//! leaves that to the leaves. A node that no axis of the box moves may leave
//! any: its build takes nothing from the box, so it is the same build at every
//! member. A part's is too, as it runs at its own document's values. *Not yet*
//! of a question that ran out inside an attempt that answers, or under a
//! candidate read clear: it is on no record
//! (`work/boxfinish/a-records-open-questions-are-worked-out-in-many-places-that-differ.md`,
//! 1 and 2), nor of an agreeing ladder that passes a face whose search was left
//! open
//! (`work/attempts/an-agreeing-ladder-passes-a-face-whose-search-for-a-point-was-left-open.md`).
//!
//! A leaf that is fully definite on a DIFFERENT vector is not a
//! failure of the analysis — it is the finding. Where a decision was
//! answered with the other definite sign it refuses
//! [`RefusalReason::FlipCrossing`], the decision NAMED by
//! `resolve::vdiff`'s comparison of the two records (no-flips v1: no
//! branch enumeration, no analysis of the far side); [`crate::drive::FlipEvidence`]
//! carries the argument. Where the records differ and no decision
//! turned it refuses [`RefusalReason::Parted`], at once.
//!
//! # The receipt identity
//!
//! The subdivision is a binary tree: every box popped from the
//! frontier is certified, refused, or split into exactly two, so
//!
//! ```text
//! certified + refused == splits + 1
//! ```
//!
//! for every drive, including the ones that exhaust a budget — budget
//! exhaustion refuses the boxes it did not examine rather than
//! forgetting them. That identity is what "the certified and refused
//! leaves cover the box exactly" means arithmetically, it is checked
//! on every drive ([`Receipt::holds`], asserted before the verdict is
//! returned), and it rides the shipped verdict so a consumer can
//! re-check it without trusting this module.
//!
//! # Read-only (E8)
//!
//! [`drive()`] takes `&Doc` and returns a value. There is no `&mut` in
//! its signature, no interior mutability on the path, and no
//! re-witnessing however clean a certificate comes out: a document
//! write is not something this API can express, which is a stronger
//! statement than one it does not perform.

use crate::say;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::interval::Interval;
use geom_core::sym;
use geom_core::{Sym, SymCounts, Tol};

#[cfg(feature = "probe")]
use crate::analysis::BoxAxis;
use crate::analysis::{AnalyzedBox, MeasureUnavailable, ParamBox};
use crate::doc::Doc;
use crate::eval::{
    ContentKey, EvalOptions, Evaluation, KeyHasher, NodeErrorKind, NodeStanding, evaluate,
};
use crate::node::{Node, RecipeNodeId};
use crate::program::ProfileProgram;
use crate::resolve::{
    Comparison, FirstTurn, NodeComparison, PairTurn, PartedAt, Parting, RunStatus, VerdictFlip,
    compare_at,
};
use crate::spoken::SpokenNode;
use crate::var::VarId;
use geom_core::k_stats::{CandidateRead, Role};
// The two derived verdict forms live in one module (`resolve::vdiff`);
// this driver is the strict form's certifying consumer, and names it at
// `drive::` because that is where every consumer already reaches for it.
pub use crate::resolve::{VerdictRow, VerdictVector, VerdictVectorKey};
use crate::witness::WitnessBifurcation;

/// The per-axis split budget: how many times ONE axis of the box may be
/// bisected before the driver refuses the remaining mass rather than
/// refining it further.
///
/// A recorded run dial (E6: "run config like K"), not a constant of
/// nature. 24 halvings take an axis to `2^-24` of its analyzed width —
/// about seven decimal digits, well past where any tolerance study's
/// input is meaningful, and short of the `f64` grid where bisection
/// stops being able to split at all.
pub const DEFAULT_MAX_DEPTH: u32 = 24;

/// The whole-drive leaf budget: how many leaves one drive may produce
/// before the rest of the frontier refuses [`RefusalReason::Budget`].
///
/// ENFORCED AT ADMISSION, so it is a bound and not a target: a split
/// that would commit the drive past this number is refused instead of
/// taken, and `certified + refused` never exceeds it (except at
/// `max_leaves = 0`, where the root alone is one leaf and refusing it
/// is still one leaf — a subdivision has no empty answer).
///
/// A recorded run dial. `65_536` is `2^16` — sixteen bisections' worth
/// of frontier — which bounds a drive's cost at the same order as its
/// per-axis depth bound and keeps the verdict a thing a report can
/// hold.
pub const DEFAULT_MAX_LEAVES: usize = 65_536;

/// How one drive is run: the two budgets, and the schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveConfig {
    /// Per-axis bisection budget ([`DEFAULT_MAX_DEPTH`]).
    pub max_depth: u32,
    /// Whole-drive leaf budget ([`DEFAULT_MAX_LEAVES`]).
    pub max_leaves: usize,
    /// Whether independent leaves run under rayon (D9 idiom 1). A
    /// RUNTIME switch in the evaluation service's own mould, so the
    /// determinism cross-check compares both schedules in one test
    /// run; the verdict is bit-identical either way, which is what the
    /// differential row pins.
    pub parallel: bool,
    /// **What the drive's leaves share** ([`MemoDial`]): nothing, the
    /// expression table, or the table and every node result. The node
    /// results by default; a PERFORMANCE dial only.
    pub memo: MemoDial,
    /// Whether certified leaves are additionally replayed at the
    /// K-telemetry recording scalar, so driver-path predicate margins
    /// reach the `k_stats` funnel (E6's T6 obligation). Off by default:
    /// it doubles the certified leaves' evaluation cost and the sink it
    /// writes to only exists in a probe build.
    #[cfg(feature = "probe")]
    pub k_probe: KProbe,
    /// The symbolic identity tier (E12): whether the leaf replay carries
    /// parameter expressions, and how large a normal form may grow
    /// before it freezes.
    pub symbolic: SymbolicDials,
}

/// **What one drive's leaves share** ([`DriveConfig::memo`]), each
/// state the one before it and more. A PERFORMANCE dial: every
/// verdict, every leaf and its receipt, the drive's total, and so
/// [`ParamBoxVerdict::serialize`] are the same in all three, on one
/// thread or many.
///
/// The three are one dial and not two switches because node results
/// cannot be shared without the table: a value one leaf built names
/// nodes of the table, and a leaf on a table that serves nothing reads
/// them as unknowns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoDial {
    /// Every leaf builds its own tables and drops them, and computes
    /// every node: the differential lane the pins compare against.
    Off,
    /// **The drive's table** (`geom_core::sym::DriveMemo`): the
    /// expression table, the plain forms and the atom records. Each
    /// entry is a function of its key, the budget and the tier's dials,
    /// so what one leaf made is what every other leaf of this drive
    /// would make; the table hands it back instead of having it
    /// rebuilt, and a leaf starts from the caches an earlier leaf left.
    /// The `frozen` column is the same on both receipts in every state:
    /// the drive's is the DISTINCT nodes frozen over the drive, which
    /// the table counts whether or not it is serving, and a leaf's is
    /// its NEED against that same set (`geom_core::SymCounts::frozen`
    /// argues the column).
    Table,
    /// **The table, and the drive's node results** (`eval::store`): a
    /// node whose keys an earlier leaf holds is served that leaf's
    /// result, value or refusal, with its record, and does not run. A
    /// leaf replayed while the shape report records decisions on its
    /// thread (`geom_core::sym::reports_decisions`) is replayed whole,
    /// since a served node records no row, and is counted on the verdict
    /// (`NodeStoreSize::unserved_leaves`).
    Nodes,
}

impl MemoDial {
    /// Whether the drive's table serves its entries.
    #[must_use]
    pub fn serves_table(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// **The symbolic tier's dials** (E12, `geom_core::sym`).
///
/// # The defaults, and the argument for them
///
/// Every leaf replays at `Sym<Interval>` (ERROR-DESIGN E1: over a
/// parameter box a value is its expression); the dials say how much of
/// the expression a decision may read. A ZERO budget
/// ([`Self::rules_off`]) is the pair with every symbolic rule off: every
/// decision falls to the numeric channel, which is the baseline "what
/// does the expression buy" is measured against. The structural question
/// (`geom_core::Expression::proves_zero`) is not a decision and no dial
/// reaches it (ERROR-DESIGN E12).
///
/// [`DEFAULT_SYM_MAX_TERMS`] = 4096 and [`DEFAULT_SYM_MAX_DEGREE`] = 128
/// are the FREEZING budget, and both were MEASURED on this kernel's own
/// fixtures rather than picked.
///
/// **Degree is the binding dial; terms are not.** A certification
/// identity on an analytic carrier looks low-degree written down — the
/// plate's widest form is a squared distance in three symbols — but the
/// form the tier actually builds is not the written one. It is a
/// QUOTIENT of polynomials reached by repeated cross-multiplication, and
/// a metered extrusion contributes `‖w‖` and its reciprocal to every
/// term it touches, so the degree that matters is the degree AFTER
/// those denominators have been carried up the DAG. Measured on the
/// M10-3 slab, the endpoint identity the tier's headline row depends on
/// needs **degree ≥ 32** to cancel; at 16 it freezes and the row does
/// not move. 128 is the next power of two with real headroom above the
/// measurement, and it freezes NOTHING on that fixture. Terms never
/// bound anything measured: 64 sufficed at every degree tried, and 4096
/// is headroom against a NURBS-heavy product rather than a number any
/// fixture approached.
///
/// What the budget defends against is exactly that pathological product,
/// where a form grows multiplicatively with no identity at the end of
/// it; there the freeze costs a cancellation that was never going to
/// happen and saves the replay. The evidence for the numbers is the
/// FROZEN COUNT on the verdict: a corpus that freezes nothing has budget
/// to spare, and a corpus that freezes often is telling you to look at
/// the forms rather than to raise the dial. On curved geometry it
/// freezes for a different reason — `i128` coefficient overflow, not the
/// dials — and the unit's D6 carries that measurement.
///
/// # What the tier COSTS, measured
///
/// Every drive pays this. The bill against the pair at a zero budget
/// ([`SymbolicDials::rules_off`]), taken 2026-12-12 by
/// `editor-core/tests/m10_7_probe_interval.rs::m10_7_what_the_tier_costs`
/// at CI's profile (opt-level 1, line-tables-only debug), one take on a
/// four-core machine. The times are re-taken by nothing, because the
/// probe is ignored evidence and a wall time moves with the machine;
/// what each run certifies is held by rows, named in the last column.
///
/// | fixture | shipped dials | zero budget | held by |
/// | --- | --- | --- | --- |
/// | slab, macroscopic box, 32 leaves | 17.9 ms, **certifies** | 25.1 ms, certifies nothing | `m10_3_driver_interval::a_macroscopic_box_certifies_at_the_shipped_depth_budget`; its rules-off row |
/// | slab, macroscopic box, 256 leaves | 14.6 ms, **certifies** | 158.8 ms, certifies nothing | (the 32-leaf rows; the budget only lets the zero budget subdivide further) |
/// | filleted bracket (CURVED), 32 leaves | 230.8 ms, **certifies** | 44.8 ms, certifies nothing | `m10_3_driver_interval::the_curved_bracket_certifies_at_the_pair_and_nothing_at_a_zero_budget` |
///
/// Where the tier certifies in one leaf, the zero budget subdivides to
/// its leaf budget and certifies nothing, so a larger leaf budget makes
/// the tier the FASTER run: the work it saves is the subdivision it
/// makes unnecessary. On the curved bracket the shipped dials cost about
/// five times the zero budget's run, which is not a like-for-like ratio:
/// one run certifies and the other gives up, so the difference is the
/// price of the certification rather than an overhead on the same
/// answer.
///
/// Two things keep that bill down. A margin the numeric channel has
/// already proved NON-ZERO asks the tier nothing (`geom_core::sym`'s
/// `Decide` impl — at this lane's EXACT witness a certified enclosure
/// excluding zero is a proof no normal form can contradict), which is
/// most margins on most documents: no form is built for it. And
/// `Poly::mul` refuses on pre-bounds instead of building a product and
/// discarding it, so an over-budget multiplication costs its two
/// operands' sizes rather than their product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SymbolicDials {
    /// The most terms one normal form may hold before it freezes.
    pub max_terms: usize,
    /// The largest total degree one normal form may reach.
    pub max_degree: u32,
    /// The atom-algebra rules the normal form applies, and the
    /// registered-identity door beside them
    /// ([`geom_core::SymRules`]): the shipped set by default
    /// ([`geom_core::SymRules::shipped`], chosen by measurement); each
    /// switchable alone, and [`geom_core::SymRules::none`] is the
    /// quotient form with every atom opaque — the tier exactly as it
    /// stood before the algebra, so the effect of each rule on a
    /// document is a measurement taken through this dial rather than
    /// an assumption.
    ///
    /// **That premise needs [`Self::retry`] at
    /// [`geom_core::SymRetry::none`]**: a retry ladder is a second
    /// rule set run into each side's refusals — its first attempt shuts
    /// rule G — so a rules differential taken with it on both sides
    /// reads a rule's cost as recovered. The suites' differentials take
    /// their dials from one place that sets it so
    /// (`editor-core/tests/m10_8_harness.rs`, `dials`).
    pub rules: geom_core::SymRules,
    /// **The RETRY LADDER a refused decision may take**
    /// ([`geom_core::SymRetry`]): the measured ladder by default
    /// ([`DEFAULT_SYM_RETRY`] = [`geom_core::SymRetry::kept_atom`], whose
    /// doc carries the cost against the line and the trade), and
    /// [`geom_core::SymRetry::none`] is the tier making one attempt per
    /// rung — exactly as it stood before SYM-9 — so what the ladder buys
    /// a document is a differential taken through this dial.
    ///
    /// It can only ADD: a retry is asked only where every rung of the
    /// first attempt declined, so no dial value here moves a decision
    /// the first attempt answered.
    pub retry: geom_core::SymRetry,
}

/// The shipped term budget ([`SymbolicDials`]).
pub const DEFAULT_SYM_MAX_TERMS: usize = 4096;

/// The shipped degree budget ([`SymbolicDials`]).
pub const DEFAULT_SYM_MAX_DEGREE: u32 = 128;

/// **The shipped RETRY LADDER** ([`SymbolicDials::retry`]):
/// [`geom_core::SymRetry::kept_atom`] — two kept-atom attempts, rule G
/// shut and then rule A's `sqrt(X)² = X` shut, and no wider-ring
/// attempt. It SHIPS ACROSS THE 1.6 s LINE as a disclosed trade, the way
/// rule E did (`geom_core::sym`'s rule-E section).
///
/// **The cost, on the affordability line's own instrument** — one
/// whole-box leaf (`m10_10_leaf_cost_with_and_without_the_algebra`),
/// release, the fastest of three takes on a four-core box, the shipped
/// rules at one attempt per rung against the same rules with a ladder:
///
/// | document (scale) | M10-9 | one attempt | `kept_atom` | rule-G mask alone | rule-A mask alone | what the ladder closes |
/// | --- | --- | --- | --- | --- | --- | --- |
/// | two-hole plate (`1e2·ε`) | 0.09 s | 0.35 s | 0.35 s | 0.38 s¹ | 0.38 s¹ | nothing |
/// | R1's annulus (`1e1·ε`) | 0.06 s | 0.37 s | 0.38 s | 0.40 s¹ | 0.39 s¹ | nothing |
/// | R2's filleted bracket (`1e1·ε`) | 0.28 s | 2.86 s | 3.88 s | 3.53 s | 3.25 s | 6 decisions (rule A's attempt) |
/// | R2's link (`1e1·ε`) | 0.23 s | 17.28 s | 19.71 s | 18.94 s | 17.93 s | 12 decisions (rule G's attempt) |
/// | R2's rounded pad (`1e2·ε`) | 0.75 s | 131.3 s | 147.7 s | 144.0 s¹ | 139.2 s¹ | nothing |
///
/// ¹ One take, not three.
///
/// The table is SYM-9's measurement, taken while the receipt still
/// split its zeros by kind (the six were `registered`, the twelve
/// `symbolic_zero`); every one of them is in `symbolic` now.
///
/// **The trade, on the balance.** The line is 1.6 s. The bracket, the
/// link and the pad are over it at ONE attempt per rung — the shipped
/// rules alone take the bracket to 10× and the link to 75× their M10-9
/// leaf — and the ladder adds 1.0 s on the bracket (36 %), 2.4 s on the
/// link (14 %) and 16 s on the pad (12.5 %). It takes no document from
/// under the line to over it and changes no certification (every leaf
/// above certifies whole with it and without it); with the decision read
/// shut (`SymRules::without_the_reads`) the same columns move by less
/// than the takes' spread, so the read is not what it costs. What it
/// bought was the link's twelve decisions, ten of them exactly the ten
/// rule G cost the `geom_brep::CertifyRead::OnSurface1`/`_2` pair at one attempt per
/// rung, so the rule-G attempt paid back what the default rule G took.
/// Since the normal form went into lowest terms rule G trades nothing
/// on that pair at the link's nominal
/// (`editor-core/tests/decide_3_split_rows_interval.rs` pins it).
///
/// **The rule-A attempt ships for its reach.** On the only document it
/// acts on it moves six decisions out of `numeric` for about 0.4 s of
/// the bracket's 1.0 s (rule-A mask alone 3.25 s against 2.86), and it
/// ships with the rule-G attempt on the same balance: decisions taken
/// from the numeric channel at the cost named here.
///
/// **The masks' order is a tie**: the other order recovers the same
/// decisions on every measured document (the nominal replay, dev:
/// bracket 1.47× against 1.44×, link 1.22× against 1.21×; the leaf:
/// 3.88 against 3.76 s and 19.71 against 19.51 s, inside the takes'
/// spread), so the order is carried by neither reach nor cost and
/// rule G's attempt goes first as SYM-9 shipped it.
///
/// **One mask would not do**: rule A and rule G shut in ONE attempt
/// keeps the bracket's six and recovers NONE of the link's twelve at
/// the nominal (why is not executed; `geom_core::SymRetry::without`
/// carries the hypothesis and what would confirm it).
///
/// **The wider ring is measured and not in the ladder**, which is the
/// answer SYM-9 owes `work/sym/coefficient-ring-width-is-not-monotone-in-reach`:
/// at 512 bits it recovers, predicate by predicate, no more than the
/// kept-atom attempts do — the bracket's same six and eight of the
/// link's twelve — at 4.50× the nominal replay on the bracket against
/// the kept-atom ladder's 1.47×. At 1024 bits it recovers thirteen more
/// on the bracket than the kept atom does, 19 in all, at 11.57×.
pub const DEFAULT_SYM_RETRY: geom_core::SymRetry = geom_core::SymRetry::kept_atom();

impl SymbolicDials {
    /// **The pair with the expression read by nothing**: a zero term
    /// budget, so no decision reads a normal form, and
    /// [`geom_core::SymRules::none`], which sets the atom-algebra rules
    /// and the retry ladder off and shuts the read door — so every
    /// decision falls to the numeric channel: the baseline every "what
    /// does the expression buy" differential is taken against. At a zero
    /// budget the rules and the ladder decide nothing
    /// (`editor-core/tests/a_zero_budget_is_the_rules_off_baseline.rs`,
    /// `at_a_zero_budget_the_rules_and_the_ladder_decide_nothing`); the
    /// read door reads a margin's expression to first order with no
    /// normal form, so it does decide at a zero budget, and this pair
    /// names it shut. The
    /// structural question is not a decision and no dial reaches it
    /// (ERROR-DESIGN E12, "The structural question"), so a closed spelling
    /// chosen on its answer is the same at these dials as at the shipped
    /// ones.
    #[must_use]
    pub fn rules_off() -> Self {
        Self {
            max_terms: 0,
            max_degree: 0,
            rules: geom_core::SymRules::none(),
            retry: geom_core::SymRetry::none(),
        }
    }

    /// The budget as the scalar's own type.
    #[must_use]
    pub fn budget(self) -> geom_core::SymBudget {
        geom_core::SymBudget {
            max_terms: self.max_terms,
            max_degree: self.max_degree,
        }
    }

    /// The replay lane these dials name — the currency every
    /// certified-leaf consumer takes ([`crate::eval::LeafLane`]).
    pub(crate) fn lane(self) -> crate::eval::LeafLane {
        crate::eval::LeafLane {
            budget: self.budget(),
            rules: self.rules,
            retry: self.retry,
        }
    }
}

impl Default for SymbolicDials {
    fn default() -> Self {
        Self {
            max_terms: DEFAULT_SYM_MAX_TERMS,
            max_degree: DEFAULT_SYM_MAX_DEGREE,
            // The shipped atom-algebra set ([`geom_core::SymRules::shipped`]).
            rules: geom_core::SymRules::default(),
            // The measured retry ladder ([`DEFAULT_SYM_RETRY`]).
            retry: DEFAULT_SYM_RETRY,
        }
    }
}

/// How driver-path predicate samples reach the `k_stats` funnel.
///
/// The funnel is the existing one — [`geom_core::k_stats::Probe`] and
/// the thread-local sink `start_recording`/`take_samples` install —
/// and this dial only decides whether the driver feeds it. No second
/// recording channel exists, and inventing one is exactly what E6's
/// obligation forbids: the K distribution has to be the SAME
/// distribution, gathered from more of the kernel's work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "probe")]
pub enum KProbe {
    /// Certified leaves are not replayed; the funnel sees only what an
    /// ordinary evaluation puts in it.
    #[default]
    Off,
    /// Each certified leaf is replayed at `Probe` over the DEGENERATE
    /// box at the leaf's own midpoint — a concrete parameter point
    /// inside a leaf the driver proved definite, which is exactly the
    /// population E6 wants K to see: margins driven toward zero by
    /// refinement, sampled where refinement stopped.
    ///
    /// **This is NARROWER than E6's sentence, which is "every
    /// driver-path predicate sample lands in the k_stats funnel", and
    /// the gap is disclosed rather than closed here.** Three
    /// narrowings, each with its reason:
    ///
    /// - **Certified leaves only.** A REFUSED leaf's margins are the
    ///   ones nearest a flip, so they are the more interesting half of
    ///   the population — but a refused leaf has no single parameter
    ///   point that represents it (its midpoint is a point the driver
    ///   proved nothing about, and for an indeterminate leaf the whole
    ///   question is that no point speaks for the box). Sampling one
    ///   anyway would put margins in K's distribution under a claim
    ///   the driver did not make. Widening this — a rule for which
    ///   point of a refused leaf to sample, argued rather than
    ///   assumed — is banked.
    /// - **A replay, not the drive itself.** The drive runs at
    ///   `Interval`; `Probe` is an `f64` scalar, so the driver's own
    ///   interval decisions cannot be recorded by it at all. What
    ///   reaches K is the f64 decision at a point the interval pass
    ///   certified around.
    /// - **Off by default, and only in a `probe` build.** The sink it
    ///   writes to does not exist otherwise, and the replay doubles a
    ///   certified leaf's evaluation cost.
    CertifiedMidpoints,
}

impl Default for DriveConfig {
    fn default() -> Self {
        Self {
            max_depth: DEFAULT_MAX_DEPTH,
            max_leaves: DEFAULT_MAX_LEAVES,
            parallel: false,
            memo: MemoDial::Nodes,
            #[cfg(feature = "probe")]
            k_probe: KProbe::Off,
            symbolic: SymbolicDials::default(),
        }
    }
}

/// **The CERTIFYING vector**: [`VerdictVector::of`] with the rows of
/// nodes that only report left out, and of outlines only unfinished.
///
/// A free function and not a method on the strict form: the form is
/// `resolve::vdiff`'s, beside the comparison it is the counterpart
/// of, and WHICH ROWS A GATE EXCLUDES is this driver's policy. An
/// outline that is only unfinished, which nothing reads, is left out
/// ([`Evaluation::unfinished`]). One node
/// kind qualifies and it is [`Node::Assertion`]: an assertion checks
/// and never places (D10), so a leaf whose verdict differs from the
/// witness's is not a different build. Its comparison's escalation is
/// still read by `classify_replay`'s definiteness step, so an
/// assertion the leaf cannot decide bisects. The measure node itself is
/// NOT dropped: a leaf where the measurement could not be taken is not
/// the witness build, and that difference stays in the comparison.
///
/// No row this returns carries [`crate::resolve::RunStatus::Absent`], nor
/// [`crate::resolve::RunStatus::NotAsked`]: [`drive`] asks for whole runs.
/// [`drive`] refuses [`DriveRefusal::Stopped`] for any run of its that
/// stopped short, and [`DriveRefusal::WitnessDoesNotBuild`] unless every
/// node it keeps of the witness's `order` is `Ok` and left no question
/// unanswered, so no row it reads this from
/// is of a prefix. A consumer that takes
/// [`VerdictVector::of`] over some other evaluation can see either.
///
/// # Errors
///
/// [`Mispaired`](crate::ident::Mispaired) unless `ev` is an evaluation
/// of `doc` (A2a): which rows are assertions is read off `doc`, and a
/// twin recipe mints the same node ids, so a foreign evaluation would
/// have the wrong rows dropped.
pub fn certifying_vector<T: topo::AtRestPolicy + geom_core::Decide, P>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
) -> Result<VerdictVector, crate::ident::Mispaired> {
    match crate::ident::mispaired(doc.id(), ev.document) {
        Some(pairing) => Err(pairing),
        None => Ok(certifying_rows(doc, ev)),
    }
}

/// [`certifying_vector`] for a caller whose `ev` is its own run of
/// `doc`.
pub(crate) fn certifying_rows<T: topo::AtRestPolicy + geom_core::Decide, P>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
) -> VerdictVector {
    certifying_rows_of(doc, ev, ev)
}

/// [`certifying_rows`] of a leaf `ev` whose drive's witness is
/// `witness`, which says what is unfinished ([`certifies`]).
fn certifying_rows_of<
    T: topo::AtRestPolicy + geom_core::Decide,
    W: topo::AtRestPolicy + geom_core::Decide,
    P,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    witness: &Evaluation<W>,
) -> VerdictVector {
    let mut vector = VerdictVector::of(ev);
    (vector.rows).retain(|row| certifies(doc, witness, row.node));
    vector
}

/// Whether [`certifying_vector`] keeps `node`'s row: every node but a
/// [`Node::Assertion`] and an outline that is only unfinished at the
/// witness ([`Evaluation::unfinished`]). Nothing reads that outline, so
/// no answer of the drive is about it, whatever its steps decide over
/// the box.
fn certifies<W: topo::AtRestPolicy + geom_core::Decide, P>(
    doc: &Doc<P>,
    witness: &Evaluation<W>,
    node: RecipeNodeId,
) -> bool {
    !matches!(doc.node(node), Some(Node::Assertion(_))) && !witness.unfinished(node)
}

/// **The flip evidence a [`RefusalReason::FlipCrossing`] carries**: the
/// decisions the leaf answered with the other definite sign, at least
/// one by type.
///
/// **What it names**, per node whose record differs from the witness's
/// (`turns_at`), from the one comparison of the two records
/// ([`resolve::compare_at`](crate::resolve::compare_at)): the branch's
/// turn, the first choice the two take differently, then the checks'
/// turn, a check answered otherwise before the branch parts where
/// [`resolve::compare`](crate::resolve::compare) reads it as one; each
/// with its role, whichever turned. A node that failed is read
/// along what it decided before failing. A node where neither turned
/// names nothing here, and a leaf where no node turned is
/// [`RefusalReason::Parted`] instead.
///
/// **What it reads cannot weaken a certificate**, because certification
/// does not consult this at all. A leaf certifies on EXACT
/// [`VerdictVector`] equality, checks included; this evidence only NAMES
/// the decision behind a difference the strict comparison found.
#[derive(Debug, Clone, PartialEq)]
pub struct FlipEvidence {
    first: Turn,
    more: Vec<Turn>,
    standings: BTreeMap<RecipeNodeId, (RunStatus, RunStatus)>,
}

impl FlipEvidence {
    /// Evidence naming `first` and `more`, beside the nodes whose
    /// standing differs, the witness's first.
    #[must_use]
    pub fn new(
        first: Turn,
        more: Vec<Turn>,
        standings: BTreeMap<RecipeNodeId, (RunStatus, RunStatus)>,
    ) -> Self {
        Self {
            first,
            more,
            standings,
        }
    }

    /// The decisions that turned: never none. Nodes in evaluation
    /// order; within a node, its branch's turned choice first, then its
    /// checks' turn, whatever their order in its record.
    pub fn turns(&self) -> impl Iterator<Item = &Turn> {
        core::iter::once(&self.first).chain(&self.more)
    }

    /// **Whether both runs answered one of them**: a decision each took, or
    /// a search's candidate neither left undecided. A candidate that the
    /// witness alone reads in band refuses the leaf, and says nothing of
    /// whether the two builds differ there.
    #[must_use]
    pub fn both_answered(&self) -> bool {
        self.turns().any(|turn| match turn {
            Turn::Verdict { .. } | Turn::Structure(_) => true,
            Turn::Pair { turn, .. } => turn.from.answered() && turn.to.answered(),
        })
    }

    /// The nodes whose standing differs between the witness and the
    /// leaf, with the witness's standing first. A node that failed on a
    /// decision that turned is among them.
    #[must_use]
    pub fn standings(&self) -> &BTreeMap<RecipeNodeId, (RunStatus, RunStatus)> {
        &self.standings
    }
}

/// **One decision a leaf answered with the other definite sign.**
#[derive(Debug, Clone, PartialEq)]
pub enum Turn {
    /// A predicate's verdict at a node.
    Verdict {
        /// The node that decided it.
        node: RecipeNodeId,
        /// Whether another sign there changes what the node builds or
        /// only whether it refuses.
        role: Role,
        /// The predicate, the witness's sign and the leaf's.
        flip: VerdictFlip,
    },
    /// A search's candidate at a node: the leaf answered it, and the
    /// witness came to something else.
    Pair {
        /// The node whose search it is.
        node: RecipeNodeId,
        /// The role of the search's decisions, as a verdict's.
        role: Role,
        /// The search, the candidate, and each run's answer, the
        /// witness's first.
        turn: PairTurn,
    },
    /// A guided structure decision of the profile lift.
    Structure(StructureFlip),
}

impl Turn {
    /// The node the decision is at.
    #[must_use]
    pub fn node(&self) -> RecipeNodeId {
        match self {
            Self::Verdict { node, .. } | Self::Pair { node, .. } => *node,
            Self::Structure(f) => f.node,
        }
    }
}

/// A GUIDED structure decision the lane classified definitely
/// otherwise: this binding provably leaves the nominal elaboration's
/// structure. Carried unaltered, so the refusal names the decision the
/// profile lift itself named.
#[derive(Debug, Clone, PartialEq)]
pub struct StructureFlip {
    /// The profile node.
    pub node: RecipeNodeId,
    /// The lift's refusal, verbatim.
    pub refusal: Box<profile::StructureRefusal>,
}

/// Why a leaf is refused mass.
#[derive(Debug, Clone, PartialEq)]
pub enum RefusalReason {
    /// A genuine semantic sliver (the ratified PR-7 semantics): the
    /// deciding enclosure sits WHOLLY inside the ambiguity band
    /// `(ε, Kε)` and no smaller box could decide it, as its classifier
    /// recorded ([`geom_core::Indeterminate::terminal_sliver`]). Refused,
    /// never refined.
    SliverTerminal {
        /// The predicate that could not be decided.
        predicate: geom_core::Predicate,
    },
    /// The leaf answered a decision with the other definite sign: it
    /// provably leaves the nominal's branch. No-flips v1 — the far side
    /// is refused mass, never analyzed.
    FlipCrossing {
        /// The decisions that turned, named.
        flipped: Box<FlipEvidence>,
    },
    /// The leaf's record differs from the witness's and no decision
    /// turned: not proven the same build, not proven another. Refused at
    /// once, never bisected: a typed refusal while known causes of a
    /// parting are open, a kernel defect once they are closed.
    Parted {
        /// The first node, in evaluation order, whose record differs.
        node: RecipeNodeId,
        /// Where its two records part: the walk, the choices or the
        /// checks, and how and at which step along that walk
        /// ([`crate::resolve::Comparison::parted`]). Both runs built the
        /// node and their records differ, at every leaf that gets here
        /// (`difference` stops loud otherwise).
        at: PartedAt,
    },
    /// **Unreachable in v1**, and pinned so at the type: no machinery
    /// in this module constructs it. The variant exists because E6's
    /// ratified vocabulary names it and E8 says what it will mean — a
    /// box reaching across a solver fold/branch wall, refused with the
    /// W3 payload — and a vocabulary that grew a variant later would
    /// silently reclassify existing reports. The M6 solver is what
    /// makes it reachable.
    Bifurcation(Box<WitnessBifurcation>),
    /// **Unreachable in v1**, for the same reason as
    /// [`RefusalReason::Bifurcation`]: no real solution over part of
    /// the box (E8's elbow past straightening). Its mass is a
    /// product-level finding once a solver can prove it; nothing here
    /// invents a way to reach it.
    Infeasible,
    /// A budget was exhausted. Typed and priced — never a silent
    /// partial answer, and never a leaf quietly dropped from the
    /// receipt.
    Budget {
        /// Which bound stopped the refinement.
        kind: BudgetKind,
        /// The leaf's deciding node, which the bound left unsettled.
        /// Present on every leaf that was replayed, at every kind;
        /// `None` only for a box the leaf budget refused before
        /// replaying it, which decided nothing.
        stopped_on: Option<Deciding>,
    },
    /// The box could not be bisected: on every variable the deciding
    /// node reads the midpoint lands on an endpoint, so the `f64` grid
    /// itself is the bound. A floor and no budget: no setting changes it.
    Resolution(Deciding),
    /// The leaf's deciding node reads no variable of the box, so both
    /// halves of any split replay it on the inputs it had here. Not a
    /// budget: no setting changes it.
    ReadsNoVariable(Deciding),
}

/// **A leaf's deciding node**: the first node in evaluation order that
/// did not settle, whose reads choose the split, and how it left the
/// leaf unsettled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deciding {
    /// The node.
    pub node: RecipeNodeId,
    /// What it did instead of settling.
    pub unsettled: Unsettled,
}

/// How a leaf's deciding node left the leaf unsettled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsettled {
    /// A decision of its own came back indeterminate, or a question it asks
    /// was left open with no margin, by a search that no reading decided or
    /// one that ran out.
    Undecided,
    /// It failed typed, for a reason the driver does not prove definite
    /// over the box and so does not read as a flip.
    Failed {
        /// Which failure, without its payload.
        class: crate::NodeErrorClass,
        /// The failure as the document speaks it.
        cause: crate::Sentence,
    },
}

impl RefusalReason {
    /// The accounting class this reason prices under.
    pub fn class(&self) -> ReasonClass {
        match self {
            Self::SliverTerminal { .. } => ReasonClass::SliverTerminal,
            Self::FlipCrossing { .. } => ReasonClass::FlipCrossing,
            Self::Parted { .. } => ReasonClass::Parted,
            Self::Bifurcation(_) => ReasonClass::Bifurcation,
            Self::Infeasible => ReasonClass::Infeasible,
            Self::Budget { .. } => ReasonClass::Budget,
            Self::Resolution(_) => ReasonClass::Resolution,
            Self::ReadsNoVariable(_) => ReasonClass::ReadsNoVariable,
        }
    }
}

/// Which budget stopped the refinement, each the caller's to widen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetKind {
    /// Every variable the deciding node reads that the `f64` grid can
    /// still split had already been bisected
    /// [`DriveConfig::max_depth`] times.
    Depth {
        /// The bound.
        max_depth: u32,
    },
    /// The drive had reached [`DriveConfig::max_leaves`]: a box still on
    /// the frontier, refused before it was replayed, or a replayed leaf
    /// whose two halves the bound would not admit. Refused rather than
    /// forgotten.
    Leaves {
        /// The bound.
        max_leaves: usize,
    },
}

/// The reasons a mass column can be attributed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReasonClass {
    /// [`RefusalReason::SliverTerminal`].
    SliverTerminal,
    /// [`RefusalReason::FlipCrossing`].
    FlipCrossing,
    /// [`RefusalReason::Parted`].
    Parted,
    /// [`RefusalReason::Bifurcation`].
    Bifurcation,
    /// [`RefusalReason::Infeasible`].
    Infeasible,
    /// [`RefusalReason::Budget`].
    Budget,
    /// [`RefusalReason::Resolution`].
    Resolution,
    /// [`RefusalReason::ReadsNoVariable`].
    ReadsNoVariable,
}

impl ReasonClass {
    /// The class's stable name, for reports and the goldening form.
    pub fn name(self) -> &'static str {
        match self {
            Self::SliverTerminal => "sliver_terminal",
            Self::FlipCrossing => "flip_crossing",
            Self::Parted => "parted",
            Self::Bifurcation => "bifurcation",
            Self::Infeasible => "infeasible",
            Self::Budget => "budget",
            Self::Resolution => "resolution",
            Self::ReadsNoVariable => "reads_no_variable",
        }
    }
}

/// What a certified leaf's replay produced, node by node.
///
/// The per-node content key (E10's derived identity) rather than the
/// geometry: a drive can certify tens of thousands of leaves, and a
/// report is not a place to keep tens of thousands of bodies. The keys
/// are what the goldening form compares and what a consumer re-derives
/// geometry from, by evaluating the leaf again.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LeafResults {
    /// Per node, in evaluation order.
    pub node_keys: Vec<(RecipeNodeId, ContentKey)>,
}

/// A leaf the driver certified.
#[derive(Debug, Clone, PartialEq)]
pub struct CertifiedLeaf {
    /// The leaf's parameter box.
    pub box_: ParamBox,
    /// The identity of its verdict vector — equal to the witness
    /// build's, which is what certification MEANS.
    pub verdict_vector_key: VerdictVectorKey,
    /// What its replay produced.
    pub results: LeafResults,
    /// How this leaf's decisions were answered — the E12 receipt
    /// ([`SymbolicDials`]), `frozen` being this leaf's NEED of the
    /// drive's frozen set rather than the work it happened to do
    /// (`geom_core::SymCounts::frozen`). At a zero budget its
    /// `symbolic` column is zero, because the tier proves nothing.
    pub decisions: SymCounts,
}

/// A leaf the driver refused, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct RefusedLeaf {
    /// The leaf's parameter box.
    pub box_: ParamBox,
    /// The typed reason.
    pub reason: RefusalReason,
    /// How this leaf's decisions were answered before it refused — the
    /// E12 receipt ([`SymbolicDials`]), `frozen` being this leaf's NEED
    /// of the drive's frozen set (`geom_core::SymCounts::frozen`).
    pub decisions: SymCounts,
}

/// The counting receipt of one drive.
///
/// The subdivision is a binary tree over the analyzed box: each box is
/// certified, refused, or split in two. [`Receipt::holds`] is the
/// arithmetic that follows, and it is the shipped form of "the
/// certified and refused leaves cover the box exactly".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Receipt {
    /// Leaves certified.
    pub certified: usize,
    /// Leaves refused.
    pub refused: usize,
    /// Interior nodes of the subdivision tree — boxes that were split.
    pub splits: usize,
}

impl Receipt {
    /// The receipt identity: a binary tree with `splits` interior nodes
    /// has exactly `splits + 1` leaves, and every leaf is certified or
    /// refused.
    pub fn holds(&self) -> bool {
        self.certified + self.refused == self.splits + 1
    }
}

/// The E6 verdict over a parameter box.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamBoxVerdict {
    certified: Vec<CertifiedLeaf>,
    refused: Vec<RefusedLeaf>,
    accounting: MeasureAccounting,
    receipt: Receipt,
    decisions: SymCounts,
    symbolic: SymbolicDials,
    memo: sym::MemoSize,
    nodes: crate::eval::store::NodeStoreSize,
    witness_vector: Arc<VerdictVector>,
    root: ParamBox,
}

impl ParamBoxVerdict {
    /// The certified leaves.
    pub fn certified(&self) -> &[CertifiedLeaf] {
        &self.certified
    }

    /// The refused leaves.
    pub fn refused(&self) -> &[RefusedLeaf] {
        &self.refused
    }

    /// The measure accounting (E2).
    pub fn accounting(&self) -> &MeasureAccounting {
        &self.accounting
    }

    /// **What the drive's table came to** at its end
    /// (`DriveConfig::memo`): the nodes, plain forms and atom
    /// records it held and an estimate of the heap they occupied. The
    /// leaves' warm caches of it are not in the estimate
    /// (`geom_core::sym::MemoSize::bytes_estimate`).
    ///
    /// With the dial OFF the table serves nothing, so `nodes`, `forms`
    /// and `atoms` are zero — but `frozen` is not, and neither is
    /// `bytes_estimate`: the off lane still collects the drive's
    /// distinct freezes, which is what keeps the receipt's `frozen`
    /// column the same column in both lanes (the plate reads
    /// `frozen: 1044, bytes_estimate: 16704` there). The growth guard
    /// is a reading of the lane that holds forms.
    ///
    /// Not part of the receipt: it is the memo's SIZE, a cost, and the
    /// verdict reports it so a guard can be written against it rather
    /// than re-derived by instrumenting the tier.
    pub fn table_size(&self) -> sym::MemoSize {
        self.memo
    }

    /// **What the drive's node results came to** ([`MemoDial::Nodes`]):
    /// the results held, one per key, and the leaves replayed without
    /// the store because the shape report was recording. Empty with the
    /// store off.
    /// Not part of the receipt: a cost, as [`Self::table_size`] is.
    pub fn node_store(&self) -> crate::eval::store::NodeStoreSize {
        self.nodes
    }

    /// The counting receipt.
    pub fn receipt(&self) -> Receipt {
        self.receipt
    }

    /// **The E12 receipt**: how this drive's predicate decisions were
    /// answered — `symbolic` against `numeric`, with `frozen` beside
    /// them. Each distinct node result is counted once however many
    /// leaves hold it, each part once by the reference it ran however
    /// many runs of it the leaves made, and a node's refusal before its
    /// keys once per leaf that made it. So the total can fall below a
    /// single leaf's receipt: a leaf that runs one part under two
    /// documents holds both runs, and the total holds one.
    ///
    /// **`frozen` is the odd one out**: the decision columns are sums
    /// over what the leaves hold, and `frozen` is a SET — the DISTINCT nodes
    /// frozen over the drive (`geom_core::sym::DriveMemo::frozen`),
    /// which is not the sum of the leaves' own columns because those
    /// are sets over the same nodes and they overlap.
    /// `SymCounts::frozen` argues both receipts' column.
    ///
    /// All zero when the drive opened no leaf.
    pub fn decisions(&self) -> SymCounts {
        self.decisions
    }

    /// The witness build's CERTIFYING verdict vector — the thing every
    /// certified leaf's vector was compared against, shipped once.
    ///
    /// [`certifying_vector`]'s, not [`VerdictVector::of`]'s: it
    /// carries no `Assertion` row, because a report node's verdict is
    /// not part of what certification means. A consumer who wants the
    /// whole vector of an evaluation takes `of` over that evaluation.
    pub fn witness_vector(&self) -> &VerdictVector {
        &self.witness_vector
    }

    /// The box that was driven.
    pub fn root(&self) -> &ParamBox {
        &self.root
    }

    /// **The tier this drive ran at** ([`SymbolicDials`]).
    ///
    /// Shipped on the verdict because every consumer that REPLAYS a
    /// certified leaf — a stackup's content tie, a measure hull, a
    /// histogram row, an assertion read-back — has to replay it the way
    /// the driver certified it. A leaf certified with the symbolic rules
    /// on can carry a node that a replay with them off refuses, and a
    /// consumer that replayed at the wrong tier would report the
    /// verdict as "not of this build" rather than reading it.
    pub fn symbolic(&self) -> SymbolicDials {
        self.symbolic
    }

    /// The replay lane [`Self::symbolic`] names — the currency
    /// `crate::eval::replay_leaf` takes.
    pub(crate) fn lane(&self) -> crate::eval::LeafLane {
        self.symbolic.lane()
    }

    /// The verdict's goldening form: a deterministic, float-exact text
    /// rendering (the form M10-6 consumes).
    ///
    /// Every float is written as its exact bits, so the text is a
    /// faithful image of the verdict rather than a rounded picture of
    /// it, and two runs whose verdicts differ anywhere produce
    /// different text.
    pub fn serialize(&self) -> String {
        use core::fmt::Write as _;
        let mut s = String::new();
        let _ = writeln!(
            s,
            "receipt certified={} refused={} splits={} holds={}",
            self.receipt.certified,
            self.receipt.refused,
            self.receipt.splits,
            self.receipt.holds()
        );
        let _ = writeln!(s, "witness_vector {:032x}", self.witness_vector.key());
        for leaf in &self.certified {
            let _ = writeln!(
                s,
                "certified {} key={:032x}",
                render_box(&leaf.box_),
                leaf.verdict_vector_key
            );
        }
        for leaf in &self.refused {
            let _ = writeln!(
                s,
                "refused {} {}",
                render_box(&leaf.box_),
                render_reason(&leaf.reason)
            );
        }
        // The symbolic tier's receipt, where the drive decided
        // anything: a drive that opened no leaf counts nothing.
        if self.decisions != SymCounts::default() {
            let _ = write!(
                s,
                "decisions symbolic={} numeric={} frozen={}",
                self.decisions.symbolic, self.decisions.numeric, self.decisions.frozen
            );
            // The door's REFUSAL column, present only when non-zero: a
            // registration the witness separated. Zero on every
            // document that behaves, so a clean drive serializes what
            // it serialized before.
            if self.decisions.registrations_refused != 0 {
                let _ = write!(
                    s,
                    " registrations_refused={}",
                    self.decisions.registrations_refused
                );
            }
            // **How many of the discharges above a RETRY carried**
            // (`geom_core::SymCounts::retried`, SYM-9), by the same
            // present-only-when-nonzero rule: the ladder is entered
            // only on a refusal, so a drive it closes nothing on
            // serializes the line it serialized before the ladder
            // existed. At the nominal it closes something on two of the
            // five documents SYM-9 measured (R2's link and bracket).
            //
            // It is not a second discharge column: a retry's answer
            // lands in `symbolic`, and this says how many of those the
            // second attempt is holding up.
            if self.decisions.retried != 0 {
                let _ = write!(s, " retried={}", self.decisions.retried);
            }
            let _ = writeln!(s);
        }
        let _ = write!(s, "{}", self.accounting.serialize());
        s
    }

    /// **The human form** (M10-6 §2), beside the goldening one and
    /// never instead of it: leaf counts as counts, masses as
    /// percentages, the tail on its own line, and the
    /// priced-or-forced basis stated rather than assumed.
    ///
    /// It takes the analyzed box because the BASIS is a property of
    /// the box's distributions, not of the verdict: a drive over a
    /// band-only box produces exactly the same masses as one over a
    /// uniform box, and only the box knows that none of them is a
    /// probability ([`crate::report::MassBasis`]). Each variable a line
    /// names is spoken from `doc`, the document the drive ran over, and
    /// mentioned in it: one sentence per line.
    pub fn render<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
        analyzed: &AnalyzedBox,
    ) -> crate::Lines {
        let by = crate::Speaker::of(doc);
        let mut s = crate::Sentence::new();
        let r = self.receipt;
        let _ = writeln!(
            s,
            "drive over {} axis/axes: {} certified, {} refused ({} splits; receipt {})",
            self.root.axes().len(),
            r.certified,
            r.refused,
            r.splits,
            if r.holds() { "holds" } else { "BROKEN" }
        );
        let mut classes: BTreeMap<&'static str, usize> = BTreeMap::new();
        for leaf in &self.refused {
            *classes.entry(leaf.reason.class().name()).or_default() += 1;
        }
        for (class, n) in &classes {
            let _ = writeln!(s, "  {n} leaf/leaves refused {class}");
            if *class != ReasonClass::ReadsNoVariable.name() {
                continue;
            }
            // Each node once, with what it did.
            let named: BTreeMap<RecipeNodeId, &Unsettled> = self
                .refused
                .iter()
                .filter_map(|leaf| match &leaf.reason {
                    RefusalReason::ReadsNoVariable(d) => Some((d.node, &d.unsettled)),
                    _ => None,
                })
                .collect();
            for (node, unsettled) in named {
                let said = by.mention(&doc.spoken(node));
                let _ = match unsettled {
                    Unsettled::Undecided => say!(
                        &mut s,
                        "    ",
                        said,
                        " is undecided and reads no variable of the box: no split changes it\n"
                    ),
                    Unsettled::Failed { cause, .. } => say!(
                        &mut s,
                        "    ",
                        said,
                        " fails and reads no variable of the box: no split changes it (",
                        cause,
                        ")\n"
                    ),
                };
            }
        }
        let d = self.decisions;
        if d != SymCounts::default() {
            let total = d.decisions();
            let share = if total == 0 {
                0.0
            } else {
                100.0 * (d.symbolic as f64) / (total as f64)
            };
            let _ = write!(
                s,
                "  {} of {total} decisions were proven zero by the symbolic tier ({share:.1}%)",
                d.symbolic
            );
            // How many of those a retry carried
            // (`geom_core::SymCounts::retried`).
            if d.retried != 0 {
                let _ = write!(
                    s,
                    "; {} of those discharges reached only by a second attempt",
                    d.retried
                );
            }
            // A refusal is louder than a count: it says a constructor
            // stated something this box contradicts.
            if d.registrations_refused != 0 {
                let _ = write!(
                    s,
                    "; {} registration(s) REFUSED by the witness",
                    d.registrations_refused
                );
            }
            let _ = writeln!(s, "; {} form(s) frozen", d.frozen);
        }
        let _ = say!(
            &mut s,
            crate::report::MassBudget::of(&self.accounting, analyzed).render(doc)
        );
        s.lines()
    }

    /// The verdict's content key: the identity of everything
    /// [`Self::serialize`] renders.
    ///
    /// The verdict is a pure function of (the recipe slice, the box,
    /// ε, K, the config), so this key is one too — derived on demand,
    /// never persisted (E10).
    pub fn content_key(&self) -> ContentKey {
        let mut h = KeyHasher::new();
        h.write_tag(0xE7);
        h.write_str(&self.serialize());
        h.finish()
    }
}

/// The E2 accounting: where the box's mass went.
///
/// Bare public fields, where [`ParamBoxVerdict`] keeps its own behind
/// accessors, and the difference is deliberate: a verdict has an
/// INVARIANT its accessors protect (the receipt identity ties its two
/// leaf lists together, so handing out `&mut` to one of them would let
/// a caller break it), while this is a record of four independently
/// meaningful numbers with no relation to enforce between them. A
/// consumer builds one to ask [`Self::total`] what it composes to —
/// which is exactly what the accounting probe does — and no accessor
/// would add a guarantee.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasureAccounting {
    /// Mass on certified leaves.
    pub certified: Result<f64, MeasureUnavailable>,
    /// Mass on refused leaves, per reason. Only the classes that
    /// actually occurred appear.
    pub refused: BTreeMap<ReasonClass, Result<f64, MeasureUnavailable>>,
    /// The mass OUTSIDE the analyzed box (E2's tail): reported, never
    /// dropped. Zero for a box that is its own support.
    pub unanalyzed: Result<f64, MeasureUnavailable>,
    /// **Chamber containment** (E2's amendment): every leaf touching
    /// the analyzed box's boundary is `FlipCrossing`-refused, so the
    /// witness chamber is contained in the box and ALL tail mass is
    /// provably off-branch rather than merely unexamined. The
    /// unresolved budget below is then EXACT rather than conservative.
    pub containment: bool,
}

impl MeasureAccounting {
    /// **Every column here is an UNCONDITIONAL mass** — a share of the
    /// whole measure, not a share of the analyzed box.
    ///
    /// A leaf is priced by [`crate::analysis::box_mass`], which answers
    /// "the mass this distribution puts INSIDE `sub`" under the
    /// parameter's own law; nothing divides by the analyzed box's mass
    /// anywhere on the path. So the leaves already sum to
    /// `∏(1 - tᵢ) = 1 - tail`, and the tail is E2's "explicit ADDITIVE
    /// term" rather than a factor. Composition is therefore addition,
    /// and the two doors below are the only place it happens.
    ///
    /// This sentence is load-bearing and was wrong once: the columns
    /// were composed as `t·(1 - tail) + tail`, which is the right
    /// arithmetic for CONDITIONAL columns and understates a normal
    /// axis's total by `tail·(1 - tail)` — 0.27% at the ±3σ default
    /// policy, and it understated the unresolved budget by the whole
    /// tail, which is the unsafe direction for E10's honesty gate.
    ///
    /// Certified + every refused column + tail. On a drive whose
    /// columns all price, this is 1 up to the `f64` error of summing
    /// the leaf masses. Refuses when any column refuses — a total over
    /// an unpriceable column is not a total.
    ///
    /// # Errors
    ///
    /// The first [`MeasureUnavailable`] among the columns.
    pub fn total(&self) -> Result<f64, MeasureUnavailable> {
        let mut t = self.certified.clone()?;
        for m in self.refused.values() {
            t += m.clone()?;
        }
        Ok(t + self.unanalyzed.clone()?)
    }

    /// The **unresolved-mass budget** (E2/E10's single honesty gate):
    /// refused mass plus tail, both unconditional (see [`Self::total`]).
    /// `containment` says whether it is exact or conservative.
    ///
    /// # Errors
    ///
    /// The first [`MeasureUnavailable`] among the refused columns or
    /// the tail.
    pub fn unresolved(&self) -> Result<f64, MeasureUnavailable> {
        let mut unresolved = self.unanalyzed.clone()?;
        for m in self.refused.values() {
            unresolved += m.clone()?;
        }
        Ok(unresolved)
    }

    /// The goldening form's accounting block.
    fn serialize(&self) -> String {
        use core::fmt::Write as _;
        let mut s = String::new();
        let _ = writeln!(s, "mass certified {}", render_mass(&self.certified));
        for (class, m) in &self.refused {
            let _ = writeln!(s, "mass {} {}", class.name(), render_mass(m));
        }
        let _ = writeln!(s, "mass unanalyzed {}", render_mass(&self.unanalyzed));
        let _ = writeln!(s, "containment {}", self.containment);
        s
    }
}

/// A drive that could not start.
///
/// Not a leaf class: E6's refusal vocabulary describes what a leaf of a
/// subdivision proved, and these two describe a document that has no
/// subdivision to run. Keeping them out of [`RefusalReason`] is what
/// keeps `Infeasible` genuinely unreachable in v1 instead of becoming
/// the drawer everything awkward goes in.
#[derive(Debug, Clone, PartialEq)]
pub enum DriveRefusal {
    /// The witness build itself does not build: there is no branch for
    /// leaves to be certified against. `cause` renders the node's typed
    /// error; evaluating the document at `f64` hands back the error itself.
    ///
    /// Or it builds, past a question that no reading of the kernel's answers:
    /// no leaf certifies over one, whatever its size. `cause` then says what was
    /// asked, and the way on.
    WitnessDoesNotBuild {
        /// The first node, in evaluation order, that did not build, or
        /// where each does the first that left a question open, spoken from
        /// the driven document.
        node: SpokenNode,
        /// The node error, or the question, said from the driven document.
        cause: crate::Sentence,
    },
    /// The box has no varying axis: nothing is declared to vary, so
    /// there is no parameter box to subdivide. The nominal build
    /// answers this document completely, and saying so is more useful
    /// than returning a one-leaf verdict that looks like an analysis.
    NothingVaries,
    /// An evaluation the drive ran stopped short: its caller canceled,
    /// or it ran out of its member budget ([`crate::Stop`]). A leaf
    /// whose replay holds a prefix decided nothing, so the drive has no
    /// verdict to report.
    Stopped(crate::Stopped),
}

impl crate::Say for DriveRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::WitnessDoesNotBuild { node, cause } => say!(
                f,
                "the witness build gives no answer at ",
                by.mention(node),
                ": ",
                cause,
                " — there is no branch to certify leaves against"
            ),
            Self::NothingVaries => f.write_str(
                "no parameter of this document declares a distribution, so the analyzed box has \
                 no varying axis — the nominal build is the whole answer",
            ),
            Self::Stopped(stopped) => write!(f, "the drive stopped: {stopped}"),
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for DriveRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for DriveRefusal {}

/// **The WITNESS build's options**: the document at its nominals, over
/// the analysed box collapsed to the nominal (`ParamBox::at_nominal`),
/// the environment a leaf binds at the box's centre. At `f64` that is
/// the build, and its profile nodes log both passes as a leaf's do
/// (`ProfileLane`), so the two verdict vectors compare. [`drive`]
/// evaluates its witness at f64 under exactly these.
#[must_use]
pub fn witness_options(analyzed: &AnalyzedBox, stop: &crate::Stop) -> EvalOptions {
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(analyzed).at_nominal())),
        ..lane_opts(stop)
    }
}

/// **The witness build of a drive**: the document at its nominals, at
/// `f64`, under [`witness_options`] and `resolver`. Its profile nodes
/// log both passes, as a leaf's do (`ProfileLane`), so the two verdict
/// vectors compare.
///
/// # Errors
///
/// [`DriveRefusal::Stopped`] for a run that stopped short, and
/// [`DriveRefusal::WitnessDoesNotBuild`] unless every node is usable and
/// left no question open.
pub(crate) fn witness_build(
    doc: &Doc<ProfileProgram>,
    analyzed: &AnalyzedBox,
    resolver: Option<&Arc<dyn crate::part::PartResolver>>,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<Evaluation<f64>, DriveRefusal> {
    let box_ = ParamBox::of(analyzed);
    let opts = EvalOptions {
        resolver: resolver.cloned(),
        ..witness_options(analyzed, stop)
    };
    let witness: Evaluation<f64> = evaluate(doc, None, &stop.cancel, &opts, tol)
        .map_err(|run| DriveRefusal::Stopped(run.into()))?;
    match does_not_build(doc, |var| spans(&box_, var), &witness) {
        Some(refusal) => Err(refusal),
        None => Ok(witness),
    }
}

/// [`DriveRefusal::WitnessDoesNotBuild`] for a finished `f64` build
/// with a node that is not usable, naming the first in evaluation
/// order ([`first_unusable`]), or else one with a question that no
/// reading answers ([`OpenQuestion::ends_the_drive`]) at a node that a certificate reads
/// ([`certifies`]) and that an axis of the box moves (`varies`, [`moves`]):
/// no leaf certifies over such a node, so the drive says so once, before any.
/// `None` where there is neither.
pub(crate) fn does_not_build(
    doc: &Doc<ProfileProgram>,
    varies: impl Fn(VarId) -> bool,
    built: &Evaluation<f64>,
) -> Option<DriveRefusal> {
    first_unusable(doc, built)
        .or_else(|| {
            (built.order.iter())
                .filter(|&&id| certifies(doc, built, id))
                .filter_map(|&id| Some((id, open_question(built, id)?.ends_the_drive()?)))
                .find(|&(id, _)| moves(doc, &varies, id))
                .map(|(id, cause)| (doc.spoken(id), cause))
        })
        .map(|(node, cause)| DriveRefusal::WitnessDoesNotBuild { node, cause })
}

/// **The first node of a finished `f64` build that is not usable**, in
/// evaluation order, spoken from `doc`, and why: its own error, or the
/// standing, said from `doc` with each node it names a mention there.
/// `None` when every node is usable. An outline only unfinished, which
/// nothing reads ([`Evaluation::unfinished`]), is none of them: nothing
/// is wrong with it, and no answer reads it. The drive's witness, the
/// Monte-Carlo nominal and a range's admission refuse on it alike.
pub(crate) fn first_unusable(
    doc: &Doc<ProfileProgram>,
    built: &Evaluation<f64>,
) -> Option<(SpokenNode, crate::Sentence)> {
    let standing = (built.order.iter())
        .filter(|&&id| !built.unfinished(id))
        .find_map(|&id| built.built(id).err())?;
    let node = standing.node();
    let cause = built
        .node_error(node)
        .map_or_else(|| standing.spoken(doc), |e| e.kind_spoken(doc, built));
    Some((doc.spoken(node), cause))
}

/// **What one drive's leaves share** ([`MemoDial`]): the table, serving
/// forms or only counting the freezes, and the node results of the lane
/// the leaves run at, keyed by what each node reads of a box.
pub(crate) struct DriveMemos {
    pub(crate) table: Arc<sym::DriveMemo>,
    reads: Arc<crate::eval::store::ReadSets>,
    nodes: LaneStore,
    /// Leaves replayed without the store while the shape report
    /// recorded decisions.
    unserved: std::sync::atomic::AtomicUsize,
}

/// The node results of one drive, at its leaves' scalar; `None` with
/// the store off.
type LaneStore = Option<crate::eval::store::NodeStore<Sym<Interval>>>;

impl core::fmt::Debug for DriveMemos {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            table,
            reads: _,
            nodes: _,
            unserved: _,
        } = self;
        f.debug_struct("DriveMemos")
            .field("table", table)
            .field("nodes", &self.size())
            .finish_non_exhaustive()
    }
}

impl DriveMemos {
    /// The memos of a drive of `doc` at `dial` and `symbolic`, whose
    /// leaves run at `opts` ([`leaf_options`]).
    pub(crate) fn new(
        doc: &Doc<ProfileProgram>,
        dial: MemoDial,
        symbolic: SymbolicDials,
        opts: &EvalOptions,
    ) -> Self {
        let table = Arc::new(if dial.serves_table() {
            sym::DriveMemo::new(symbolic.budget(), symbolic.rules)
        } else {
            sym::DriveMemo::counting_only(symbolic.budget(), symbolic.rules)
        });
        let reads = Arc::new(crate::eval::store::ReadSets::of(doc));
        // A store's results are read only by runs at its seat: the leaves'
        // options, and the table their sessions are on.
        let nodes = match dial {
            MemoDial::Off | MemoDial::Table => None,
            MemoDial::Nodes => Some(crate::eval::store::NodeStore::new(
                Arc::clone(&reads),
                crate::eval::PriorSeat::of(doc, opts, Some(table.token())),
            )),
        };
        Self {
            table,
            reads,
            nodes,
            unserved: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// **One leaf's replay over `box_`**: served from `store` where the
    /// drive has one, and evaluated whole where it has none or where the
    /// shape report is recording decisions on this thread when the leaf
    /// runs (a served node records no row: `sym::reports_decisions`).
    fn replay<T: crate::eval::OwnRecord>(
        &self,
        doc: &Doc<ProfileProgram>,
        store: Option<&crate::eval::store::NodeStore<T>>,
        box_: &Arc<ParamBox>,
        opts: &EvalOptions,
        stop: &crate::Stop,
        tol: Tol,
    ) -> Result<Evaluation<T>, crate::Stopped> {
        let leaf = match store {
            Some(store) if !sym::reports_decisions() => {
                crate::eval::evaluate_served(doc, store, box_, &stop.cancel, opts, tol)
            }
            served => {
                if served.is_some() {
                    self.unserved
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                let opts = EvalOptions {
                    param_box: Some(Arc::clone(box_)),
                    ..opts.clone()
                };
                evaluate(doc, None, &stop.cancel, &opts, tol)
            }
        };
        leaf.map_err(crate::Stopped::from)
    }

    /// Held entries answered as duplicates (test support, [`Schedule`]).
    #[cfg(any(test, feature = "test-support"))]
    fn force_duplicates(&mut self, forcing: crate::eval::store::Forcing) {
        if let Some(store) = &mut self.nodes {
            store.force_duplicates(forcing);
        }
    }

    /// What the node results came to.
    pub(crate) fn size(&self) -> crate::eval::store::NodeStoreSize {
        let mut size = self
            .nodes
            .as_ref()
            .map_or_else(crate::eval::store::NodeStoreSize::default, |store| {
                store.size()
            });
        size.unserved_leaves = self.unserved.load(std::sync::atomic::Ordering::Relaxed);
        size
    }
}

/// **Drives the document over the analyzed box** (E6).
///
/// Read-only: `doc` is shared, the result is a value, and nothing on
/// this path can write, re-witness, or edit the document.
///
/// The verdict is a pure function of (the recipe slice, `analyzed`,
/// `tol`'s ε and K, `config`) — the same inputs give the same verdict
/// bit for bit, in either schedule (D9).
///
/// # Errors
///
/// [`DriveRefusal`] when the document has no branch to certify against
/// or no axis to subdivide.
pub fn drive(
    doc: &Doc<ProfileProgram>,
    analyzed: &AnalyzedBox,
    config: &DriveConfig,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<ParamBoxVerdict, DriveRefusal> {
    drive_scheduled(doc, analyzed, config, Schedule::Natural, stop, tol)
}

/// **How a parallel drive's leaves meet the store's claims**: as the
/// schedule has them, or, as test support, with held entries answered
/// as duplicates (`eval::store::Forcing`), a schedule a parallel drive
/// can take at any node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Schedule {
    Natural,
    /// Every held entry a duplicate.
    #[cfg(any(test, feature = "test-support"))]
    EveryHeldADuplicate,
    /// About a third of held entries duplicates, chosen by key and the
    /// seed: a leaf is served some nodes and computes others.
    #[cfg(any(test, feature = "test-support"))]
    SomeHeldDuplicates(u64),
}

/// **What a drive opens with**: the root box, the witness build, its
/// certifying vector and key, and the drive's tables. A drive's leaves
/// are replayed against these, and so is the lane-parity test's
/// zero-width replay (`test_support::lanes_at_the_nominal`).
pub(crate) struct Opening {
    pub(crate) root: ParamBox,
    pub(crate) witness: Evaluation<f64>,
    pub(crate) witness_vector: VerdictVector,
    pub(crate) witness_key: VerdictVectorKey,
    pub(crate) memo: DriveMemos,
}

/// Opens a drive of `doc` over `analyzed` ([`Opening`]).
///
/// # Errors
///
/// [`DriveRefusal::NothingVaries`] for a box with no axis, and the
/// witness's own refusal ([`witness_build`]).
pub(crate) fn open(
    doc: &Doc<ProfileProgram>,
    analyzed: &AnalyzedBox,
    config: &DriveConfig,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<Opening, DriveRefusal> {
    let root = ParamBox::of(analyzed);
    if root.varying().next().is_none() {
        return Err(DriveRefusal::NothingVaries);
    }
    let witness = witness_build(doc, analyzed, None, stop, tol)?;
    let witness_vector = certifying_rows(doc, &witness);
    let witness_key = witness_vector.key();
    // **The drive's table**, created before the level loop and dropped
    // after it, so it holds nothing of the next drive. One for the
    // drive and not one per worker: the `frozen` column it answers is
    // the distinct nodes frozen over the DRIVE, and a value one leaf
    // built is read in another through it. With the memo dial off it
    // serves nothing and only counts the freezes, so the column is the
    // same column at every dial.
    let memo = DriveMemos::new(doc, config.memo, config.symbolic, &leaf_options(None, stop));
    Ok(Opening {
        root,
        witness,
        witness_vector,
        witness_key,
        memo,
    })
}

/// [`drive`] under `schedule`.
pub(crate) fn drive_scheduled(
    doc: &Doc<ProfileProgram>,
    analyzed: &AnalyzedBox,
    config: &DriveConfig,
    schedule: Schedule,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<ParamBoxVerdict, DriveRefusal> {
    // The witness EVALUATION stays alive for the whole drive, not just
    // long enough to take its vector: a leaf's turns are named against
    // its records, a failed node's included, which the vector does not
    // hold. One build's worth of geometry, held once per drive.
    let Opening {
        root,
        witness,
        witness_vector,
        witness_key,
        mut memo,
    } = open(doc, analyzed, config, stop, tol)?;
    let witness_vector = Arc::new(witness_vector);

    let mut certified: Vec<CertifiedLeaf> = Vec::new();
    let mut refused: Vec<RefusedLeaf> = Vec::new();
    let mut splits = 0usize;
    let mut total = Total::default();
    #[cfg(any(test, feature = "test-support"))]
    match schedule {
        Schedule::Natural => {}
        Schedule::EveryHeldADuplicate => {
            memo.force_duplicates(crate::eval::store::Forcing::Every);
        }
        Schedule::SomeHeldDuplicates(seed) => {
            memo.force_duplicates(crate::eval::store::Forcing::Some(seed));
        }
    }
    #[cfg(not(any(test, feature = "test-support")))]
    let _ = (&mut memo, schedule);

    // A level-synchronous frontier, so the sequential and the parallel
    // schedule visit the same boxes in the same order and combine them
    // positionally (D9 idiom 1: an indexed map, never an accumulation).
    let mut frontier: Vec<Box_> = vec![Box_ {
        box_: root.clone(),
        depths: BTreeMap::new(),
    }];
    while !frontier.is_empty() {
        // The leaf budget is checked against what the frontier ALREADY
        // guarantees: every box on it becomes at least one leaf. When
        // it cannot fit, the whole frontier refuses — the boxes are
        // priced and reported, never dropped.
        if certified.len() + refused.len() + frontier.len() > config.max_leaves {
            for b in frontier.drain(..) {
                // A box the budget refuses before it is replayed decided
                // nothing, so its receipt is empty rather than absent.
                refused.push(RefusedLeaf {
                    box_: b.box_,
                    reason: RefusalReason::Budget {
                        kind: BudgetKind::Leaves {
                            max_leaves: config.max_leaves,
                        },
                        stopped_on: None,
                    },
                    decisions: SymCounts::default(),
                });
            }
            break;
        }
        let leaf = |b: &Box_| {
            classify(
                doc,
                &b.box_,
                &witness,
                &witness_vector,
                witness_key,
                config.symbolic,
                &memo,
                None,
                stop,
                tol,
            )
        };
        let verdicts: Result<Vec<(LeafVerdict, SymCounts, Rests)>, crate::Stopped> =
            if config.parallel {
                // Every leaf is collected before a stop is chosen, so the one
                // reported is the first in frontier order whatever the
                // schedule, as the stackup's and the MC lane's maps do.
                geom_core::k_stats::par_map(&frontier, leaf)
                    .into_iter()
                    .collect()
            } else {
                frontier.iter().map(leaf).collect()
            };
        let verdicts = verdicts.map_err(DriveRefusal::Stopped)?;
        let mut next = Vec::new();
        let level = frontier.len();
        for (i, (b, (v, counts, rests))) in frontier.drain(..).zip(verdicts).enumerate() {
            total.absorb(rests);
            match v {
                LeafVerdict::Certified(leaf) => certified.push(leaf),
                LeafVerdict::Refused(reason) => refused.push(RefusedLeaf {
                    box_: b.box_,
                    reason,
                    decisions: counts,
                }),
                // The budget is enforced AT ADMISSION, not after the
                // fact: splitting turns one box into two, so the split
                // is refused unless the leaf count it commits to still
                // fits. The lower bound counts what is already final
                // (`certified + refused`), what this level has left to
                // fold (each of which becomes at least one leaf), what
                // is already queued for the next level, and the two
                // halves this split would add.
                //
                // Checking after the level instead admitted a frontier
                // of exactly `max_leaves` and then split every box in
                // it, overshooting the bound by up to 2x. The receipt
                // held either way — nothing was ever dropped — but
                // "how many leaves one drive may produce" has to be
                // the number it says.
                //
                // A deciding node that reads nothing of the box, and one
                // the grid cannot halve, are asked first: no budget is
                // why that leaf stops.
                LeafVerdict::Bisect(deciding) => {
                    let pending = level - i - 1;
                    let committed = certified.len() + refused.len() + pending + next.len();
                    // Every node an evaluation orders is a node of the
                    // document, and `free_reads` holds every one.
                    debug_assert!(
                        memo.reads.reads(deciding.node).is_some(),
                        "the deciding node {deciding:?} is in no read set"
                    );
                    let split = bisect(
                        &b,
                        &root,
                        memo.reads.reads(deciding.node).unwrap_or(&BTreeSet::new()),
                        config.max_depth,
                    );
                    let unsplit = match split {
                        Err(floor @ (Unsplit::Unread | Unsplit::Grid)) => floor,
                        _ if committed + 2 > config.max_leaves => {
                            Unsplit::Budget(BudgetKind::Leaves {
                                max_leaves: config.max_leaves,
                            })
                        }
                        Err(unsplit) => unsplit,
                        Ok((a, c)) => {
                            splits += 1;
                            next.push(a);
                            next.push(c);
                            continue;
                        }
                    };
                    let reason = unsplit.refusal(deciding);
                    refused.push(RefusedLeaf {
                        box_: b.box_,
                        reason,
                        decisions: counts,
                    });
                }
            }
        }
        frontier = next;
    }

    #[cfg(feature = "probe")]
    if config.k_probe == KProbe::CertifiedMidpoints {
        for leaf in &certified {
            probe_midpoint(doc, &leaf.box_, config.symbolic, stop, tol);
        }
    }

    let receipt = Receipt {
        certified: certified.len(),
        refused: refused.len(),
        splits,
    };
    // The receipt identity, checked on EVERY drive — D9 row 5's
    // tripwire class, and a tripwire rather than a proof by the same
    // rule's clause (i): nothing typed rides on it, and the identity
    // itself is shipped on the verdict, so a consumer re-checks it
    // without trusting this module ([`Receipt::holds`]).
    //
    // Calibration (clause iii): the population is every box the loop
    // above pops, and the margin is zero — this is an exact integer
    // identity over a binary tree, not an estimated ceiling. Each box
    // is certified, refused, or split into exactly two, so a firing
    // assertion means a box escaped its bucket, which is a bug in this
    // module and cannot be caused by any document. Every drive in
    // `m10_3_driver_interval.rs` asserts it on the shipped value too,
    // which is what keeps it checked in a release build.
    debug_assert!(
        receipt.holds(),
        "receipt identity broken: {receipt:?} — a box escaped its bucket"
    );
    // **The drive's `frozen` column**, and the one place it is written:
    // the DISTINCT nodes frozen over the drive (`SymCounts::frozen`
    // argues the column; `SymCounts::absorb` is why it is not a sum).
    let mut decisions = total.total();
    decisions.frozen = memo.table.frozen();
    let accounting = account(analyzed, &root, &certified, &refused);
    Ok(ParamBoxVerdict {
        certified,
        refused,
        accounting,
        receipt,
        decisions,
        symbolic: config.symbolic,
        memo: memo.table.size(),
        nodes: memo.size(),
        witness_vector,
        root,
    })
}

/// The evaluation options every pass of a drive uses: sequential
/// (leaf-level parallelism is the driver's, and nesting a rayon scope
/// per leaf inside one buys nothing), and no memo.
///
/// **Crate-visible because the clearance engine replays INSIDE a leaf**
/// ([`crate::clearance`]) and must replay it the way this driver
/// certified it. Two copies of these options are two lanes: a clearance
/// query whose options drifted from the driver's would be
/// certifying a body other than the one the leaf's verdict vector is
/// about.
///
/// The SCALAR is the other half of "the way this driver certified it",
/// and it does not ride here: it rides on the verdict
/// ([`ParamBoxVerdict::symbolic`]) and reaches a consumer through
/// `crate::eval::replay_leaf`.
pub(crate) fn lane_opts(stop: &crate::Stop) -> EvalOptions {
    // `EvalOptions::default()` already mints an epoch; minting a second
    // one to overwrite it burnt a process-global counter per leaf, and
    // a drive is tens of thousands of leaves. The epoch is a
    // stale-result discrimination token for a caller holding several
    // in-flight evaluations, which a drive is not: each leaf's result
    // is consumed before the next is asked for.
    stop.options(EvalOptions::default())
}

/// A frontier entry: a box and how many times each axis has been split
/// to reach it (the per-axis depth budget's currency).
struct Box_ {
    box_: ParamBox,
    depths: BTreeMap<VarId, u32>,
}

/// What one leaf's replay decided.
pub(crate) enum LeafVerdict {
    Certified(CertifiedLeaf),
    Refused(RefusalReason),
    /// Unsettled at its deciding node, whose reads choose the split
    /// ([`bisect`]).
    Bisect(Deciding),
}

/// The leaf protocol: replay this box at the configured lane scalar and
/// classify, answering the verdict beside the leaf's own E12 receipt.
///
/// **Which scalar, and why the choice is here rather than inside**
/// (E12). The replay runs at `Sym<Interval>` inside a fresh session at
/// the drive's dials ([`geom_core::sym::with_session_memo_retry`]): the
/// numeric channel is `Interval`'s arithmetic, and the tier adds the
/// expression, read as the module docs say ("What the wrapper adds").
///
/// The session is per-CALL and thread-local, and under the parallel
/// schedule each leaf runs wholly on one rayon thread. What a leaf
/// holds of its own is its box's brackets, the caches valid for that
/// box, and each node's state while the node runs
/// (`geom_core::sym::MintScope::node`); the expression table, the
/// plain forms and the atom records are the drive's (`memo`,
/// `DriveConfig::memo`, `geom_core::sym::DriveMemo`), shared
/// across the workers and the same whichever leaf wrote them.
///
/// **The f64 witness pass is untouched.** A point residual is tight, so
/// the witness still catches a constructor that does not build what it
/// claims — which is exactly the failure the symbolic tier could
/// otherwise hide, since an expression that is identically zero on
/// paper says nothing about whether the code computed it.
// One parameter per named input the leaf replay needs: the document,
// the box, the witness build and its vector, the tier's dials, the
// drive's plain memo and the part resolver (`None` from [`drive`]).
// Nothing here is state to thread — every one is read by the leaf and
// none is written — so a bundle would be a struct that exists to
// satisfy a count.
#[allow(clippy::too_many_arguments)]
pub(crate) fn classify(
    doc: &Doc<ProfileProgram>,
    box_: &ParamBox,
    witness: &Evaluation<f64>,
    witness_vector: &VerdictVector,
    witness_key: VerdictVectorKey,
    symbolic: SymbolicDials,
    memo: &DriveMemos,
    resolver: Option<&Arc<dyn crate::part::PartResolver>>,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<(LeafVerdict, SymCounts, Rests), crate::Stopped> {
    struct Classify<'a> {
        doc: &'a Doc<ProfileProgram>,
        witness: &'a Evaluation<f64>,
        witness_vector: &'a VerdictVector,
        witness_key: VerdictVectorKey,
    }
    impl LeafRead for Classify<'_> {
        type Out = LeafVerdict;
        fn read<T: topo::AtRestPolicy + geom_core::Decide>(
            self,
            box_: &ParamBox,
            leaf: &Evaluation<T>,
            counts: SymCounts,
        ) -> LeafVerdict {
            classify_replay(
                self.doc,
                box_,
                leaf,
                self.witness,
                self.witness_vector,
                self.witness_key,
                counts,
            )
        }
    }
    replay(
        doc,
        &Arc::new(box_.clone()),
        symbolic,
        memo,
        &leaf_options(resolver, stop),
        stop,
        tol,
        Classify {
            doc,
            witness,
            witness_vector,
            witness_key,
        },
    )
}

/// What reads a leaf's replay. The drive replays at `Sym<Interval>`;
/// a reader is generic in the scalar because nothing it reads depends
/// on it ([`classify_replay`]).
pub(crate) trait LeafRead {
    /// What the reading answers.
    type Out;
    /// Reads the replay `leaf` of `box_` and the symbolic tier's
    /// `counts` for it.
    fn read<T: topo::AtRestPolicy + geom_core::Decide>(
        self,
        box_: &ParamBox,
        leaf: &Evaluation<T>,
        counts: SymCounts,
    ) -> Self::Out;
}

/// **A leaf's replay of `box_` under `opts`, at `Sym<Interval>` in a
/// session at `symbolic`'s dials** ([`classify`] says why), read by `read`,
/// with the symbolic tier's counts and what the leaf's receipt rests on.
#[allow(clippy::too_many_arguments)]
pub(crate) fn replay<R: LeafRead>(
    doc: &Doc<ProfileProgram>,
    box_: &Arc<ParamBox>,
    symbolic: SymbolicDials,
    memo: &DriveMemos,
    opts: &EvalOptions,
    stop: &crate::Stop,
    tol: Tol,
    read: R,
) -> Result<(R::Out, SymCounts, Rests), crate::Stopped> {
    let (leaf, counts) = sym::with_session_memo_retry(
        symbolic.budget(),
        symbolic.rules,
        symbolic.retry,
        &memo.table,
        || memo.replay(doc, memo.nodes.as_ref(), box_, opts, stop, tol),
    );
    let leaf = leaf?;
    let rests = rests(&memo.reads, box_, &leaf, counts);
    Ok((read.read(box_, &leaf, counts), counts, rests))
}

/// **The options every leaf of a drive runs at**: the drive's lane
/// ([`lane_opts`]) with the part resolver, the leaf's box bound where it
/// is replayed. The node store's seat is built from the same, so a leaf
/// is never refused its drive's store over an option ([`DriveMemos::new`]).
pub(crate) fn leaf_options(
    resolver: Option<&Arc<dyn crate::part::PartResolver>>,
    stop: &crate::Stop,
) -> EvalOptions {
    EvalOptions {
        resolver: resolver.cloned(),
        ..lane_opts(stop)
    }
}

/// **What a leaf's receipt rests on** ([`Total`]): every node result of
/// the leaf's own document that reached its keys, built or served, under
/// the key a drive holds it by (`eval::store::ReadSets::key`), with what
/// its record counts; each part run the leaf made, under the reference
/// it ran; and what the receipt holds beyond them, the records of nodes
/// that refused before their keys.
pub(crate) struct Rests {
    keyed: Vec<(crate::eval::store::StoreKey, SymCounts)>,
    parts: Vec<(crate::DocRef, SymCounts)>,
    beyond: SymCounts,
}

/// **The error `id` itself failed with**, where its standing is
/// [`NodeStanding::Failed`]: [`Evaluation::node_error`] answers a failed
/// node's own error.
fn own_failure<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> &crate::eval::NodeError {
    ev.node_error(id)
        .unwrap_or_else(|| unreachable!("a failed node answers its own error"))
}

fn rests<T: topo::AtRestPolicy + geom_core::Decide>(
    reads: &crate::eval::store::ReadSets,
    box_: &ParamBox,
    leaf: &Evaluation<T>,
    receipt: SymCounts,
) -> Rests {
    let mut out = Rests {
        keyed: Vec::new(),
        parts: Vec::new(),
        beyond: SymCounts::default(),
    };
    for id in &leaf.order {
        let (keys, record) = match leaf.stand(*id) {
            Ok(stand) => (Some((stand.content_key(), stand.naming_key())), stand.sym()),
            Err(NodeStanding::Failed { .. }) => {
                let e = own_failure(leaf, *id);
                (e.keys, &e.sym)
            }
            // A poisoned node never ran, so it decided nothing to read.
            Err(
                NodeStanding::Poisoned { .. }
                | NodeStanding::NotInDocument { .. }
                | NodeStanding::NotAsked { .. }
                | NodeStanding::Members { .. },
            ) => continue,
        };
        match keys {
            Some((content, naming)) => out
                .keyed
                .push((reads.key(*id, content, naming, box_), record.counts())),
            None => out.beyond.absorb(record.counts()),
        }
    }
    out.parts = leaf
        .parts_sym
        .iter()
        .map(|(doc_ref, record)| (*doc_ref, record.counts()))
        .collect();
    // A replay's receipt is its nodes' records and its parts' runs'
    // (`Evaluation::parts_sym`), nothing else: every decision is taken
    // in a node's scope or a part's. The total is read off those records
    // and never off the receipt, so this check runs in release: without
    // it, work outside every scope would drop out of the total unseen.
    let summed = {
        let mut sum = out.beyond;
        let keyed = out.keyed.iter().map(|(_, counts)| counts);
        for counts in keyed.chain(out.parts.iter().map(|(_, counts)| counts)) {
            sum.absorb(*counts);
        }
        SymCounts { frozen: 0, ..sum }
    };
    let receipt = SymCounts {
        frozen: 0,
        ..receipt
    };
    if summed != receipt {
        unreachable!(
            "a leaf's receipt {receipt:?} is not the sum of its nodes' and its parts' \
             records {summed:?}: a correct kernel takes every decision in a node's scope \
             or a part's run, so the records hold all of the receipt"
        );
    }
    out
}

/// **The drive's `decisions` total** (E6: "the drive's total counts
/// each distinct node result once"): each distinct node result's
/// record once, by the key the store holds it under; each part's run
/// once by the reference it ran, however many runs of it the leaves
/// made; and a node's refusal before its keys per leaf, there being no
/// key to count it by. All are read off what each leaf's results hold, built
/// or served, so the total is the same with the node store on or off
/// and under either schedule; a duplicate is not a second result.
/// `frozen` is the drive's set, written once at the end.
#[derive(Default)]
pub(crate) struct Total {
    distinct: BTreeMap<crate::eval::store::StoreKey, SymCounts>,
    parts: BTreeMap<crate::DocRef, SymCounts>,
    beyond: SymCounts,
}

impl Total {
    pub(crate) fn absorb(&mut self, rests: Rests) {
        for (key, counts) in rests.keyed {
            let held = self.distinct.entry(key).or_insert(counts);
            // One key, one record: the store serves by it, and a leaf
            // that built the node again built the same record.
            debug_assert_eq!(
                *held, counts,
                "two leaves hold one node result with two counts"
            );
        }
        for (doc_ref, counts) in rests.parts {
            let held = self.parts.entry(doc_ref).or_insert(counts);
            debug_assert_eq!(*held, counts, "two leaves ran one part with two counts");
        }
        self.beyond.absorb(rests.beyond);
    }

    pub(crate) fn total(&self) -> SymCounts {
        let mut total = self.beyond;
        for counts in self.distinct.values().chain(self.parts.values()) {
            total.absorb(*counts);
        }
        total
    }
}

/// The classification itself, over an already-replayed leaf — generic
/// in the scalar the leaf was evaluated at, because nothing this
/// function looks at depends on it: the drive classifies at
/// `Sym<Interval>`, and a unit row classifies an `f64` build.
fn classify_replay<T: topo::AtRestPolicy + geom_core::Decide>(
    doc: &Doc<ProfileProgram>,
    box_: &ParamBox,
    leaf: &Evaluation<T>,
    witness: &Evaluation<f64>,
    witness_vector: &VerdictVector,
    witness_key: VerdictVectorKey,
    decisions: SymCounts,
) -> LeafVerdict {
    // (i) Definiteness. An indeterminacy anywhere is the cue to
    // bisect — unless no smaller box could decide the enclosure that
    // could not be classified, as its classifier recorded, and the leaf
    // is a terminal sliver.
    //
    // A node that refused for a reason this driver cannot PROVE
    // definite is treated as indeterminate too, and that is the
    // conservative direction on purpose: it costs refinement and, at
    // the floor, a `Budget` refusal, where the opposite mistake would
    // be a `FlipCrossing` claim about a leaf whose predicates were
    // never decided. The two arms it does prove — the funnel's own
    // escalation and the profile lift's guided abort — are the two E6
    // names as the cue to bisect.
    //
    // HOW IT ASKS, AND IN WHAT ORDER. Two reads per node, and the
    // order is a rule: (1) the node's escalation log decides among the
    // box-DEPENDENT outcomes: every indeterminate outcome the FUNNEL
    // logged while the op ran is on it (a reading taken through
    // `k_stats::unlogged` or `check_unlogged` is not: its ledger row in
    // `docs/predicate-dimension-audit.md` argues why no reader here
    // wants it; one taken through `unlogged_but_escalations` is where
    // its reading refused, its verdicts alone held off) — on the value
    // if the op built anyway, on the error if it did not — so an escalation an op wrapped in its own error enum (a
    // sweep's `ExtrusionEscalated`, ~40 such variants across five
    // crates) is seen without matching on any of them — which is what
    // the log buys HERE, not a claim that those variants are redundant:
    // the log is a per-bracket side channel, empty for every caller of
    // those ops that opens no bracket, and this loop is one of the few
    // callers that does — and the FIRST
    // escalation in decision order speaks: a sliver, or the cue to
    // bisect (a later sliver behind a refinable escalation does not
    // argue — refinement may never reach it on the branch a definite
    // first decision takes — so that order is the conservative one);
    // (1b) a question the leaf left open with no escalation on the log
    // ([`open_question`]): the same cue to bisect, and at the floor the
    // same `Budget` refusal, whatever the witness's record holds there. A
    // reading that ran out may answer at another member, so two records
    // that leave one question open alike do not say that the members are
    // built alike;
    // (2) the error-enum arms, a CONSERVATIVE read for an escalation
    // that reaches the leaf in a node's error and not on its log. The
    // mints of these kinds are in `eval::wire`, inside the bracket
    // `eval_node` opens around the op, so read (1) answers first for
    // them; the arms are what keeps a mint outside a bracket from
    // falling to the arms below, which settle a turned node and bisect
    // any other.
    // ITERATION ORDER IS THE LEAF'S EVALUATION ORDER, AND THE SPLIT
    // DEPENDS ON IT: the FIRST node in that order that did not settle
    // decides the leaf as a sliver or a bisect, a definite structure
    // flip at any node never gets to argue against it, and that node is
    // the leaf's DECIDING node, whose reads are the only variables the
    // leaf may be split on ([`bisect`]). Every node before it settled
    // (definitely, on the witness's branch or on another), so its
    // inputs are definite over the leaf and a split of what it reads is
    // the only one that can change what it says. Deterministic (the
    // schedule's order, the same in both schedules).
    //
    // An outline only unfinished at the witness is not read: nothing in
    // the document reads it, so it decides no answer ([`certifies`]).
    let mut structure_flips = Vec::new();
    for &node in leaf.order.iter().filter(|&&id| !witness.unfinished(id)) {
        let (escalations, failure) = match leaf.stand(node) {
            Ok(stand) => (stand.escalations(), None),
            Err(NodeStanding::Failed { .. }) => {
                let e = own_failure(leaf, node);
                (&e.escalations, Some(e))
            }
            // A poisoned node never ran, so it decided nothing to read.
            Err(
                NodeStanding::Poisoned { .. }
                | NodeStanding::NotInDocument { .. }
                | NodeStanding::NotAsked { .. }
                | NodeStanding::Members { .. },
            ) => continue,
        };
        // (1) The escalation log.
        if let Some(undecided) = log_read(escalations) {
            return undecided.at(node);
        }
        // (1b) A question left open over the leaf that the node built past.
        // One that failed certifies nothing already, and read (2) says why it
        // failed. A node that no axis moves is one build at every member, and
        // has no other for the question to be answered at. Past a decision
        // that turned it is not read: the node is on another branch, and the
        // turn is named below.
        if failure.is_none()
            && certifies(doc, witness, node)
            && open_question(leaf, node).is_some()
            && moves(doc, |var| spans(box_, var), node)
            && !(compare_at(witness, leaf, node).records)
                .as_ref()
                .is_some_and(Comparison::turned)
        {
            return Undecided::Refinable.at(node);
        }
        // (2) The error-enum arms.
        let Some(err) = failure else {
            continue;
        };
        match &err.kind {
            NodeErrorKind::Escalated { source, .. }
            | NodeErrorKind::MeasureEscalated { source, .. }
            | NodeErrorKind::PlacementAxisEscalated { source, .. }
            | NodeErrorKind::PoseDirectionEscalated { source, .. } => {
                return indeterminate(source).at(node);
            }
            NodeErrorKind::ProfileLaneReplay {
                structure: Some(refusal),
                ..
            } => match &refusal.kind {
                profile::StructureRefusalKind::Indeterminate { source, .. } => {
                    return indeterminate(source).at(node);
                }
                profile::StructureRefusalKind::Flipped { .. } => {
                    structure_flips.push(StructureFlip {
                        node,
                        refusal: Box::new(refusal.clone()),
                    });
                }
            },
            // A failure on a decision the leaf answered otherwise is
            // settled, on another branch: the turn is named below. Only
            // at a node the certifying vector holds: a report node's
            // failure is never the reason a leaf refuses, so settling it
            // would let the leaf certify past it.
            _ if certifies(doc, witness, node)
                && compare_at(witness, leaf, node)
                    .records
                    .as_ref()
                    .is_some_and(Comparison::turned) => {}
            _ => {
                return LeafVerdict::Bisect(Deciding {
                    node,
                    unsettled: Unsettled::Failed {
                        class: err.kind.class(),
                        cause: err.kind_spoken(doc, leaf),
                    },
                });
            }
        }
    }

    // (ii) The comparison. EXACT, on the CERTIFYING verdict vector —
    // never a width, and never a report node
    // ([`certifying_vector`]).
    let vector = certifying_rows_of(doc, leaf, witness);
    if structure_flips.is_empty() && vector == *witness_vector {
        return LeafVerdict::Certified(CertifiedLeaf {
            box_: box_.clone(),
            verdict_vector_key: witness_key,
            decisions,
            results: LeafResults {
                node_keys: leaf
                    .order
                    .iter()
                    .filter_map(|&id| leaf.stand(id).ok().map(|s| (id, s.content_key())))
                    .collect(),
            },
        });
    }
    // (iii) What the difference is. Report nodes are left out, as the
    // comparison above leaves them out: an assertion's verdict cannot be
    // why this leaf refused.
    LeafVerdict::Refused(difference(
        leaf,
        witness,
        &vector,
        witness_vector,
        structure_flips,
    ))
}

/// **What a leaf whose record differs from the witness's is**: a
/// [`RefusalReason::FlipCrossing`] naming every decision that turned,
/// or, where none did, [`RefusalReason::Parted`] at the first node
/// whose record differs.
fn difference<T: topo::AtRestPolicy + geom_core::Decide>(
    leaf: &Evaluation<T>,
    witness: &Evaluation<f64>,
    vector: &VerdictVector,
    witness_vector: &VerdictVector,
    structure: Vec<StructureFlip>,
) -> RefusalReason {
    let mut turns = Vec::new();
    let mut standings = BTreeMap::new();
    let mut parted = None;
    for node in witness_vector.differing(vector) {
        let compared = compare_at(witness, leaf, node);
        let (a, b) = compared.standings;
        if a != b {
            standings.insert(node, (a, b));
        }
        if compared.records.as_ref().is_some_and(Comparison::turned) {
            turns.extend(turns_at(node, &compared));
        } else {
            parted.get_or_insert((node, compared));
        }
    }
    turns.extend(structure.into_iter().map(Turn::Structure));
    turns.sort_by_key(|t| leaf.order.iter().position(|&n| n == t.node()));
    let mut turns = turns.into_iter();
    if let Some(first) = turns.next() {
        return RefusalReason::FlipCrossing {
            flipped: Box::new(FlipEvidence::new(first, turns.collect(), standings)),
        };
    }
    let Some((node, compared)) = parted else {
        unreachable!(
            "a leaf whose record equals the witness's and that turned no structure decision \
             certifies before it is read as a difference"
        )
    };
    // Both runs built a node that gets here (`classify_replay`'s failure
    // arm and `does_not_build`), and records that differ part in one walk
    // or hold a moved check (`compare`): anything else is a kernel defect.
    let Some(at) = compared.records.as_ref().and_then(Comparison::parted) else {
        unreachable!(
            "a parted node is built by both runs and its records part: {node:?} \
             stands {:?} with records {:?}",
            compared.standings, compared.records
        )
    };
    RefusalReason::Parted { node, at }
}

/// **The decisions that turned at `node`** ([`FlipEvidence`] says what
/// is read), from its comparison ([`crate::resolve::compare_at`]): the branch's
/// turned choice, then the checks' turn ([`crate::resolve::compare`] says
/// when the checks' difference is one), whichever turned.
fn turns_at(node: RecipeNodeId, compared: &NodeComparison) -> Vec<Turn> {
    let Some(records) = compared.records else {
        return Vec::new();
    };
    [
        (Role::Choice, records.branch),
        (Role::Check, records.checks),
    ]
    .into_iter()
    .filter_map(|(role, turn)| match turn {
        FirstTurn::Turned(flip) => Some(Turn::Verdict { node, role, flip }),
        FirstTurn::Stood(turn) if turn.answered() => Some(Turn::Pair { node, role, turn }),
        FirstTurn::Agree | FirstTurn::Stood(_) | FirstTurn::Parted(_) => None,
    })
    .collect()
}

/// What one escalation makes of the node that holds it.
#[derive(Debug, PartialEq, Eq)]
enum Undecided {
    /// No smaller box could decide its enclosure: a terminal sliver,
    /// naming the predicate.
    Sliver(geom_core::Predicate),
    /// The cue to bisect.
    Refinable,
}

impl Undecided {
    /// The leaf's verdict when `node` is the one that holds it.
    fn at(self, node: RecipeNodeId) -> LeafVerdict {
        match self {
            Self::Sliver(predicate) => {
                LeafVerdict::Refused(RefusalReason::SliverTerminal { predicate })
            }
            Self::Refinable => LeafVerdict::Bisect(Deciding {
                node,
                unsettled: Unsettled::Undecided,
            }),
        }
    }
}

/// **A question a node's record leaves open** ([`open_question`]).
#[derive(Clone, Copy, Debug)]
enum OpenQuestion {
    /// A search's candidate that no reading decided, on no escalation
    /// ([`CandidateRead::Unread`]).
    Unread(geom_core::k_stats::Site),
    /// A question of the reader door that ended without an answer on no
    /// margin ([`geom_core::k_stats::unanswered`]).
    Unanswered,
    /// A search's candidate left on an escalation
    /// ([`CandidateRead::Undecided`]).
    Undecided,
}

impl OpenQuestion {
    /// What refuses a drive whose witness leaves it open, before any leaf:
    /// what no reading answers there. `None` for one in band: the witness is
    /// one member, and its band is not every leaf's, so each leaf reads it for
    /// itself.
    fn ends_the_drive(self) -> Option<crate::Sentence> {
        match self {
            Self::Unread(site) => Some(crate::sentence!(
                "its search for ",
                site.words,
                " left one that the kernel has no reading for. Recourse: move what meets there \
                 clear of each other, or leave the two out of one operation"
            )),
            Self::Unanswered => Some(crate::sentence!(
                "a reading that it rests on stopped at a limit, with no answer and no margin to \
                 say how near it came. Recourse: move what meets there clear of each other, or \
                 leave the two out of one operation"
            )),
            Self::Undecided => None,
        }
    }
}

/// **The first question `node`'s record leaves open**, in the order of
/// [`OpenQuestion`]: the one rule for the witness ([`does_not_build`]) and for
/// a leaf ([`classify_replay`], read (1b)). E6 certifies over none: each
/// question is to be answered definitely, and as the witness answered it. A
/// candidate in band is one though its escalation is on the log for read (1),
/// since an escalation may be superseded and leave the candidate's name.
fn open_question<T: topo::AtRestPolicy + geom_core::Decide>(
    run: &Evaluation<T>,
    node: RecipeNodeId,
) -> Option<OpenQuestion> {
    let path = crate::resolve::record_in(run, node)?;
    let left = |read| {
        let mut marks = path.marks.iter();
        marks.find(|m| m.candidate().is_some_and(|(r, _)| r == read))
    };
    let unanswered = geom_core::k_stats::DoorRead::Unanswered.erased();
    if let Some(mark) = left(CandidateRead::Unread) {
        Some(OpenQuestion::Unread(mark.site))
    } else if path.verdicts.iter().any(|v| v.predicate == unanswered) {
        Some(OpenQuestion::Unanswered)
    } else {
        left(CandidateRead::Undecided).map(|_| OpenQuestion::Undecided)
    }
}

/// **Whether an axis that `varies` moves `node`**: it reads one, or an
/// operation it reads does ([`Doc::free_reads`]). A node that none moves takes
/// nothing from the box, so its build is one build at every member, and a
/// question that build leaves open is left by the build that each member is. A
/// part's build is the same statement: it runs at its own document's values,
/// whatever the box, so what its record leaves open is not asked for at all.
fn moves(doc: &Doc<ProfileProgram>, varies: impl Fn(VarId) -> bool, node: RecipeNodeId) -> bool {
    (doc.free_reads().get(&node)).is_none_or(|reads| reads.iter().any(|&var| varies(var)))
}

/// Whether `var` is an axis of `box_` that is not fixed.
fn spans(box_: &ParamBox, var: VarId) -> bool {
    matches!(
        box_.get(var),
        Some(crate::analysis::BoxAxis::Varying { .. })
    )
}

/// Read (1) of [`classify_replay`]: what a node's escalation log makes
/// of the node — its FIRST escalation speaks — or `None` for an empty
/// log, which leaves the node to read (2).
fn log_read(escalations: &[geom_core::k_stats::Escalation]) -> Option<Undecided> {
    escalations
        .first()
        .map(|first| indeterminate(&first.source))
}

/// What one escalation makes of its node: a terminal sliver when no
/// smaller box could decide it ([`topo::clearance::sliver`]), otherwise the
/// cue to bisect. One spelling for the three reads of `classify_replay`.
fn indeterminate(source: &geom_core::Indeterminate) -> Undecided {
    topo::clearance::sliver(source).map_or(Undecided::Refinable, Undecided::Sliver)
}

/// Why a box was not split.
pub(crate) enum Unsplit {
    /// The deciding node reads no variable of the box.
    Unread,
    /// No variable it reads has a midpoint on the `f64` grid.
    Grid,
    /// Every variable it reads that the grid can still split is at the
    /// depth bound, or the split would not fit the leaf budget.
    Budget(BudgetKind),
}

impl Unsplit {
    /// **What a leaf unsettled at `deciding` is refused as**, when it
    /// is not split for this reason: the one spelling the drive and the
    /// range search ([`crate::range`]) both refuse by.
    pub(crate) fn refusal(self, deciding: Deciding) -> RefusalReason {
        match self {
            Self::Unread => RefusalReason::ReadsNoVariable(deciding),
            Self::Grid => RefusalReason::Resolution(deciding),
            Self::Budget(kind) => RefusalReason::Budget {
                kind,
                stopped_on: Some(deciding),
            },
        }
    }
}

/// The D9 split: of the variables in `reads` (the deciding node's,
/// [`Doc::free_reads`]) with depth left and room on the `f64` grid, the one
/// of greatest relative width, ties to the earliest-declared variable,
/// bisected at its midpoint. A variable outside `reads` is never split:
/// both halves would replay the deciding node on the inputs it had.
///
/// # Errors
///
/// [`Unsplit::Unread`] when the box varies in nothing the node reads;
/// [`Unsplit::Grid`] when the grid can split no variable it reads; else
/// the per-axis depth bound.
fn bisect(
    b: &Box_,
    root: &ParamBox,
    reads: &BTreeSet<VarId>,
    max_depth: u32,
) -> Result<(Box_, Box_), Unsplit> {
    let depth = |var: VarId| b.depths.get(&var).copied().unwrap_or(0);
    // Each variable the node reads, with its halves where the grid has
    // room for them.
    let mut halves: BTreeMap<VarId, Option<(ParamBox, ParamBox)>> = b
        .box_
        .varying()
        .filter(|(var, _, _)| reads.contains(var))
        .map(|(var, _, _)| (var, b.box_.split(var)))
        .collect();
    if halves.is_empty() {
        return Err(Unsplit::Unread);
    }
    let open = |var: VarId| depth(var) < max_depth && halves.get(&var).is_some_and(Option::is_some);
    let Some((axis, (lo, hi))) = b
        .box_
        .split_axis(root, open)
        .and_then(|axis| Some((axis, halves.remove(&axis)??)))
    else {
        let at_depth = halves.values().any(Option::is_some);
        return Err(if at_depth {
            Unsplit::Budget(BudgetKind::Depth { max_depth })
        } else {
            Unsplit::Grid
        });
    };
    let mut depths = b.depths.clone();
    depths.insert(axis, depth(axis) + 1);
    Ok((
        Box_ {
            box_: lo,
            depths: depths.clone(),
        },
        Box_ { box_: hi, depths },
    ))
}

/// The E2 accounting over a finished leaf set.
fn account(
    analyzed: &AnalyzedBox,
    root: &ParamBox,
    certified: &[CertifiedLeaf],
    refused: &[RefusedLeaf],
) -> MeasureAccounting {
    let mut cert = Ok(0.0);
    for leaf in certified {
        add_mass(&mut cert, leaf.box_.mass(analyzed));
    }
    let mut by_reason: BTreeMap<ReasonClass, Result<f64, MeasureUnavailable>> = BTreeMap::new();
    for leaf in refused {
        let entry = by_reason.entry(leaf.reason.class()).or_insert(Ok(0.0));
        add_mass(entry, leaf.box_.mass(analyzed));
    }
    MeasureAccounting {
        certified: cert,
        refused: by_reason,
        unanalyzed: tail(analyzed),
        containment: contained(root, certified, refused),
    }
}

/// Folds one leaf's mass into a column, keeping the FIRST refusal: a
/// column that cannot be priced names the parameter that stopped it,
/// and a later priceable leaf does not un-refuse it.
///
/// **ONE parameter, not all of them**, where E2 says a report over a
/// band refuses "naming the Band params". The narrowing is in the
/// carried type, not here: [`MeasureUnavailable`] is a single-parameter
/// refusal, and widening it to a set is a change to the analysis lane's
/// vocabulary that M10-1 owns. What a consumer loses is a list; what it
/// keeps is a true statement and a name to act on — and every band
/// parameter is visible without this door at all, by walking
/// [`crate::analysis::AnalyzedBox::params`] for
/// [`crate::Distribution::Band`]. Recorded as a deviation on the unit
/// rather than papered over with a first-of-several presented as the
/// whole set.
fn add_mass(column: &mut Result<f64, MeasureUnavailable>, m: Result<f64, MeasureUnavailable>) {
    if let Ok(acc) = column {
        match m {
            Ok(v) => *acc += v,
            Err(e) => *column = Err(e),
        }
    }
}

/// The mass OUTSIDE the analyzed box under the product measure —
/// UNCONDITIONAL, like every other column ([`MeasureAccounting::total`]
/// states why that matters). The leaves inside the box sum to
/// `∏(1 - tᵢ)` and this is exactly its complement, so the two ADD to 1.
///
/// `1 - ∏(1 - tᵢ)` folded as `out ← out + t - out·t`, which never forms
/// `1 - x` for a small `x` — the same discipline the per-axis tail
/// door is written to (a ±9σ box's `~2e-19` of excluded mass survives
/// the fold instead of rounding to a bit-exact zero).
fn tail(analyzed: &AnalyzedBox) -> Result<f64, MeasureUnavailable> {
    let mut out = 0.0;
    for (name, _) in analyzed.in_order() {
        let t = match analyzed.axis_tail_mass(name) {
            Some(r) => r?,
            None => 0.0,
        };
        out = out + t - out * t;
    }
    Ok(out)
}

/// E2's chamber containment: every leaf touching the analyzed box's
/// boundary is `FlipCrossing`-refused, each naming a decision that
/// turned and that both runs answered ([`FlipEvidence::both_answered`]). A
/// `Parted` boundary leaf is no such proof, and neither is one whose
/// evidence is what the witness read in band.
///
/// A free predicate on the leaf set — no extra evaluation, no extra
/// geometry. False when no leaf touches the boundary at all, because
/// containment is a claim ABOUT the boundary and a leaf set that never
/// reached it has not made one.
fn contained(root: &ParamBox, certified: &[CertifiedLeaf], refused: &[RefusedLeaf]) -> bool {
    if certified.iter().any(|l| l.box_.touches_boundary_of(root)) {
        return false;
    }
    let mut saw = false;
    for leaf in refused {
        if leaf.box_.touches_boundary_of(root) {
            saw = true;
            match &leaf.reason {
                RefusalReason::FlipCrossing { flipped } if flipped.both_answered() => {}
                _ => return false,
            }
        }
    }
    saw
}

/// One certified leaf's midpoint, replayed at the K-telemetry
/// recording scalar so its margins land in whatever sink the caller
/// installed (`k_stats::start_recording`). The existing funnel, the
/// existing scalar, the existing sink — the driver only decides WHICH
/// parameter points get sampled.
#[cfg(feature = "probe")]
fn probe_midpoint(
    doc: &Doc<ProfileProgram>,
    box_: &ParamBox,
    symbolic: SymbolicDials,
    stop: &crate::Stop,
    tol: Tol,
) {
    // THE SAME MIDPOINT THE SPLIT RULE USES, through the same door
    // (`BoxAxis::midpoint`). Spelling the midpoint here as well
    // would let a change to the split rule silently detach the K
    // population from the leaves it is supposed to describe: these are
    // the points the driver certified AROUND, and "around" is defined
    // by where it split.
    let mid: BTreeMap<VarId, BoxAxis> = box_
        .axes()
        .iter()
        .map(|(&n, a)| {
            let m = a.midpoint();
            (n, BoxAxis::Varying { lo: m, hi: m })
        })
        .collect();
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes_in(mid, box_.order()))),
        ..lane_opts(stop)
    };
    // The replay runs at the SAME TIER the drive did (E12): the
    // recording scalar is `Sym<Probe>`, so a margin that is an identity
    // lands in the funnel as `SampleOutcome::Symbolic` and the hosted K
    // row reports the symbolic/numeric split of the driver's own
    // population. Running it at bare `Probe` would report a population
    // the driver did not produce.
    let _ = geom_core::sym::with_session_retry(
        symbolic.budget(),
        symbolic.rules,
        symbolic.retry,
        || {
            let ran: Result<Evaluation<Sym<geom_core::Probe>>, _> =
                evaluate(doc, None, &stop.cancel, &opts, tol);
            ran
        },
    );
}

/// A box's goldening rendering: `id=[lo_bits,hi_bits]` per axis, in
/// declaration order, every bit of the id and floats as exact bits.
pub(crate) fn render_box(b: &ParamBox) -> String {
    use core::fmt::Write as _;
    let mut s = String::new();
    for (name, axis) in b.order().iter().filter_map(|n| Some((n, b.get(*n)?))) {
        let (lo, hi) = axis.span();
        let _ = write!(
            s,
            "{}=[{:016x},{:016x}] ",
            name.full(),
            lo.to_bits(),
            hi.to_bits()
        );
    }
    s.pop();
    s
}

/// A refusal's goldening rendering: the class, and the evidence that
/// names it.
fn render_reason(r: &RefusalReason) -> String {
    use core::fmt::Write as _;
    match r {
        RefusalReason::SliverTerminal { predicate } => format!("sliver_terminal {predicate}"),
        RefusalReason::FlipCrossing { flipped } => {
            let mut s = String::from("flip_crossing");
            // Deterministic by construction: the turns in evaluation
            // order, the standings a `BTreeMap` by node id.
            for (node, (from, to)) in flipped.standings() {
                let _ = write!(s, " {}:status:{from:?}->{to:?}", node.full());
            }
            let part = |role: &Role| match role {
                Role::Choice => "",
                Role::Check => "(check)",
            };
            for turn in flipped.turns() {
                let _ = match turn {
                    Turn::Verdict { node, role, flip } => write!(
                        s,
                        " {}:{}{}:{:?}->{:?}",
                        node.full(),
                        flip.predicate,
                        part(role),
                        flip.from,
                        flip.to
                    ),
                    Turn::Pair { node, role, turn } => write!(
                        s,
                        " {}:{}[{},{}]{}:{:?}->{:?}",
                        node.full(),
                        turn.site.name,
                        turn.pair[0],
                        turn.pair[1],
                        part(role),
                        turn.from,
                        turn.to
                    ),
                    Turn::Structure(f) => {
                        write!(s, " {}:structure:{:?}", f.node.full(), f.refusal.decision)
                    }
                };
            }
            s
        }
        RefusalReason::Parted { node, at } => {
            let how = |p: &Parting| match p {
                Parting::Mark { site, .. } => format!("mark:{}", site.name),
                Parting::Step { .. } => "step".to_owned(),
                Parting::Ended { .. } => "ended".to_owned(),
            };
            let (walk, how) = match at {
                PartedAt::Choices(p) => ("choices", how(p)),
                PartedAt::Checks(p) => ("checks", how(p)),
                PartedAt::Moved { .. } => ("checks", "moved".to_owned()),
            };
            format!("parted {} {walk} {how} step={}", node.full(), at.step())
        }
        RefusalReason::Bifurcation(_) => "bifurcation".to_owned(),
        RefusalReason::Infeasible => "infeasible".to_owned(),
        RefusalReason::Budget { kind, stopped_on } => {
            let kind = match kind {
                BudgetKind::Depth { max_depth } => format!("depth={max_depth}"),
                BudgetKind::Leaves { max_leaves } => format!("leaves={max_leaves}"),
            };
            match stopped_on {
                Some(deciding) => format!("budget {kind} {}", render_deciding(deciding)),
                None => format!("budget {kind}"),
            }
        }
        RefusalReason::Resolution(deciding) => {
            format!("resolution {}", render_deciding(deciding))
        }
        RefusalReason::ReadsNoVariable(deciding) => {
            format!("reads_no_variable {}", render_deciding(deciding))
        }
    }
}

/// A deciding node and how it left its leaf unsettled, as the goldening
/// form spells them.
fn render_deciding(deciding: &Deciding) -> String {
    let node = deciding.node.full();
    match &deciding.unsettled {
        Unsettled::Undecided => format!("{node} undecided"),
        Unsettled::Failed { class, .. } => format!("{node} failed:{class:?}"),
    }
}

/// A mass column's goldening rendering: exact bits, or the refusal.
fn render_mass(m: &Result<f64, MeasureUnavailable>) -> String {
    match m {
        Ok(v) => format!("{:016x}", v.to_bits()),
        Err(MeasureUnavailable::BandHasNoMeasure { param }) => {
            format!("refused band:{}", param.id().full())
        }
    }
}

/// **The recorded requirement's verdict over one certified leaf** —
/// the number E10 says a CI row gates on, through a door rather than
/// through a hand-assembled evaluation.
///
/// A consumer with a `ParamBoxVerdict` in hand has the leaves; what it
/// did not have until M10-6's review was any way to ask what the
/// assertion says over one, short of rebuilding `EvalOptions`, picking
/// the interval scalar and matching on `ValuePayload` — three steps in
/// which the easy mistake is to skip the node entirely and compare
/// `worst_case.lo` against the bound by hand. That comparison is an
/// `f64` `<` over quantities that may differ by less than the run's own
/// coincidence threshold, and it manufactures exactly the certainty the
/// band exists to deny. The tour's tolerance cell made it; this door is
/// what it should have called.
///
/// A clearance assertion ([`crate::Claim::Clearance`]) is answered the
/// same way, per leaf: its verdict is the sweep's at its bounds over
/// the leaf's box, each pair verified at the box's midpoint
/// ([`AssertionVerdict::Clearance`](crate::AssertionVerdict::Clearance)).
///
/// `Ok(None)` when `assertion` is not an `Assertion` node, or the
/// evaluation over `box_` did not produce a verdict for it.
///
/// # Errors
///
/// [`crate::Stopped`] when `stop` stopped the replay: its token was
/// canceled, or the run ran out of its member budget.
///
/// The scalar is the interval one, not a choice: a verdict over a BOX
/// is only meaningful from an enclosure, and the point scalars cannot
/// produce one.
pub fn assertion_at(
    doc: &Doc<ProfileProgram>,
    assertion: RecipeNodeId,
    box_: &ParamBox,
    symbolic: SymbolicDials,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<Option<crate::measure::AssertionVerdict<geom_core::Interval>>, crate::Stopped> {
    if !matches!(doc.node(assertion), Some(Node::Assertion(_))) {
        return Ok(None);
    }
    // The SAME LANE the leaf was certified on ([`ParamBoxVerdict::symbolic`]).
    let readback = crate::eval::replay_leaf(
        doc,
        &EvalOptions {
            param_box: Some(Arc::new(box_.clone())),
            ..lane_opts(stop)
        },
        symbolic.lane(),
        &stop.cancel,
        crate::eval::LeafRequest {
            assertion: Some(assertion),
            ..crate::eval::LeafRequest::default()
        },
        tol,
    )?;
    Ok(readback.assertion)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfaceKey, SurfacePair};
    use geom_core::k_stats::{Bracket, Escalation};
    use geom_core::{Band, Point3, Real, Vec3};

    use super::*;
    use crate::eval::NodeValue;
    use geom_core::k_stats::Mark;

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's linear band")
    }

    /// A tangency certificate of the line `(x, 0, z)`, `z ∈ [0, 1]`,
    /// between a cylinder of radius `r` about z (as `s1`) and a plane
    /// through the line tilted by `tilt` — at `Interval`, the driver's
    /// lane — and the escalation log a node bracket would have kept.
    /// Re-spells `certify_line_at_interval` and `cylinder_of` in
    /// `geom-brep/tests/m5_pr9_tangent.rs`, whose rows pin these logs.
    fn tangent_log(r: Option<f64>, x: f64, tilt: f64) -> Vec<Escalation> {
        let lift = Interval::from_f64;
        let s1 = r.map_or(
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(x, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                ),
            },
            |radius| Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            },
        );
        let (sin, cos) = tilt.sin_cos();
        let s2 = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(cos, sin, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        };
        let mut arena: slotmap::SlotMap<SurfaceKey, Surface<Interval>> =
            slotmap::SlotMap::with_key();
        let k1 = arena.insert(s1.fixture_at(geom_core::lift::Stated(&lift)));
        let k2 = arena.insert(s2.fixture_at(geom_core::lift::Stated(&lift)));
        let carrier = Curve3::line(
            Point3::new(x, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        )
        .fixture_at(geom_core::lift::Stated(&lift));
        let (t0, t1) = (lift(0.0), lift(1.0));
        let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::TangentIntersection {
                pair: SurfacePair::new(k1, k2),
                witness: carrier.eval(lift(0.5)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        let bracket = Bracket::open();
        let refused = EdgeCurve::certify(
            spec,
            p0,
            p1,
            |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(lift(1.0))),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .is_err();
        assert!(refused, "the configuration is not a tangency");
        bracket.finish().escalations
    }

    /// The sliver radius: its sagitta `R/2` over its own arm is `0.8·Kε`,
    /// wholly in the band. The same constant as `sliver_radius` in
    /// `geom-brep/tests/m5_pr9_tangent.rs`.
    fn sliver_radius() -> f64 {
        1.6 * band().escalate()
    }

    /// **A refusal the certificate renamed to `TangentParallel` reads as
    /// the definite refusal it is, not as an osculating sliver.** The
    /// second-order enclosure is wholly in band and the parallelism
    /// defect at the folded arm is definite (`sin θ = 0.9`): the log is
    /// empty, so read (1) passes the node to read (2), which reads the
    /// error the same way whatever order the certificate's readings took.
    #[test]
    fn a_renamed_tangent_refusal_is_not_a_second_order_sliver() {
        let r = sliver_radius();
        let log = tangent_log(Some(r), r, 0.9f64.asin());
        assert!(
            log_read(&log).is_none(),
            "the log named a cause the error does not: {log:?}"
        );
    }

    /// **A definite second-order refusal is not a parallelism sliver.**
    /// Two planes through one line refuse `NotSecondOrderSeparated`
    /// definitely; the naming reading's in-band defect at the extent
    /// only names, so it is not on the log.
    #[test]
    fn a_definite_second_order_refusal_is_not_a_parallelism_sliver() {
        let b = band();
        let in_band = (b.zero() * b.escalate()).sqrt().asin();
        let log = tangent_log(None, 1.0, in_band);
        assert!(
            log_read(&log).is_none(),
            "the naming reading's escalation spoke for the node: {log:?}"
        );
    }

    /// The control: where the in-band second-order reading IS the
    /// refusal (`sin θ = 0.3`, a defect in band too), the same cylinder
    /// is a terminal sliver named by `geom_brep::WedgeRead::SecondOrder`.
    #[test]
    fn an_in_band_second_order_refusal_is_a_second_order_sliver() {
        let r = sliver_radius();
        let log = tangent_log(Some(r), r, 0.3f64.asin());
        assert!(
            matches!(
                log_read(&log),
                Some(Undecided::Sliver(name))
                    if name == geom_brep::WedgeRead::SecondOrder.erased()
            ),
            "the in-band second-order refusal is a sliver: {log:?}"
        );
    }

    /// The slab's witness build at `f64` with its extrude failed for an
    /// empty operand naming its profile: a failure whose cause names
    /// another node.
    fn slab_failing_naming_its_profile() -> (
        crate::test_support::MeasuredSlab,
        AnalyzedBox,
        Evaluation<f64>,
    ) {
        let slab = crate::test_support::measured_slab("drive-cause-mentions", 1.0, Tol::witness());
        let analyzed =
            crate::analysis::analyzed_box(&slab.doc, &crate::analysis::AnalysisPolicy::default());
        let opts = witness_options(&analyzed, &crate::Stop::default());
        let mut built: Evaluation<f64> = crate::test_support::evaluate(
            &slab.doc,
            None,
            &crate::CancelToken::new(),
            &opts,
            Tol::witness(),
        );
        built.plant_failure(crate::eval::NodeError {
            node: slab.block,
            kind: NodeErrorKind::EmptyOperand {
                input: slab.profile,
            },
            escalations: Arc::new(Vec::new()),
            verdicts: std::sync::Arc::default(),
            marks: std::sync::Arc::default(),
            sym: std::sync::Arc::default(),
            keys: None,
        });
        (slab, analyzed, built)
    }

    /// Whether `said` mentions `node` in the document `doc`.
    fn mentions(said: &crate::Sentence, node: RecipeNodeId, doc: crate::DocumentId) -> bool {
        said.mentions()
            .any(|m| m.node().map(SpokenNode::id) == Some(node) && m.document() == Some(doc))
    }

    /// **A witness that does not build keeps the nodes its cause names
    /// as mentions**: the extrude's empty operand names the profile, and
    /// the cause, and the refusal said from the document, mention it in
    /// the driven document. The Monte-Carlo nominal refuses on the same
    /// first failure ([`first_unusable`]).
    #[test]
    fn a_witness_refusals_cause_mentions_the_node_it_names() {
        let (slab, _, built) = slab_failing_naming_its_profile();
        let id = slab.doc.id();
        let refusal =
            does_not_build(&slab.doc, |_| true, &built).expect("the failed extrude refuses");
        let DriveRefusal::WitnessDoesNotBuild { node, cause } = &refusal else {
            panic!("the failed extrude refuses the witness");
        };
        assert_eq!(node.id(), slab.block, "the first node that did not build");
        assert!(
            mentions(cause, slab.profile, id),
            "the cause mentions the profile in the document: {cause:?}"
        );
        let said = crate::Said(&refusal, crate::Speaker::of(&slab.doc)).sentence();
        assert!(
            mentions(&said, slab.profile, id) && mentions(&said, slab.block, id),
            "the refusal keeps the cause's mention beside its node's: {said:?}"
        );
        assert_eq!(
            first_unusable(&slab.doc, &built).map(|(node, cause)| (node.id(), cause)),
            Some((slab.block, cause.clone())),
            "the Monte-Carlo nominal's refusal reads the same"
        );
    }

    /// **A leaf whose deciding node fails keeps the nodes its cause
    /// names as mentions**: [`Unsettled::Failed`]'s cause mentions the
    /// profile the extrude's empty operand names, in the document.
    #[test]
    fn a_failed_leafs_cause_mentions_the_node_it_names() {
        let (slab, analyzed, leaf) = slab_failing_naming_its_profile();
        let id = slab.doc.id();
        let witness = witness_build(
            &slab.doc,
            &analyzed,
            None,
            &crate::Stop::default(),
            Tol::witness(),
        )
        .expect("the slab builds");
        let vector = certifying_rows(&slab.doc, &witness);
        let verdict = classify_replay(
            &slab.doc,
            &ParamBox::of(&analyzed),
            &leaf,
            &witness,
            &vector,
            vector.key(),
            SymCounts::default(),
        );
        let LeafVerdict::Bisect(Deciding {
            node: deciding,
            unsettled: Unsettled::Failed { cause, .. },
        }) = &verdict
        else {
            panic!("the failed extrude does not settle the leaf");
        };
        assert_eq!(*deciding, slab.block);
        assert!(
            mentions(cause, slab.profile, id),
            "the leaf's cause mentions the profile in the document: {cause:?}"
        );
    }

    /// The slab's witness, and a second `f64` build of it to plant a
    /// leaf's record in: [`classify_replay`] reads two evaluations, at
    /// whichever scalars they were taken, so a leaf is any evaluation of
    /// the document.
    fn slab_and_a_leaf() -> (
        crate::test_support::MeasuredSlab,
        AnalyzedBox,
        Evaluation<f64>,
        Evaluation<f64>,
    ) {
        let slab = crate::test_support::measured_slab("drive-planted", 1.0, Tol::witness());
        let analyzed =
            crate::analysis::analyzed_box(&slab.doc, &crate::analysis::AnalysisPolicy::default());
        let stop = crate::Stop::default();
        let witness =
            witness_build(&slab.doc, &analyzed, None, &stop, Tol::witness()).expect("it builds");
        let leaf =
            witness_build(&slab.doc, &analyzed, None, &stop, Tol::witness()).expect("it builds");
        (slab, analyzed, witness, leaf)
    }

    /// The block's record in `ev`, to plant in.
    fn block_record(ev: &mut Evaluation<f64>, block: RecipeNodeId) -> &mut NodeValue<f64> {
        let standing = ev.usable(block).err();
        ev.value_mut(block)
            .unwrap_or_else(|| panic!("the block builds: {standing:?}"))
    }

    /// The premise the rows of a check that changed sides of a choice
    /// stand on: between the block's first check `c` and the choice `d`
    /// after it, every decision is a check of `c`'s predicate and sign,
    /// and no candidate handed to a check stands among them. Then, with
    /// `c` moved past `d` and turned, the checks' first difference is
    /// that predicate answered with two signs, a turn but for the rule
    /// that it must be where the whole records first differ. Were a check
    /// of another predicate between them, the checks would part on two
    /// predicates whatever the rule, and the rows would read nothing.
    fn same_checks_between(record: &NodeValue<f64>, c: usize, d: usize) {
        let (k, between) = (record.verdicts[c], &record.verdicts[c + 1..d]);
        assert!(
            between
                .iter()
                .all(|v| v.role == Role::Check && (v.predicate, v.sign) == (k.predicate, k.sign)),
            "only {k:?} stands between the first check and the next choice: {between:?}"
        );
        assert!(
            !record
                .marks
                .iter()
                .any(|m| (c + 1..=d).contains(&m.before) && m.role == Role::Check),
            "no candidate handed to a check stands between them"
        );
    }

    /// The leaf protocol's verdict on `leaf` against `witness`.
    fn verdict_on(
        slab: &crate::test_support::MeasuredSlab,
        analyzed: &AnalyzedBox,
        witness: &Evaluation<f64>,
        leaf: &Evaluation<f64>,
    ) -> LeafVerdict {
        let vector = certifying_rows(&slab.doc, witness);
        classify_replay(
            &slab.doc,
            &ParamBox::of(analyzed),
            leaf,
            witness,
            &vector,
            vector.key(),
            SymCounts::default(),
        )
    }

    /// The reason a refused leaf prints, or the verdict.
    fn printed(verdict: &LeafVerdict) -> String {
        match verdict {
            LeafVerdict::Refused(reason) => render_reason(reason),
            LeafVerdict::Certified(_) => "certified".to_owned(),
            LeafVerdict::Bisect(deciding) => format!("bisect {}", deciding.node.full()),
        }
    }

    /// **A parted record is `Parted`, at its node and where it parted,
    /// and never a flip**: a leaf whose block holds one more check than
    /// the witness's (the shape of a pass one lane logs and the other does
    /// not), and a leaf whose block decides another predicate at its first
    /// decision, each with no decision answered otherwise. The refusal
    /// names the walk that parted, how, and the step along that walk.
    #[test]
    fn a_parted_record_is_parted_at_its_node_and_step_and_never_a_flip() {
        use geom_core::k_stats::Verdict;
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let block = block_record(&mut leaf, slab.block);
        let checks = block
            .verdicts
            .iter()
            .filter(|v| v.role == Role::Check)
            .count()
            + block.marks.iter().filter(|m| m.role == Role::Check).count();
        let mut more = block.verdicts.to_vec();
        more.push(Verdict {
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            sign: geom_core::Sign::Positive,
            role: Role::Check,
        });
        block.verdicts = Arc::new(more);
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert_eq!(
            printed(&verdict),
            format!("parted {} checks ended step={checks}", slab.block.full()),
            "one check the witness lacks: the checks end, counted along the checks"
        );
        assert!(matches!(
            verdict,
            LeafVerdict::Refused(RefusalReason::Parted { node, .. }) if node == slab.block
        ));

        let (_, _, _, mut leaf) = slab_and_a_leaf();
        let block = block_record(&mut leaf, slab.block);
        let mut other = block.verdicts.to_vec();
        let role = other[0].role;
        other[0].predicate = geom_core::test_support::StandIn::Another.erased();
        block.verdicts = Arc::new(other);
        let first = block
            .marks
            .iter()
            .filter(|m| m.before == 0 && m.role == role)
            .count();
        let walk = match role {
            Role::Choice => "choices",
            Role::Check => "checks",
        };
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert_eq!(
            printed(&verdict),
            format!("parted {} {walk} step step={first}", slab.block.full()),
            "another question at one step, along its own walk"
        );
    }

    /// **A turned decision names its predicate, a check's as a check**:
    /// the block's first choice and, separately, its first check
    /// answered with the other sign. On main the turned check printed
    /// `flip_crossing unnamed`: the first turn read no check.
    #[test]
    fn a_turned_decision_names_its_predicate_and_role() {
        for role in [Role::Choice, Role::Check] {
            let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
            let block = block_record(&mut leaf, slab.block);
            let mut turned = block.verdicts.to_vec();
            let Some(k) = turned.iter().position(|v| v.role == role) else {
                panic!("the block decides a {role:?}");
            };
            let (predicate, from) = (turned[k].predicate, turned[k].sign);
            let to = if from == geom_core::Sign::Positive {
                geom_core::Sign::Negative
            } else {
                geom_core::Sign::Positive
            };
            turned[k].sign = to;
            block.verdicts = Arc::new(turned);
            let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
            let LeafVerdict::Refused(RefusalReason::FlipCrossing { flipped }) = &verdict else {
                panic!("a {role:?} turned: {}", printed(&verdict));
            };
            assert_eq!(
                flipped.turns().collect::<Vec<_>>(),
                vec![&Turn::Verdict {
                    node: slab.block,
                    role,
                    flip: VerdictFlip {
                        predicate,
                        from,
                        to
                    },
                }],
                "the {role:?} that turned"
            );
            assert!(flipped.standings().is_empty(), "every node stands");
        }
    }

    /// **A choice that turns past a check the two records hold
    /// differently is named, as a choice**: the leaf's extrude holds one
    /// check before its first decision that the witness's does not (the
    /// shape of a check one lane runs and the other does not), and
    /// answers its first choice otherwise. The whole record parts at
    /// the check, so the turn is read along the choices, which a check
    /// steers nothing among.
    #[test]
    fn a_choice_turned_past_a_check_that_parts_is_named() {
        use geom_core::k_stats::Verdict;
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let block = block_record(&mut leaf, slab.block);
        let mut ours = block.verdicts.to_vec();
        let Some(k) = ours.iter().position(|v| v.role == Role::Choice) else {
            panic!("the block decides a choice");
        };
        let (predicate, from) = (ours[k].predicate, ours[k].sign);
        let to = if from == geom_core::Sign::Positive {
            geom_core::Sign::Negative
        } else {
            geom_core::Sign::Positive
        };
        ours[k].sign = to;
        ours.insert(
            0,
            Verdict {
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                sign: geom_core::Sign::Positive,
                role: Role::Check,
            },
        );
        block.verdicts = Arc::new(ours);
        let marks: Vec<_> = block
            .marks
            .iter()
            .map(|m| geom_core::k_stats::Mark {
                before: m.before + 1,
                ..*m
            })
            .collect();
        block.marks = Arc::new(marks);
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        let LeafVerdict::Refused(RefusalReason::FlipCrossing { flipped }) = &verdict else {
            panic!("a choice turned past a parted check: {}", printed(&verdict));
        };
        assert_eq!(
            flipped.turns().collect::<Vec<_>>(),
            vec![&Turn::Verdict {
                node: slab.block,
                role: Role::Choice,
                flip: VerdictFlip {
                    predicate,
                    from,
                    to
                },
            }],
            "the choice that turned, past the check"
        );
    }

    /// **A node that fails on a decided answer names the decision**: the
    /// block fails after answering its last decision otherwise, with no
    /// escalation, and the leaf is a flip naming that decision, with the
    /// block's standing beside it. A block that fails after deciding
    /// alike is unsettled, as a failure the leaf does not prove definite.
    /// On main both bisected: a failure carried no record.
    #[test]
    fn a_node_that_fails_on_a_decided_answer_names_the_decision() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let theirs = witness
            .usable(slab.block)
            .expect("the block builds")
            .verdicts
            .to_vec();
        let mut ours = theirs.clone();
        let last = ours.last_mut().expect("the block decides");
        let (predicate, from) = (last.predicate, last.sign);
        let to = if from == geom_core::Sign::Zero {
            geom_core::Sign::Positive
        } else {
            geom_core::Sign::Zero
        };
        last.sign = to;
        let role = last.role;
        let marks = Arc::clone(&leaf.usable(slab.block).expect("the block builds").marks);
        let fail = |verdicts: Vec<geom_core::k_stats::Verdict>| crate::eval::NodeError {
            node: slab.block,
            kind: NodeErrorKind::EmptyOperand {
                input: slab.profile,
            },
            escalations: Arc::new(Vec::new()),
            keys: None,
            verdicts: Arc::new(verdicts),
            marks: Arc::clone(&marks),
            sym: Arc::default(),
        };
        leaf.plant_failure(fail(ours));
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        let LeafVerdict::Refused(RefusalReason::FlipCrossing { flipped }) = &verdict else {
            panic!("a failure on a turned decision: {}", printed(&verdict));
        };
        assert_eq!(
            flipped.turns().next(),
            Some(&Turn::Verdict {
                node: slab.block,
                role,
                flip: VerdictFlip {
                    predicate,
                    from,
                    to
                },
            }),
            "the decision the failure followed"
        );
        assert_eq!(
            flipped.standings().get(&slab.block),
            Some(&(RunStatus::Ok, RunStatus::Failed)),
            "the block's standing"
        );

        leaf.plant_failure(fail(theirs));
        assert!(
            matches!(
                verdict_on(&slab, &analyzed, &witness, &leaf),
                LeafVerdict::Bisect(Deciding {
                    node,
                    unsettled: Unsettled::Failed { .. },
                }) if node == slab.block
            ),
            "a failure after the witness's own decisions is not proven definite"
        );
    }

    /// **The drive and the resolver read one comparison**: a block whose
    /// choices agree and one check turned, one whose check turned before a
    /// choice did, one whose check turned after a choice did (past the
    /// branch's first difference, so not read), and one that failed after
    /// a choice turned. The drive
    /// names the branch's turn and then the checks', the resolver the
    /// branch's alone, so where a choice turned both name that choice and
    /// a turned check is the drive's alone.
    #[test]
    fn the_drive_and_the_resolver_name_a_turn_from_one_comparison() {
        use geom_core::Sign;
        use geom_core::k_stats::Verdict;
        let other = |s: Sign| {
            if s == Sign::Positive {
                Sign::Negative
            } else {
                Sign::Positive
            }
        };
        let flip_of = |v: &Verdict| VerdictFlip {
            predicate: v.predicate,
            from: v.sign,
            to: other(v.sign),
        };
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let theirs = witness
            .usable(slab.block)
            .expect("the block builds")
            .clone();
        let first = |role: Role| -> usize {
            theirs
                .verdicts
                .iter()
                .position(|v| v.role == role)
                .unwrap_or_else(|| panic!("the block decides a {role:?}"))
        };
        let (check, choice) = (first(Role::Check), first(Role::Choice));
        let later_choice = theirs
            .verdicts
            .iter()
            .enumerate()
            .skip(check + 1)
            .find(|(_, v)| v.role == Role::Choice)
            .map(|(k, _)| k)
            .expect("the block decides a choice after its first check");
        let later_check = theirs
            .verdicts
            .iter()
            .enumerate()
            .skip(choice + 1)
            .find(|(_, v)| v.role == Role::Check)
            .map(|(k, _)| k)
            .expect("the block decides a check after its first choice");
        let turned = |at: &[usize]| {
            let mut ours = theirs.verdicts.to_vec();
            for &k in at {
                ours[k].sign = other(ours[k].sign);
            }
            ours
        };
        let turn = |role: Role, k: usize| Turn::Verdict {
            node: slab.block,
            role,
            flip: flip_of(&theirs.verdicts[k]),
        };
        let failed = |verdicts: Vec<Verdict>| {
            Err(Box::new(crate::eval::NodeError {
                node: slab.block,
                kind: NodeErrorKind::EmptyOperand {
                    input: slab.profile,
                },
                escalations: Arc::new(Vec::new()),
                keys: None,
                verdicts: Arc::new(verdicts),
                marks: Arc::clone(&theirs.marks),
                sym: Arc::default(),
            }))
        };
        let built = |verdicts: Vec<Verdict>| {
            let mut value = theirs.clone();
            value.verdicts = Arc::new(verdicts);
            Ok(value)
        };
        let cases = [
            (
                "a check turned, every choice alike",
                built(turned(&[check])),
                vec![turn(Role::Check, check)],
                None,
            ),
            (
                "a check turned before a choice",
                built(turned(&[check, later_choice])),
                vec![turn(Role::Choice, later_choice), turn(Role::Check, check)],
                Some(flip_of(&theirs.verdicts[later_choice])),
            ),
            (
                "a check turned after a choice: past the branch, nothing is read",
                built(turned(&[choice, later_check])),
                vec![turn(Role::Choice, choice)],
                Some(flip_of(&theirs.verdicts[choice])),
            ),
            (
                "a failure after a turned choice",
                failed(turned(&[choice])[..=choice].to_vec()),
                vec![turn(Role::Choice, choice)],
                Some(flip_of(&theirs.verdicts[choice])),
            ),
        ];
        for (what, result, drive, resolver) in cases {
            match result {
                Ok(value) => leaf.plant_value(slab.block, value),
                Err(error) => leaf.plant_failure(*error),
            }
            let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
            let LeafVerdict::Refused(RefusalReason::FlipCrossing { flipped }) = &verdict else {
                panic!("{what}: {}", printed(&verdict));
            };
            assert_eq!(
                flipped.turns().cloned().collect::<Vec<_>>(),
                drive,
                "{what}: the drive names the branch's turn, then the checks'"
            );
            assert_eq!(
                crate::resolve::diff_verdicts(&witness, &leaf).flip_at(slab.block),
                resolver,
                "{what}: the resolver names the branch's turn alone"
            );
        }
    }

    /// **A check that changed sides of a choice is a parting, not a turn**:
    /// the leaf's block holds its first check after the next choice, with
    /// the other sign. Its choices agree and its checks answer one check
    /// otherwise, but the records differ before that check with no turn to
    /// explain it, so the check may answer another question: the drive
    /// reads `Parted` and the resolver names no flip.
    ///
    /// Red with a check's turn named where the whole records first differ
    /// elsewhere: the `Parted` assertion carries that. The resolver's
    /// reads the branch, which the rule does not touch, so it stands
    /// beside it as the other reader's answer and cannot red under it.
    #[test]
    fn a_check_that_changed_sides_of_a_choice_is_parted() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let block = block_record(&mut leaf, slab.block);
        let mut ours = block.verdicts.to_vec();
        let Some(c) = ours.iter().position(|v| v.role == Role::Check) else {
            panic!("the block decides a check");
        };
        let Some(d) = (c + 1..ours.len()).find(|&k| ours[k].role == Role::Choice) else {
            panic!("the block decides a choice after its first check");
        };
        same_checks_between(block, c, d);
        let mut moved = ours.remove(c);
        moved.sign = if moved.sign == geom_core::Sign::Positive {
            geom_core::Sign::Negative
        } else {
            geom_core::Sign::Positive
        };
        ours.insert(d, moved);
        block.verdicts = Arc::new(ours);
        let marks: Vec<_> = block
            .marks
            .iter()
            .map(|m| geom_core::k_stats::Mark {
                before: if (c + 1..=d).contains(&m.before) {
                    m.before - 1
                } else {
                    m.before
                },
                ..*m
            })
            .collect();
        block.marks = Arc::new(marks);
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert!(
            matches!(
                verdict,
                LeafVerdict::Refused(RefusalReason::Parted { node, .. }) if node == slab.block
            ),
            "the drive reads a parting: {}",
            printed(&verdict)
        );
        assert_eq!(
            crate::resolve::diff_verdicts(&witness, &leaf).flip_at(slab.block),
            None,
            "the resolver names no flip"
        );
    }

    /// **`Parted`'s step counts along the walk that parted**: the leaf's
    /// block decides another predicate at its first choice that has a
    /// check or a candidate before it, so the step along every decision and
    /// candidate and the step along the choices alone are two numbers. The
    /// drive names the choices, at the second. (That the resolver reads
    /// the same number is `a_parted_mark_names_its_query`'s: the resolver
    /// reports a parting only at a mark.)
    ///
    /// Red with the drive's step counted along the whole record.
    #[test]
    fn a_parted_step_counts_along_its_walk() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let block = block_record(&mut leaf, slab.block);
        let mut ours = block.verdicts.to_vec();
        let before = |k: usize| block.marks.iter().filter(|m| m.before <= k).count();
        let whole = |k: usize| k + before(k);
        let choices = |k: usize| {
            ours[..k].iter().filter(|v| v.role == Role::Choice).count()
                + block
                    .marks
                    .iter()
                    .filter(|m| m.before <= k && m.role == Role::Choice)
                    .count()
        };
        let Some(k) =
            (0..ours.len()).find(|&k| ours[k].role == Role::Choice && whole(k) != choices(k))
        else {
            panic!("the block decides a choice behind a check or a check's candidate");
        };
        let (p, q) = (whole(k), choices(k));
        ours[k].predicate = geom_core::test_support::StandIn::Another.erased();
        block.verdicts = Arc::new(ours);
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert_ne!(p, q, "the two walks count apart here");
        assert!(
            matches!(
                verdict,
                LeafVerdict::Refused(RefusalReason::Parted {
                    node,
                    at: PartedAt::Choices(Parting::Step { step }),
                }) if node == slab.block && step == q
            ),
            "the step along the choices, {q}, not the whole record's {p}: {}",
            printed(&verdict)
        );
    }

    /// **A failed node is not settled by a check behind an earlier
    /// difference**: the block fails holding the review's pair, its first
    /// check moved past the next choice with the other sign. Its choices
    /// agree, and the check is not where the records first differ, so
    /// nothing turned: the failure stays unsettled and the leaf bisects
    /// at the block, as it did before the checks were read.
    ///
    /// Red with a check's turn named wherever the checks first differ
    /// (the failure settles and the leaf is refused a flip).
    #[test]
    fn a_failure_behind_a_check_that_changed_sides_bisects() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let theirs = block_record(&mut leaf, slab.block).clone();
        let mut ours = theirs.verdicts.to_vec();
        let Some(c) = ours.iter().position(|v| v.role == Role::Check) else {
            panic!("the block decides a check");
        };
        let Some(d) = (c + 1..ours.len()).find(|&k| ours[k].role == Role::Choice) else {
            panic!("the block decides a choice after its first check");
        };
        same_checks_between(&theirs, c, d);
        let mut moved = ours.remove(c);
        moved.sign = if moved.sign == geom_core::Sign::Positive {
            geom_core::Sign::Negative
        } else {
            geom_core::Sign::Positive
        };
        ours.insert(d, moved);
        let marks: Vec<_> = theirs
            .marks
            .iter()
            .map(|m| geom_core::k_stats::Mark {
                before: if (c + 1..=d).contains(&m.before) {
                    m.before - 1
                } else {
                    m.before
                },
                ..*m
            })
            .collect();
        leaf.plant_failure(crate::eval::NodeError {
            node: slab.block,
            kind: NodeErrorKind::EmptyOperand {
                input: slab.profile,
            },
            escalations: Arc::new(Vec::new()),
            keys: None,
            verdicts: Arc::new(ours[..=d].to_vec()),
            marks: Arc::new(marks),
            sym: Arc::default(),
        });
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert!(
            matches!(verdict, LeafVerdict::Bisect(Deciding { node, .. }) if node == slab.block),
            "an unsettled failure bisects at the block: {}",
            printed(&verdict)
        );
    }

    /// **A node refused outright behind a set-aside ray bisects**: the
    /// ray walk's door records nothing of a ray set aside ahead of a
    /// refusal of the whole query (`topo::ray_walk::walk`), so the failed
    /// node holds no escalation and its record is the witness's up to the
    /// walk. A narrower box may let the set-aside ray answer, so the leaf
    /// is split, whatever stretch of the witness's record the failure
    /// follows, and is never refused as decided.
    #[test]
    fn a_refusal_that_holds_no_escalation_bisects() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let held = block_record(&mut leaf, slab.block).clone();
        for upto in [0, held.verdicts.len() / 2, held.verdicts.len()] {
            leaf.plant_failure(crate::eval::NodeError {
                node: slab.block,
                kind: NodeErrorKind::EmptyOperand {
                    input: slab.profile,
                },
                escalations: Arc::new(Vec::new()),
                keys: None,
                verdicts: Arc::new(held.verdicts[..upto].to_vec()),
                marks: Arc::new(
                    held.marks
                        .iter()
                        .filter(|m| m.before <= upto)
                        .copied()
                        .collect(),
                ),
                sym: Arc::default(),
            });
            let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
            assert!(
                matches!(
                    verdict,
                    LeafVerdict::Bisect(Deciding { node, unsettled: Unsettled::Failed { .. } })
                        if node == slab.block
                ),
                "failed after {upto} of the witness's decisions: {}",
                printed(&verdict)
            );
        }
    }

    /// **A parted node both runs built, or none: the loud stop**: a node
    /// whose record equals the witness's while its standing does not (the
    /// block failing after deciding all the witness decided) reaches no
    /// `Parted` through the leaf protocol, whose failure arm bisects it
    /// first. Handed to `difference` directly it stops, naming the
    /// invariant, rather than reporting a parting no walk holds.
    #[test]
    #[should_panic(expected = "a parted node is built by both runs and its records part")]
    fn a_parting_with_no_walk_to_name_stops_loud() {
        let (slab, _, witness, mut leaf) = slab_and_a_leaf();
        let theirs = block_record(&mut leaf, slab.block).clone();
        leaf.plant_failure(crate::eval::NodeError {
            node: slab.block,
            kind: NodeErrorKind::EmptyOperand {
                input: slab.profile,
            },
            escalations: Arc::new(Vec::new()),
            keys: None,
            verdicts: Arc::clone(&theirs.verdicts),
            marks: Arc::clone(&theirs.marks),
            sym: Arc::default(),
        });
        let (theirs, ours) = (
            certifying_rows(&slab.doc, &witness),
            certifying_rows(&slab.doc, &leaf),
        );
        let _ = difference(&leaf, &witness, &ours, &theirs, Vec::new());
    }

    /// **A parting at a mark names its query, and the resolver reads the
    /// same step**: witness and leaf each hand on one candidate of a
    /// planted query to the block's choices before its first decision,
    /// another in each, and the leaf decides another predicate at its last
    /// decision, so the certifying vectors differ. The choices part first,
    /// at the mark: the drive renders the query, and the resolver's parting
    /// rung (`Comparison::branch`'s `mark()`) reads the same site and step.
    ///
    /// Red with a mark's query left out of the rendering, or the choices'
    /// mark read as another kind of parting. (The whole record and the
    /// choices count this mark alike, at 0; `a_parted_step_counts_along_its_walk`
    /// holds the two walks apart.)
    #[test]
    fn a_parted_mark_names_its_query() {
        use geom_core::k_stats::{Mark, MarkItem, QuerySite};
        const QUERY: QuerySite = QuerySite::new("planted_query", "the planted candidates");
        let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
        let plant = |record: &mut NodeValue<f64>, item| {
            let mut marks = record.marks.to_vec();
            marks.insert(
                0,
                Mark {
                    before: 0,
                    site: QUERY.site(),
                    item,
                    role: Role::Choice,
                },
            );
            record.marks = Arc::new(marks);
        };
        plant(
            block_record(&mut witness, slab.block),
            MarkItem::Candidate(0),
        );
        let block = block_record(&mut leaf, slab.block);
        plant(block, MarkItem::End);
        let mut ours = block.verdicts.to_vec();
        let last = ours.len() - 1;
        ours[last].predicate = geom_core::test_support::StandIn::Another.erased();
        block.verdicts = Arc::new(ours);
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert_eq!(
            printed(&verdict),
            format!(
                "parted {} choices mark:planted_query step=0",
                slab.block.full()
            ),
            "the choices part at the planted query"
        );
        assert_eq!(
            compare_at(&witness, &leaf, slab.block)
                .records
                .and_then(|r| r.branch.mark()),
            Some((QUERY.site(), 0)),
            "the resolver's parting rung reads the same query and step"
        );
    }

    /// **A leaf refused for what the witness read in band proves no wall.** One
    /// leaf over the whole box, refused as a flip on planted evidence: a
    /// search's candidate the witness left undecided and the leaf found clear
    /// gives no containment, and beside a decision both runs took it does.
    ///
    /// Red with any `FlipCrossing` at the boundary taken for proof.
    #[test]
    fn a_leaf_refused_on_what_the_witness_read_in_band_contains_nothing() {
        use geom_core::k_stats::CandidateRead::{self, Clear, Stands, Undecided};
        use geom_core::k_stats::SearchSite;
        const SEARCH: SearchSite = SearchSite::new("planted_search", "the planted candidates");
        let (slab, analyzed, ..) = slab_and_a_leaf();
        let root = ParamBox::of(&analyzed);
        let pair = |from: CandidateRead, to| Turn::Pair {
            node: slab.block,
            role: Role::Choice,
            turn: crate::resolve::PairTurn {
                site: SEARCH.site(),
                pair: [1, 2],
                from,
                to,
                step: 0,
            },
        };
        let verdict = Turn::Verdict {
            node: slab.block,
            role: Role::Check,
            flip: VerdictFlip {
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                from: geom_core::Sign::Positive,
                to: geom_core::Sign::Negative,
            },
        };
        let walled = |first: Turn, more: Vec<Turn>| {
            let flipped = Box::new(FlipEvidence::new(first, more, BTreeMap::new()));
            let leaf = RefusedLeaf {
                box_: root.clone(),
                reason: RefusalReason::FlipCrossing { flipped },
                decisions: SymCounts::default(),
            };
            contained(&root, &[], &[leaf])
        };
        assert!(!walled(pair(Undecided, Clear), vec![]));
        assert!(!walled(pair(Undecided, Stands), vec![]));
        assert!(walled(pair(Undecided, Clear), vec![verdict.clone()]));
        assert!(walled(pair(Stands, Clear), vec![]), "both runs answered");
    }

    /// **An agreeing ladder left open over a box is split**
    /// ([`geom_core::ladder::climb_agreeing`]), whatever stands ahead of the
    /// rung that leaves it open: one in band throughout, or nothing. The rung
    /// is open on a margin across the band's edge, or on no margin at all.
    /// The leaf holds the box's record, the witness its middle member's.
    ///
    /// Red with the rung in band throughout left final on the record (the leaf
    /// is refused as a terminal sliver), and with the limit left unnamed or
    /// said as a verdict (it is refused as parted).
    #[test]
    fn an_agreeing_ladder_left_open_over_a_box_is_split() {
        use geom_core::ladder::{Climb, Rung, climb_agreeing};
        use geom_core::{Decide, Interval, Margin};
        #[derive(Clone, Copy)]
        enum Read {
            At(f64, f64),
            /// A limit over a box, which a point reads.
            LimitOver,
            /// A limit at a point too, which answers past it.
            Limit,
        }
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).expect("a band");
        let (eps, k) = (tol.eps(), tol.k());
        // The record of the ladder over `rungs`, and whether it answers.
        fn ladder<T: Decide>(
            rungs: &[Read],
            band: geom_core::Band,
            at: impl Fn(f64, f64) -> T,
        ) -> (geom_core::k_stats::Recorded, bool) {
            let bracket = geom_core::k_stats::Bracket::open();
            let climbed = climb_agreeing::<T, _, _, _>(
                rungs,
                |rung| {
                    let (lo, hi) = match *rung {
                        Read::At(lo, hi) => (lo, hi),
                        Read::LimitOver if T::WITNESS == geom_core::Witness::Exact => {
                            return Rung::Blocked(None);
                        }
                        Read::Limit => return Rung::Blocked(None),
                        Read::LimitOver => (1.0, 1.0),
                    };
                    let read = geom_core::test_support::StandIn::Reading;
                    Rung::asked(read, Margin::of(at(lo, hi)), band, |d| Some(d.sign)).map_kept(Some)
                },
                |a, b| a == b,
            );
            let answered = matches!(climbed, Ok(Climb::Answered { .. }));
            (bracket.finish(), answered)
        }
        let throughout = Read::At(0.4 * k * eps, 0.6 * k * eps);
        let across = Read::At(0.8 * k * eps, 1.4 * k * eps);
        let far = Read::At(1.0, 1.0);
        for rungs in [
            vec![throughout, far, across],
            vec![across, far],
            vec![far, Read::LimitOver],
            vec![far, Read::Limit],
            vec![Read::Limit, far],
            vec![throughout, Read::LimitOver, far],
        ] {
            let (over, open) = ladder(&rungs, band, Interval::from_bounds);
            let (point, answers) = ladder(&rungs, band, f64::midpoint);
            assert!(!open && answers, "the box is open and its middle answers");
            let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
            for (ev, read) in [(&mut witness, point), (&mut leaf, over)] {
                let record = block_record(ev, slab.block);
                record.verdicts = Arc::new(read.verdicts);
                record.marks = Arc::new(read.marks);
                record.escalations = Arc::new(read.escalations);
            }
            let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
            assert!(
                matches!(&verdict, LeafVerdict::Bisect(at) if at.node == slab.block),
                "{}",
                printed(&verdict)
            );
        }
    }

    /// Puts a question of the reader door that ended unanswered ahead of
    /// `record`'s own.
    fn plant_unanswered(record: &mut NodeValue<f64>) {
        let mut verdicts = vec![geom_core::k_stats::Verdict {
            predicate: geom_core::k_stats::DoorRead::Unanswered.erased(),
            sign: geom_core::Sign::Zero,
            ..record.verdicts[0]
        }];
        verdicts.extend(record.verdicts.iter().copied());
        record.verdicts = Arc::new(verdicts);
        let marks = record.marks.iter().map(|m| Mark {
            before: m.before + 1,
            ..*m
        });
        record.marks = Arc::new(marks.collect());
    }

    /// Plants candidate `pair` of a search ahead of `record`'s own entries,
    /// answered `read`, with one verdict of its own where it is named.
    fn plant_candidate(
        record: &mut NodeValue<f64>,
        read: geom_core::k_stats::CandidateRead,
        pair: [u32; 2],
    ) {
        use geom_core::k_stats::CandidateRead::Clear;
        use geom_core::k_stats::{MarkItem, SearchSite};
        const SEARCH: SearchSite = SearchSite::new("planted_search", "the planted candidates");
        let mark = |before, item| Mark {
            before,
            site: SEARCH.site(),
            item,
            role: Role::Choice,
        };
        let name = match read {
            Clear => None,
            read => Some(MarkItem::Named(read, pair)),
        };
        let own = usize::from(name.is_some());
        let mut marks = vec![mark(0, MarkItem::Searched)];
        marks.extend(name.map(|name| mark(0, name)));
        marks.extend(name.map(|_| mark(own, MarkItem::Closed)));
        marks.extend(record.marks.iter().map(|m| Mark {
            before: m.before + own,
            ..*m
        }));
        let first = record.verdicts[0];
        let mut verdicts = vec![first; own];
        verdicts.extend(record.verdicts.iter().copied());
        record.marks = Arc::new(marks);
        record.verdicts = Arc::new(verdicts);
    }

    /// **A leaf that found another pair is refused**, though every verdict is
    /// its witness's: the names alone differ. Red with the names left out of
    /// the vector that certifies.
    #[test]
    fn a_leaf_that_found_another_pair_is_refused_on_the_name_alone() {
        use geom_core::k_stats::CandidateRead::Stands;
        let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
        plant_candidate(block_record(&mut witness, slab.block), Stands, [1, 2]);
        plant_candidate(block_record(&mut leaf, slab.block), Stands, [1, 3]);
        assert_eq!(
            printed(&verdict_on(&slab, &analyzed, &witness, &leaf)),
            format!(
                "flip_crossing {}:planted_search[1,2]:Stands->Clear",
                slab.block.full()
            )
        );
    }

    /// **What a search's candidate makes of a leaf**, for each answer the
    /// witness and the leaf give it, planted ahead of the block's record
    /// with one verdict of its own, and the block built over the leaf or
    /// failing there on the witness's record. Unread over the leaf it is a
    /// question left undecided, as an escalation is, and the leaf is split,
    /// whatever the witness holds; a block that failed says why instead. Answered alike in both runs it is no
    /// difference. Answered over the leaf and otherwise at the witness it
    /// turned, unread at the witness included: a split cannot change the
    /// witness, so that leaf is refused, naming the pair.
    ///
    /// Red with an unread candidate read as one that stands (the split
    /// leaves are refused as flips), with a witness's unread one split, and
    /// with one that both runs leave unread certified over.
    #[test]
    fn a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns() {
        use geom_core::k_stats::CandidateRead::{self, Clear, Stands, Undecided, Unread};
        const ALL: [CandidateRead; 4] = [Clear, Stands, Unread, Undecided];
        // The two runs are built once and their block's record put back, but for
        // a leaf that a planted failure replaces.
        let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
        let built = block_record(&mut witness, slab.block).clone();
        let over = block_record(&mut leaf, slab.block).clone();
        for (at_witness, over_leaf) in ALL.into_iter().flat_map(|w| ALL.map(|l| (w, l))) {
            for fails in [false, true] {
                *block_record(&mut witness, slab.block) = built.clone();
                if leaf.value(slab.block).is_none() {
                    leaf = slab_and_a_leaf().3;
                }
                *block_record(&mut leaf, slab.block) = over.clone();
                plant_candidate(block_record(&mut witness, slab.block), at_witness, [1, 2]);
                plant_candidate(block_record(&mut leaf, slab.block), over_leaf, [1, 2]);
                if fails {
                    let held = block_record(&mut leaf, slab.block).clone();
                    leaf.plant_failure(crate::eval::NodeError {
                        node: slab.block,
                        kind: NodeErrorKind::EmptyOperand {
                            input: slab.profile,
                        },
                        escalations: Arc::new(Vec::new()),
                        keys: None,
                        verdicts: held.verdicts,
                        marks: held.marks,
                        sym: Arc::default(),
                    });
                }
                let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
                let said = match &verdict {
                    LeafVerdict::Bisect(at) => match at.unsettled {
                        Unsettled::Undecided => format!("undecided at {}", at.node.full()),
                        _ => format!("failed at {}", at.node.full()),
                    },
                    _ => printed(&verdict),
                };
                let block = slab.block.full();
                let want = if fails && (at_witness == over_leaf || !over_leaf.answered()) {
                    format!("failed at {block}")
                } else if !over_leaf.answered() {
                    format!("undecided at {block}")
                } else if at_witness == over_leaf {
                    "certified".to_owned()
                } else {
                    let failed = if fails {
                        format!(" {block}:status:Ok->Failed")
                    } else {
                        String::new()
                    };
                    let turn = format!("planted_search[1,2]:{at_witness:?}->{over_leaf:?}");
                    format!("flip_crossing{failed} {block}:{turn}")
                };
                assert_eq!(
                    said, want,
                    "{at_witness:?} -> {over_leaf:?}, fails: {fails}"
                );
            }
        }
    }

    /// **A question the reader door ends unanswered is certified over by no
    /// leaf**, whether the witness's record holds it alike or not: planted
    /// ahead of the block's record in both, and over the leaf alone.
    ///
    /// Red with the verdict compared as any other, which certifies the leaf
    /// where the two agree and refuses it as parted where they do not.
    #[test]
    fn a_question_the_leaf_leaves_unanswered_is_split() {
        for witness_too in [true, false] {
            let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
            plant_unanswered(block_record(&mut leaf, slab.block));
            if witness_too {
                plant_unanswered(block_record(&mut witness, slab.block));
            }
            let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
            let LeafVerdict::Bisect(at) = &verdict else {
                panic!("{witness_too}: {}", printed(&verdict));
            };
            assert_eq!(at.node, slab.block, "{witness_too}");
            assert!(matches!(at.unsettled, Unsettled::Undecided));
        }
    }

    /// **A witness that leaves a question open refuses once, before any
    /// leaf**, at the node and naming the question: a search's candidate
    /// unread, and a question of the reader door. One that every search
    /// answers does not, nor one in band, which the leaves read. Red with the
    /// witness asked only whether its nodes built, and with one in band taken
    /// for a question with no answer.
    #[test]
    fn a_witness_that_leaves_a_question_open_has_no_branch() {
        use geom_core::k_stats::CandidateRead::{Clear, Stands, Undecided, Unread};
        let (slab, _, mut witness, _) = slab_and_a_leaf();
        let built = block_record(&mut witness, slab.block).clone();
        let mut refused = |plant: &dyn Fn(&mut NodeValue<f64>)| {
            let record = block_record(&mut witness, slab.block);
            *record = built.clone();
            plant(record);
            does_not_build(&slab.doc, |_| true, &witness).map(|refusal| match refusal {
                DriveRefusal::WitnessDoesNotBuild { node, cause } => {
                    assert_eq!(node, slab.doc.spoken(slab.block));
                    cause.to_string()
                }
                other => panic!("{other:?}"),
            })
        };
        for read in [Clear, Stands, Undecided] {
            let said = refused(&|r| plant_candidate(r, read, [1, 2]));
            assert_eq!(said, None, "{read:?}");
        }
        let said = refused(&|r| plant_candidate(r, Unread, [1, 2]));
        let names =
            "its search for the planted candidates left one that the kernel has no reading for";
        assert!(said.is_some_and(|said| said.starts_with(names)));
        let said = refused(&plant_unanswered).expect("an unanswered question refuses");
        assert!(said.starts_with("a reading that it rests on stopped at a limit"));
    }

    /// **A node that did not build is named before one that left a question
    /// open**: the extrude fails, and the record of a second one beside it
    /// leaves one. Red where the open questions are read first.
    #[test]
    fn a_build_that_failed_is_named_before_a_question_left_open() {
        let slab = crate::test_support::measured_slab("drive-two-blocks", 1.0, Tol::witness());
        let twin = Node::Extrude {
            profile: slab.profile.into(),
            distance: crate::Formula::var(slab.depth, crate::Dimension::Length),
            slide: crate::straight(),
        };
        let inserted = crate::apply(
            &slab.doc,
            &crate::DocEdit::InsertNode {
                node: Box::new(twin),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("a second extrude inserts");
        let second = inserted.record.minted.expect("an insert mints a node");
        let analyzed = crate::analysis::analyzed_box(
            &inserted.doc,
            &crate::analysis::AnalysisPolicy::default(),
        );
        for (fails, open) in [(slab.block, second), (second, slab.block)] {
            let mut built = witness_build(
                &inserted.doc,
                &analyzed,
                None,
                &crate::Stop::default(),
                Tol::witness(),
            )
            .expect("it builds");
            plant_unanswered(block_record(&mut built, open));
            let named =
                |built: &Evaluation<f64>| match does_not_build(&inserted.doc, |_| true, built) {
                    Some(DriveRefusal::WitnessDoesNotBuild { node, .. }) => node.id(),
                    other => panic!("{other:?}"),
                };
            assert_eq!(named(&built), open, "the premise");
            built.plant_failure(crate::eval::NodeError {
                node: fails,
                kind: NodeErrorKind::EmptyOperand {
                    input: slab.profile,
                },
                escalations: Arc::new(Vec::new()),
                verdicts: Arc::default(),
                marks: Arc::default(),
                sym: Arc::default(),
                keys: None,
            });
            assert_eq!(named(&built), fails);
        }
    }

    /// **A question left open at a node that no axis of the box moves is not
    /// read**, at the witness or over a leaf: the slab's profile reads no
    /// variable, so its build is one build at every member. The block reads
    /// the box's axis, and there the same question ends the drive, and splits
    /// the leaf; over a box that varies only what the block does not read, it
    /// does neither. Red where every node is asked.
    #[test]
    fn a_question_left_open_where_no_axis_moves_the_node_is_not_read() {
        let refused = |slab: &crate::test_support::MeasuredSlab, varies: bool, node| {
            let mut witness = slab_and_a_leaf().2;
            plant_unanswered(block_record(&mut witness, node));
            does_not_build(&slab.doc, |var| varies && var == slab.depth, &witness).is_some()
        };
        let split = |node| {
            let (slab, analyzed, mut witness, mut leaf) = slab_and_a_leaf();
            plant_unanswered(block_record(&mut witness, node));
            plant_unanswered(block_record(&mut leaf, node));
            match verdict_on(&slab, &analyzed, &witness, &leaf) {
                LeafVerdict::Certified(_) => false,
                LeafVerdict::Bisect(at) => at.node == node,
                other => panic!("{}", printed(&other)),
            }
        };
        let slab = slab_and_a_leaf().0;
        let asked = |varies| [slab.profile, slab.block].map(|node| refused(&slab, varies, node));
        assert_eq!(asked(true), [false, true]);
        assert_eq!(asked(false), [false, false]);
        assert_eq!([slab.profile, slab.block].map(split), [false, true]);
    }

    /// **A question left open behind a decision that turned splits nothing**:
    /// the leaf is on another branch, and is refused naming the turn. Red where
    /// the open question is read first.
    #[test]
    fn a_question_left_open_past_a_turn_is_not_read() {
        let (slab, analyzed, witness, mut leaf) = slab_and_a_leaf();
        let record = block_record(&mut leaf, slab.block);
        let mut verdicts = record.verdicts.to_vec();
        verdicts[0].sign = match verdicts[0].sign {
            geom_core::Sign::Positive => geom_core::Sign::Negative,
            _ => geom_core::Sign::Positive,
        };
        verdicts.push(geom_core::k_stats::Verdict {
            predicate: geom_core::k_stats::DoorRead::Unanswered.erased(),
            sign: geom_core::Sign::Zero,
            ..verdicts[0]
        });
        record.verdicts = Arc::new(verdicts);
        assert!(open_question(&leaf, slab.block).is_some(), "the premise");
        let verdict = verdict_on(&slab, &analyzed, &witness, &leaf);
        assert!(
            matches!(
                &verdict,
                LeafVerdict::Refused(RefusalReason::FlipCrossing { .. })
            ),
            "{}",
            printed(&verdict)
        );
    }

    /// The measured slab with an assertion of its thickness, its analysed box
    /// and the assertion's node.
    fn asserted_slab() -> (Doc<ProfileProgram>, AnalyzedBox, RecipeNodeId) {
        let slab = crate::test_support::measured_slab("drive-assertion", 1.0, Tol::witness());
        let inserted = crate::apply(
            &slab.doc,
            &crate::DocEdit::InsertNode {
                node: Box::new(Node::Assertion(crate::Claim::Value {
                    value: crate::Formula::var(slab.thickness, crate::Dimension::Length),
                    bound: crate::test_support::len(0.5),
                    relation: crate::AssertionRelation::AtLeast,
                })),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the assertion inserts");
        let assertion = inserted.record.minted.expect("an insert mints a node");
        let analyzed = crate::analysis::analyzed_box(
            &inserted.doc,
            &crate::analysis::AnalysisPolicy::default(),
        );
        (inserted.doc, analyzed, assertion)
    }

    /// **A question that an assertion leaves open refuses nothing**, at the
    /// witness or over a leaf: no certificate reads an assertion. Red where
    /// either asks every node.
    #[test]
    fn a_question_an_assertion_leaves_open_is_in_no_certificate() {
        let (doc, analyzed, assertion) = asserted_slab();
        let stop = crate::Stop::default();
        let build =
            || witness_build(&doc, &analyzed, None, &stop, Tol::witness()).expect("it builds");
        let (mut witness, mut leaf) = (build(), build());
        plant_unanswered(block_record(&mut witness, assertion));
        assert!(open_question(&witness, assertion).is_some(), "the premise");
        assert_eq!(does_not_build(&doc, |_| true, &witness), None);
        plant_unanswered(block_record(&mut leaf, assertion));
        let vector = certifying_rows(&doc, &witness);
        let verdict = classify_replay(
            &doc,
            &ParamBox::of(&analyzed),
            &leaf,
            &witness,
            &vector,
            vector.key(),
            SymCounts::default(),
        );
        assert_eq!(printed(&verdict), "certified");
    }

    /// **A failed assertion is not settled by a turn**: the certifying
    /// vector holds no assertion row, so the slab's assertion failing
    /// after answering its bound otherwise leaves the leaf unsettled at
    /// the assertion, as on main, where settling it would certify the
    /// leaf past the failure.
    #[test]
    fn a_failed_assertion_with_a_turned_record_is_unsettled() {
        let (doc, analyzed, assertion) = asserted_slab();
        let stop = crate::Stop::default();
        let witness = witness_build(&doc, &analyzed, None, &stop, Tol::witness()).expect("builds");
        let mut leaf = witness_build(&doc, &analyzed, None, &stop, Tol::witness()).expect("builds");
        let held = witness
            .usable(assertion)
            .expect("the assertion evaluates at the witness");
        let mut turned = held.verdicts.to_vec();
        let last = turned.last_mut().expect("the assertion decides its bound");
        last.sign = if last.sign == geom_core::Sign::Positive {
            geom_core::Sign::Negative
        } else {
            geom_core::Sign::Positive
        };
        leaf.plant_failure(crate::eval::NodeError {
            node: assertion,
            kind: NodeErrorKind::MissingInput { input: assertion },
            escalations: Arc::new(Vec::new()),
            verdicts: Arc::new(turned),
            marks: Arc::clone(&held.marks),
            sym: Arc::default(),
            keys: None,
        });
        let vector = certifying_rows(&doc, &witness);
        let verdict = classify_replay(
            &doc,
            &ParamBox::of(&analyzed),
            &leaf,
            &witness,
            &vector,
            vector.key(),
            SymCounts::default(),
        );
        assert!(
            matches!(
                verdict,
                LeafVerdict::Bisect(Deciding { node, unsettled: Unsettled::Failed { .. } })
                    if node == assertion
            ),
            "the failed assertion leaves the leaf unsettled: {}",
            printed(&verdict)
        );
    }

    /// **A failed node's record ends at the decision it failed on, and
    /// a second run, sequential or parallel, records it alike**: the slab
    /// at a depth inside the zero band, whose extrude decides its depth
    /// `Zero` and fails on it. One node fails here, so a parallel schedule
    /// has nothing to reorder; a record served from a drive's store is
    /// held to the computed one by the store's own debug checks
    /// (`eval::store`'s duplicate check, the served-prefix check), which
    /// compare a refusal's verdicts and marks.
    #[test]
    fn a_failed_nodes_record_ends_at_its_decision_in_every_run() {
        // A fifth of the run's ε: inside the zero band at every ε row.
        let slab = crate::test_support::measured_slab(
            "drive-failed-record",
            Tol::witness().eps() / 5.0,
            Tol::witness(),
        );
        let run = |parallel: bool| {
            let ev: Evaluation<f64> = crate::test_support::evaluate(
                &slab.doc,
                None,
                &crate::CancelToken::new(),
                &EvalOptions {
                    parallel,
                    ..EvalOptions::default()
                },
                Tol::witness(),
            );
            match ev.usable(slab.block) {
                Err(NodeStanding::Failed { .. }) => {
                    let e = own_failure(&ev, slab.block);
                    (e.verdicts.to_vec(), e.marks.to_vec())
                }
                other => panic!("the extrude fails inside the band: {other:?}"),
            }
        };
        let one = run(false);
        let last = one.0.last().expect("the extrude decided before failing");
        assert_eq!(
            (last.predicate, last.sign),
            (
                sweep::ExtrusionRead::NormalComponent.erased(),
                geom_core::Sign::Zero
            ),
            "the record ends at the decision the failure followed: {:?}",
            one.0
        );
        assert_eq!(run(true), one, "on many threads");
        assert_eq!(run(false), one, "a second run");
    }

    /// **The human form, word for word**: the slab driven over its
    /// depth on a budget of four leaves, at the pair with every symbolic
    /// rule off so no identity certifies it. Four leaves certify none,
    /// so each refuses on the budget and the mass budget follows, priced
    /// and conservative. The decision count includes the session box's
    /// ask of each certified edge (`geom_brep::SessionBoxRead::Reach`), 35 of the 517
    /// (447 before certification asked it), and after it the ask of the
    /// length each such edge's line carrier stores against the rounding
    /// reach (`geom_brep::SessionBoxRead::StoredReach`), 35 more. Pins the
    /// report's text ([`ParamBoxVerdict::render`] and the
    /// [`crate::report::MassBudget::render`] under it), so a break or a
    /// word moved is red here.
    #[test]
    fn the_drive_report_reads_word_for_word() {
        let slab = crate::test_support::measured_slab("drive-report-golden", 1.0, Tol::witness());
        let analyzed =
            crate::analysis::analyzed_box(&slab.doc, &crate::analysis::AnalysisPolicy::default());
        let config = DriveConfig {
            symbolic: SymbolicDials::rules_off(),
            max_leaves: 4,
            ..DriveConfig::default()
        };
        let verdict = drive(
            &slab.doc,
            &analyzed,
            &config,
            &crate::Stop::default(),
            Tol::witness(),
        )
        .expect("the slab drives");
        let lines = verdict.render(&slab.doc, &analyzed);
        let budget_text = "priced: every varying parameter carries a stated distribution, so these masses are \
         integrals of a stated measure\n  certified   0.0000%\n  refused (budget) 100.0000%\n  \
         tail        0.0000%\n  UNRESOLVED  100.0000% (conservative: the witness chamber may \
         reach past the analyzed box)\n";
        assert_eq!(
            lines.to_string(),
            format!(
                "drive over 1 axis/axes: 0 certified, 4 refused (3 splits; receipt holds)\n  4 \
                 leaf/leaves refused budget\n  0 of 517 decisions were proven zero by the \
                 symbolic tier (0.0%); 0 form(s) frozen\n{budget_text}"
            ),
            "the drive's report"
        );
        let budget =
            crate::report::MassBudget::of(verdict.accounting(), &analyzed).render(&slab.doc);
        assert_eq!(budget.to_string(), budget_text, "the mass budget");
        assert_eq!(budget.len(), 5, "one sentence per line");
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.mentions().next().is_some())
                .count(),
            0,
            "a certified drive over a named depth names no node"
        );
    }
}
