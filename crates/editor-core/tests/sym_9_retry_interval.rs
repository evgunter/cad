//! **SYM-9's measurement: where the refusals are, and what a retry
//! recovers** — the two Phase 1 tables of
//! `work/sym/coefficient-ring-width-is-not-monotone-in-reach`'s unit,
//! taken at the nominal on five of the six measured documents (R2's
//! rounded pad does not return a nominal replay on a four-core box:
//! `work/sym/the-pads-nominal-replay-is-not-takeable-on-a-four-core-box`;
//! the leaf instrument in `m10_10_evidence_interval` takes it).
//!
//! The instrument is the RETRY LADDER itself (`geom_core::sym::SymRetry`)
//! at its dials, not a reverted patch, and the reason is what a ladder
//! is: a retry is asked only where every rung of the first attempt has
//! already declined, so the first attempt's answers are identical with
//! the ladder installed and without it, and the difference between two
//! replays IS "what the retry recovers", per decision, with nothing to
//! subtract. A whole-tier re-run at a wider ring cannot answer the same
//! question — it moves the FIRST attempt, which is the non-monotonicity
//! this unit's item records.
//!
//! **One row here GATES** — [`sym_9_the_drive_writes_the_ladders_receipt`],
//! which drives one whole-box leaf of the rounded pad at the drive's
//! default dials and reads both receipts' ladder clauses against the
//! same leaf without the ladder. A second row replayed the five
//! measured documents at their nominals with and without the ladder;
//! the ladder is asked nothing on any of them now (the bracket's trade,
//! the one it took back, is gone:
//! `work/sym/the-bracket-proves-fewer-and-freezes-more-with-the-radius-stored-as-decided.md`),
//! so that row asserted nothing by its subject and is removed. The
//! row is `gated_to!` the tier, its dials and its
//! document's fixture doors, so a change elsewhere does not pay it. The
//! rest are `#[ignore]`d evidence probes that print and assert nothing
//! a gate could read ([[test-suite-cost]]). Run one document's evidence:
//!
//! ```sh
//! CAD_SYM_9_DOC=r2_link cargo test -p editor-core \
//!   --features interval,geom-core/sym-profile-testing --test all -- \
//!   sym_9_retry_interval:: --ignored --nocapture
//! ```
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the ladder and to the documents it is measured on: the tier
// and its rules, the drive's retry dial, the leaf lane that carries it, the
// fixture doors the two documents that gain from it are built through, and
// the arc carrier's construction, whose spelling moves the link's row.
test_utils::gated_to![
    "crates/geom-core/src/sym.rs",
    "crates/geom-core/src/sym/",
    "crates/editor-core/src/drive.rs",
    "crates/editor-core/src/eval/mod.rs",
    "crates/sweep/src/swept.rs",
    "crates/editor-core/tests/m10_7_r2_probes_interval.rs",
    "crates/editor-core/tests/m10_8_arc_family_interval.rs",
    "crates/editor-core/tests/m10_8_harness.rs",
    "crates/editor-core/tests/m10_9_r2_probes_interval.rs",
];

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, ProfileDoc};
use geom_core::sym::report::{
    DecisionShape, ShapeOutcome, name_param, start_shape_report, take_shape_report,
};
use geom_core::sym::{SymRetry, with_session_retry};
use geom_core::{SymBudget, SymCounts, SymRules, Tol};

use crate::m10_8_harness::{nominal_box, split};

fn budget() -> SymBudget {
    SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    }
}

/// **The retry SHAPES Phase 1 measures**, each as the ladder that
/// offers exactly it — the spec's two, plus amendment A1's two, plus
/// the rule-by-rule kept-atom shapes.
///
fn shapes() -> Vec<(&'static str, SymRetry)> {
    let all = SymRules::all();
    let without = |f: fn(&mut SymRules)| {
        let mut m = all;
        f(&mut m);
        SymRetry {
            without: [Some(m), None],
            ..SymRetry::none()
        }
    };
    vec![
        (
            "ring_512",
            SymRetry {
                bits: Some(512),
                ..SymRetry::none()
            },
        ),
        (
            "ring_1024",
            SymRetry {
                bits: Some(1024),
                ..SymRetry::none()
            },
        ),
        ("no_abs_square", without(|m| m.abs_square = false)),
        ("no_root_magnitude", without(|m| m.root_magnitude = false)),
        ("no_rule_a", without(|m| m.sqrt_square = false)),
        ("no_rule_f", without(|m| m.manifest_sign = false)),
        ("no_rule_g", without(|m| m.canonical_root = false)),
        // **The two that recover, together** — rule A off (the
        // bracket's six) and rule G off (the link's twelve) in ONE
        // kept-atom attempt: the joint mask, measured beside the two
        // single ones to say whether one attempt can carry both.
        (
            "no_rule_a_g",
            without(|m| {
                m.sqrt_square = false;
                m.canonical_root = false;
            }),
        ),
        // **The measured ladder** (`geom_core::SymRetry::kept_atom`),
        // and the same two masks in the other order — the order is a
        // cost, paid on every refusal the first mask does not close.
        ("kept_atom_ladder", SymRetry::kept_atom()),
        (
            "kept_atom_reversed",
            SymRetry {
                without: [
                    SymRetry::kept_atom().without[1],
                    SymRetry::kept_atom().without[0],
                ],
                ..SymRetry::kept_atom()
            },
        ),
        // The measured ladder with a 512-bit ring attempt behind it.
        (
            "kept_atom_then_512",
            SymRetry {
                bits: Some(512),
                ..SymRetry::kept_atom()
            },
        ),
    ]
}

/// The named study `CAD_SYM_9_DOC` selects, from
/// `m10_10_evidence_interval`'s index (default the plate), at the scale
/// `CAD_SYM_9_SCALE` names (default 1).
fn document_from_env(tol: Tol) -> (String, ProfileDoc) {
    let name = std::env::var("CAD_SYM_9_DOC").unwrap_or_else(|_| "two_hole_plate".into());
    let scale: f64 = std::env::var("CAD_SYM_9_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);
    let doc = document(&name, scale, tol);
    (name, doc)
}

/// One named study at one scale — the index the rows here share, the
/// same eight `m10_10_evidence_interval` carries.
fn document(name: &str, scale: f64, tol: Tol) -> ProfileDoc {
    match name {
        "two_hole_plate" => crate::m10_7_plate::plate(5.0e-5 * scale, 1.0e-5 * scale, tol).0,
        "r2_filleted_bracket" => crate::m10_7_r2_probes_interval::bracket(scale, tol).0,
        "r1_annulus" => crate::m10_8_r1_probes_interval::annulus(scale, tol).0,
        "r2_rounded_pad" => crate::m10_8_r2_probes_interval::pad(scale, tol).0,
        "r2_link" => crate::m10_9_r2_probes_interval::link(scale, tol).0,
        "r1_segment_boss" => crate::m10_10_r1_probes_interval::segment_boss(scale, tol).0,
        "r2_d_tab_literal" => crate::m10_10_r2_probes_interval::d_tab(scale, false, tol).0,
        "r2_d_tab_parameter" => crate::m10_10_r2_probes_interval::d_tab(scale, true, tol).0,
        other => panic!("no document {other:?}"),
    }
}

/// One replay at `Sym<Interval>` over `box_` with `retry`'s ladder
/// installed, the shape report on when `report` is.
///
/// The gating row runs with the report off: it reads the receipt and
/// nothing else, and the report renders the plain and early forms of
/// every blocked residual. The evidence rows run with it on unless
/// `CAD_SYM_9_NO_REPORT` is set — the door for R2's rounded pad, whose
/// report the unit's dispatch recorded as exhausting a four-core box's
/// memory (this lane's own two pad runs did not return a first replay
/// with the report on or off:
/// `work/sym/the-pads-nominal-replay-is-not-takeable-on-a-four-core-box`).
/// The counts are the same either way: the report is a recorder, the
/// receipt is the session's own.
fn replay(
    doc: &ProfileDoc,
    box_: &ParamBox,
    retry: SymRetry,
    report: bool,
    tol: Tol,
) -> (Vec<DecisionShape>, SymCounts) {
    replay_at(doc, box_, retry, report, budget(), tol)
}

/// [`replay`] under `budget`.
fn replay_at(
    doc: &ProfileDoc,
    box_: &ParamBox,
    retry: SymRetry,
    report: bool,
    budget: SymBudget,
    tol: Tol,
) -> (Vec<DecisionShape>, SymCounts) {
    for name in box_.axes().keys() {
        name_param(
            geom_core::ParamSymbol::new(name.0.digest()),
            &editor_core::test_support::var_text(&doc.spoken_var(*name)),
        );
    }
    let opts = EvalOptions {
        param_box: Some(Arc::new(box_.clone())),
        ..EvalOptions::default()
    };
    if report {
        start_shape_report();
    }
    let (_, counts) = with_session_retry(budget, SymRules::shipped(), retry, || {
        let ev: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
            evaluate(doc, None, &CancelToken::new(), &opts, tol);
        ev.order.iter().for_each(|id| {
            if let Some(e) = crate::fixture::own_failure(&ev, *id) {
                println!("   (node {} refused — {})", id.0, e.kind);
            }
        });
    });
    (
        if report {
            take_shape_report()
        } else {
            Vec::new()
        },
        counts,
    )
}

/// Whether an evidence row renders the shape report
/// (`CAD_SYM_9_NO_REPORT` unset).
fn reported() -> bool {
    std::env::var("CAD_SYM_9_NO_REPORT").is_err()
}

/// The receipt's two decision columns, in the split's order — the
/// same totals [`totals`] sums out of the shape report, from the
/// session's own counts, so a replay with the report off still prints
/// them.
fn receipt(c: &SymCounts) -> [u64; 2] {
    [c.symbolic, c.numeric]
}

/// The document's whole per-predicate split, as one printable line per
/// predicate, and its totals.
fn totals(shapes: &[DecisionShape]) -> [u64; 2] {
    let mut out = [0; 2];
    for row in split(shapes).values() {
        for (a, b) in out.iter_mut().zip(row) {
            *a += b;
        }
    }
    out
}

/// **The `numeric` column, taken apart** — `Definite` (the numeric
/// channel certified a non-zero sign and the tier was never asked),
/// `NumericZero` (zero inside the band, the tier asked and declined),
/// `Indeterminate` (the band could not classify, the tier asked and
/// declined) and `Invalid` (a domain violation, the tier never asked).
///
/// It is the split the retry ladder's subject needs: a retry can only
/// reach a decision the tier was ASKED, so the middle two columns are
/// the population and the outer two are not.
fn asked(shapes: &[DecisionShape]) -> [u64; 4] {
    let mut out = [0; 4];
    for s in shapes {
        match s.outcome {
            ShapeOutcome::Definite(_) => out[0] += 1,
            ShapeOutcome::NumericZero => out[1] += 1,
            ShapeOutcome::Indeterminate => out[2] += 1,
            ShapeOutcome::Invalid => out[3] += 1,
            _ => {}
        }
    }
    out
}

/// **PHASE 1, TABLE 1 — where the refusals are**: the rung and attempt
/// that answered every decision of one document at its nominal, and for
/// the decisions every rung refused, the freeze causes their own walks
/// made.
///
/// The profile is `geom_core::sym::profile`, behind the test-only
/// `sym-profile-testing` feature this crate's dev-dependency edge on
/// `geom-core` turns on unconditionally — so the attribution is here
/// in every test build and nowhere in a shipped one.
#[test]
#[ignore = "evidence-only: the rung funnel and the freeze causes of one document's refusals"]
fn sym_9_where_the_refusals_are() {
    let tol = Tol::witness();
    let (name, doc) = document_from_env(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = nominal_box(&analyzed);
    geom_core::sym::profile::start_profile();
    let (shapes, counts) = replay(&doc, &box_, SymRetry::none(), reported(), tol);
    println!("== {name} at the nominal, the shipped tier, no ladder");
    println!(
        "   totals (symbolic/numeric) {:?} (report {:?})",
        receipt(&counts),
        totals(&shapes)
    );
    println!("   receipt {counts:?}");
    println!(
        "   the numeric column (definite/numeric-zero/indeterminate/invalid) {:?}",
        asked(&shapes)
    );
    for (pred, row) in &split(&shapes) {
        println!("   {pred:<34} {row:?}");
    }
    let p = geom_core::sym::profile::take_profile();
    println!("-- the rung funnel");
    print!("{}", p.rung_table());
}

/// **PHASE 1, TABLE 2 — what each retry recovers, and what it costs**:
/// one document at its nominal, replayed once with no ladder and once
/// per shape of [`shapes`], with the per-predicate split, the `retried`
/// column and the wall time of each.
///
/// The recovery is read as a DIFFERENCE and that is exact: a retry is
/// asked only into the first attempt's silence, so `numeric` can only
/// fall and every other column can only rise, decision for decision.
#[test]
#[ignore = "evidence-only: what each retry shape recovers on one document, and its cost"]
fn sym_9_what_each_retry_recovers() {
    let tol = Tol::witness();
    let (name, doc) = document_from_env(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = nominal_box(&analyzed);
    let t0 = Instant::now();
    // The profile is installed on EVERY replay here, the base included,
    // so its hooks cost both sides of each ratio alike; what it is read
    // for is `retry_forms`, the retry memos' size.
    geom_core::sym::profile::start_profile();
    let (base_shapes, base_counts) = replay(&doc, &box_, SymRetry::none(), reported(), tol);
    let dag = geom_core::sym::profile::take_profile().nodes;
    let base_time = t0.elapsed();
    let base = split(&base_shapes);
    println!("== {name} at the nominal");
    println!(
        "   no ladder: totals {:?}  retried {}  {:?}",
        receipt(&base_counts),
        base_counts.retried,
        base_time
    );
    println!(
        "   the numeric column (definite/numeric-zero/indeterminate/invalid) {:?}",
        asked(&base_shapes)
    );
    // `CAD_SYM_9_SHAPES` names a comma-separated subset of [`shapes`].
    let only = std::env::var("CAD_SYM_9_SHAPES").ok();
    for (label, retry) in shapes() {
        if only
            .as_deref()
            .is_some_and(|l| !l.split(',').any(|n| n.trim() == label))
        {
            continue;
        }
        let t0 = Instant::now();
        geom_core::sym::profile::start_profile();
        let (shapes, counts) = replay(&doc, &box_, retry, reported(), tol);
        let held = geom_core::sym::profile::take_profile().retry_forms;
        let dt = t0.elapsed();
        let table = split(&shapes);
        let moved: BTreeMap<geom_core::Predicate, ([u64; 2], [u64; 2])> = table
            .iter()
            .filter(|(p, row)| base.get(*p).is_none_or(|b| b != *row))
            .map(|(p, row)| (*p, (*base.get(p).unwrap_or(&[0; 2]), *row)))
            .collect();
        println!(
            "   {label:<18} totals {:?}  retried {}  {:?} ({:.2}x)  retry memos {held:?} (DAG {dag})",
            receipt(&counts),
            counts.retried,
            dt,
            dt.as_secs_f64() / base_time.as_secs_f64().max(f64::MIN_POSITIVE)
        );
        for (pred, (was, now)) in &moved {
            println!("      {pred:<32} {was:?} -> {now:?}");
        }
    }
}

/// **The DRIVE carries the ladder, and its receipt says so**: one
/// whole-box leaf of R2's rounded pad, its first straight leg spelled
/// as an angle and a length
/// (`m10_8_r2_probes_interval::pad_first_leg_by_angle`), at `1e1·ε`
/// under `SymbolicDials::default()` — the shipped ladder, through the
/// drive's own door (`sym::with_session_memo_retry`, with the drive's
/// plain memo installed) — against the same leaf with
/// `SymRetry::none()`, both at [`LADDER_TERMS`]: with the normal form in
/// lowest terms the leaf retries nothing at the drive's default budget
/// (1517 theorems, `retried` 0), and at 64 terms its forms outgrow the
/// budget and the ladder retries.
///
/// Both leaves certify and take the same decisions, and the shipped
/// receipt is the bare one with each retry moved from `numeric` to
/// `symbolic`. The goldening line carries `retried=N` after the
/// discharge columns, and the human form names the discharges a second
/// attempt reached, exactly when the ladder retried something; the bare
/// drive writes neither. It is the heaviest leaf here: this row costs
/// minutes in a debug build.
/// The term budget [`sym_9_the_drive_writes_the_ladders_receipt`]
/// reads the pad's leaf at, where its forms outgrow the budget and the
/// ladder retries.
const LADDER_TERMS: usize = 64;

/// What the shipped ladder's leaf proves at [`LADDER_TERMS`] (4 of
/// them retried).
const LADDER_THEOREMS: u64 = 3034;

#[test]
fn sym_9_the_drive_writes_the_ladders_receipt() {
    let tol = Tol::witness();
    let doc = crate::m10_8_r2_probes_interval::pad_first_leg_by_angle(1.0e1 * tol.eps(), tol).0;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let at = |dials: editor_core::drive::SymbolicDials| editor_core::drive::SymbolicDials {
        max_terms: LADDER_TERMS,
        ..dials
    };
    let run = |symbolic: editor_core::drive::SymbolicDials| {
        editor_core::drive::drive(
            &doc,
            &analyzed,
            &editor_core::drive::DriveConfig {
                max_depth: 0,
                max_leaves: 1,
                symbolic,
                ..editor_core::drive::DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the pad drives")
    };
    let shipped = run(at(editor_core::drive::SymbolicDials::default()));
    let bare = run(at(editor_core::drive::SymbolicDials {
        retry: SymRetry::none(),
        ..editor_core::drive::SymbolicDials::default()
    }));
    let (line, human) = (
        shipped.serialize(),
        shipped.render(&doc, &analyzed).to_string(),
    );
    println!("{line}\n{human}");
    assert_eq!(shipped.receipt().certified, 1, "the leaf certifies whole");
    assert_eq!(
        bare.receipt().certified,
        1,
        "with the ladder and without it"
    );
    let (d, b) = (shipped.decisions(), bare.decisions());
    assert!(
        d.symbolic > 0,
        "the tier proves something on the leaf: {d:?}"
    );
    assert_eq!(b.retried, 0, "no ladder, nothing retried");
    assert!(
        d.retried > 0,
        "the ladder retries at {LADDER_TERMS} terms: {d:?}"
    );
    assert_eq!(
        [d.symbolic, d.numeric],
        [b.symbolic + d.retried, b.numeric - d.retried],
        "the shipped receipt is the bare one with each retry moved from numeric to symbolic"
    );
    // The witness of an open defect, not a baseline: rule H loses two of
    // this leaf's `carrier_on_surface` decisions to a coefficient freeze
    // (`work/sym/rule-h-loses-two-pad-decisions-to-a-coefficient-freeze.md`),
    // and no general claim can see such a loss, since the tier is not
    // monotone in its rules. The loss shows in `symbolic`, so that column
    // is pinned; `numeric` is not, and moves with decisions the tier
    // never proved. At the drive's default budget the leaf needs no
    // ladder (`retried` 0), so the row reads it at [`LADDER_TERMS`],
    // where it proves 1542, 5 of them through the ladder's rule-G rung.
    // 1542 -> 1566 on main by 2026-12-19, by a merge not yet named: main
    // at `eb7d6574d6` reads 1566 (`retried` 5, `frozen` 46), and the
    // line-pair unit (`profile::Stride`) moves it by 0; it moves only
    // `frozen`, which no column pins, 46 -> 104
    // (`work/green/main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436.md`).
    // Main moved it again, to 1630 at `8c379f2334` (2026-12-20, probe run
    // 50657843061; `numeric` 1863 -> 2455), the merge unnamed. The tangent
    // touch's identity (PR 9656) adds 8: the pad's eight fillet seams,
    // each touch an enclosure within `±4.0e-13` that was decided at
    // `Interval` outside this tally, are decided at `Sym` and proved
    // `Zero` by the tier, and some of its forms freeze on the way
    // (`frozen` 104 -> 108, measured with the identity on and off); no
    // verdict moves.
    // Main at `9d5bc579cf` reads 1598, the fall from 1638 unnamed and that
    // row's. The pad's two extrudes state no slide, so nothing asks whether
    // they lean.
    // Seven are gone where a line × arc pair of the pad's profile is shown
    // clear before it is asked how the carriers meet (`profile::seg`'s
    // `line_arc`): the spans that were proved there are not asked, and what
    // shows the pair clear is an inequality, read and not proved. The leaf
    // takes as many decisions as before: 1598 -> 1591.
    // Then the pad's two extrudes finish at their own nodes, asking each
    // edge's certification again and the checks past it: 1591 -> 3200,
    // `retried` 4. An edge that is a row of both its walls' charts is stored
    // and certified as that row (PR 10868, and main's since): 1591 -> 1552
    // without the finishes, and 3200 -> 3034 with them.
    // Once that row closes, this pin narrows to the general form above.
    assert_eq!(
        d.symbolic, LADDER_THEOREMS,
        "the shipped ladder's leaf proves {LADDER_THEOREMS} theorems at {LADDER_TERMS} terms: {d:?}"
    );
    let retried = d.retried > 0;
    assert_eq!(
        line.contains(&format!("retried={}", d.retried)),
        retried,
        "the ladder's column is written exactly when it retried: {line}"
    );
    assert_eq!(
        human.contains("second attempt"),
        retried,
        "the human form names the second attempt exactly when it reached one: {human}"
    );
    assert!(
        !bare.serialize().contains("retried="),
        "no ladder, no column"
    );
    assert!(
        !bare
            .render(&doc, &analyzed)
            .to_string()
            .contains("second attempt")
    );
}

/// The ladder's rule-G attempt alone, and its rule-A attempt alone.
fn rungs() -> [SymRetry; 2] {
    [0, 1].map(|keep: usize| {
        let mut r = SymRetry::kept_atom();
        r.without[1 - keep] = None;
        r
    })
}

/// Per predicate, the decisions `run` proves that `none` leaves numeric.
fn gained(none: &[DecisionShape], run: &[DecisionShape]) -> BTreeMap<geom_core::Predicate, u64> {
    assert_eq!(
        run.len(),
        none.len(),
        "every setting takes the same decisions"
    );
    let mut by = BTreeMap::new();
    for (a, b) in none.iter().zip(run) {
        assert_eq!(a.predicate, b.predicate, "the decisions in one order");
        if a.outcome != ShapeOutcome::Symbolic && b.outcome == ShapeOutcome::Symbolic {
            *by.entry(b.predicate).or_default() += 1;
        }
    }
    by
}

/// **The rule-G rung closes the pad's decisions past a freeze.** The
/// pad of [`sym_9_the_drive_writes_the_ladders_receipt`], its
/// whole-box leaf replayed at [`LADDER_TERMS`] with no ladder, with the
/// ladder's rule-G attempt alone, with its rule-A attempt alone, and
/// with the shipped ladder. The rule-G attempt closes the decisions
/// pinned here and the rule-A attempt nothing; the shipped ladder closes
/// what the rule-G attempt does. Each decision the rung closes is one
/// the first attempt left numeric with a node FROZEN on its walk: the
/// ladder takes it back by getting past the freeze, not by a
/// registered fact. At the drive's default budget no rung closes
/// anything on the pad or the bracket
/// ([`sym_9_the_brackets_leaf_needs_no_rung`]), so the rung has its row
/// at this budget.
///
/// Mutant: a rule-G attempt whose rules are the first attempt's is the
/// same attempt and is not walked ([`SymRetry::attempts`]), so it closes
/// nothing and the first assertion is red.
#[test]
fn sym_9_the_rule_g_rung_closes_the_pads_frozen_decisions() {
    let tol = Tol::witness();
    let doc = crate::m10_8_r2_probes_interval::pad_first_leg_by_angle(1.0e1 * tol.eps(), tol).0;
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    geom_core::sym::report::explain_depth(40);
    let ladder_budget = SymBudget {
        max_terms: LADDER_TERMS,
        ..budget()
    };
    let [rule_g, rule_a] = rungs();
    let settings = [SymRetry::none(), rule_g, rule_a, SymRetry::kept_atom()];
    let [none, rule_g, rule_a, shipped] =
        settings.map(|retry| replay_at(&doc, &root, retry, true, ladder_budget, tol).0);
    let closed = |run: &[DecisionShape]| -> Vec<bool> {
        run.iter()
            .map(|s| s.outcome == ShapeOutcome::Symbolic)
            .collect()
    };
    println!(
        "PROBE rule_g {:?} rule_a {:?} shipped {:?}",
        gained(&none, &rule_g),
        gained(&none, &rule_a),
        gained(&none, &shipped)
    );
    assert_eq!(
        gained(&none, &rule_g),
        BTreeMap::from(PAD_RULE_G_CLOSES),
        "what the rule-G attempt closes on the pad's leaf"
    );
    assert!(
        gained(&none, &rule_a).is_empty(),
        "the rule-A attempt closes nothing on the pad: {:?}",
        gained(&none, &rule_a)
    );
    assert_eq!(
        closed(&shipped),
        closed(&rule_g),
        "the shipped ladder closes what its rule-G attempt does"
    );
    for (i, (a, b)) in none.iter().zip(&rule_g).enumerate() {
        if a.outcome != ShapeOutcome::Symbolic && b.outcome == ShapeOutcome::Symbolic {
            let explain = a.explain.as_deref().unwrap_or("");
            assert!(
                explain.contains("FROZEN"),
                "decision {i} ({}) froze nothing with no ladder: {explain}",
                a.predicate
            );
        }
    }
}

/// What the rule-G attempt closes on the pad's leaf at [`LADDER_TERMS`].
/// It closed a `profile::Gate::ArcSpan` too, which is no longer asked: its line
/// × arc pair is shown clear first (`profile::seg`'s `line_arc`). Of the twelve
/// arc spans still asked, ten are proved with no rung and two are numbers with
/// or without one.
const PAD_RULE_G_CLOSES: [(geom_core::Predicate, u64); 1] =
    [(geom_brep::CertifyRead::MappedSource.erased(), 4)];

/// **The bracket's leaf needs no rung.** R2's filleted bracket at
/// `1e1·ε`, its whole-box leaf replayed with no ladder, with each rung
/// alone, and with the shipped ladder, at the drive's default budget and
/// at [`LADDER_TERMS`]: every setting reads the same counts, pinned. Its
/// line×line fillets record the radials their tangent points are built
/// by, so no fillet margin freezes for a rung to take back; what it
/// freezes (the `frozen` column) is in decisions no rung closes.
#[test]
fn sym_9_the_brackets_leaf_needs_no_rung() {
    let tol = Tol::witness();
    let doc = crate::m10_7_r2_probes_interval::bracket(1.0e1 * tol.eps(), tol).0;
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let [rule_g, rule_a] = rungs();
    for (terms, want) in bracket_leaf(tol) {
        let at = SymBudget {
            max_terms: terms,
            ..budget()
        };
        for retry in [SymRetry::none(), rule_g, rule_a, SymRetry::kept_atom()] {
            let counts = replay_at(&doc, &root, retry, false, at, tol).1;
            assert_eq!(
                [
                    counts.symbolic,
                    counts.numeric,
                    counts.retried,
                    counts.frozen
                ],
                want,
                "the bracket's leaf at {terms} terms under {retry:?}"
            );
        }
    }
}

/// The bracket's leaf at the drive's default budget and at
/// [`LADDER_TERMS`]: `[symbolic, numeric, retried, frozen]`. Main at
/// `eb7d6574d6` reads both entries so (from `[1399, 1557, 0, 4]` and
/// `[1397, 1559, 0, 20]`), by a merge not yet named, and the line-pair
/// unit moves neither (the `sym_9` row in `work/green/`, as above).
/// Main at `8c379f2334` reads `[1435, 2166, 0, 4]` at the default budget
/// (probe run 50657843061), the merge unnamed. The tangent touch's
/// identity (PR 9656) adds the bracket's two fillet seams to `symbolic`
/// at both budgets (each touch was decided at `Interval`, outside this
/// tally, and is now proved `Zero` at `Sym`), and at [`LADDER_TERMS`]
/// one of its forms freezes on the way (`frozen` 20 -> 21); no verdict
/// moves. 86 of `numeric` are the stored extent's reading
/// (`SessionBoxRead::StoredReach`), one for each edge certified, at every
/// ε; what else moved since is `work/green/`'s `sym_9` row's.
/// An extrude that states no slide is not asked whether it leans. The screens
/// of the profile's line × arc pairs, read before how the carriers meet
/// (`profile::seg`'s `line_arc`), add 2 to `symbolic` and 4 to `numeric`.
/// Each of its extrudes then finishes at its own node at this scalar:
/// `[1459, 2272, 0, 4]` -> `[2916, 5215, 0, 4]` at the default budget,
/// and `[1457, 2274, 0, 20]` -> `[2914, 5217, 0, 52]` at [`LADDER_TERMS`].
/// An edge that is a row of both its walls' charts is stored and certified
/// as that row (PR 10868, and main's since): `[2965, 4767, 0, 4]` and
/// `[2963, 4769, 0, 52]`, where without the finishes the default budget
/// reads `[1481, 2044, 0, 4]`.
///
/// At ε 1e-6, and not at 1e-9 or the least ε, one more edge is read against a
/// face's disc (`geom_brep::EdgeFacePose::Disc`) and two more points against
/// a face (`topo::SolidPointRead::RootOffFace`): with what those ask, 24
/// numeric readings more, and two more that freeze, or four at
/// [`LADDER_TERMS`].
fn bracket_leaf(tol: Tol) -> [(usize, [u64; 4]); 2] {
    let (more, froze) = if tol.eps() < 1e-6 { (0, 0) } else { (24, 2) };
    [
        (DEFAULT_SYM_MAX_TERMS, [2965, 4767 + more, 0, 4 + froze]),
        (LADDER_TERMS, [2963, 4769 + more, 0, 52 + 2 * froze]),
    ]
}
