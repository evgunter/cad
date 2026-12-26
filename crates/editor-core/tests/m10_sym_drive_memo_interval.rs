//! **The drive-scoped plain memo** (`geom_core::sym::DriveMemo`): the
//! measurement that sizes it and the pins that keep it honest.
//!
//! A node's plain form is a function of its id and the session's budget
//! alone — the id is a content hash of `(op, payload, kids)` and the
//! plain walk reads no value — so a form computed on one leaf of a
//! drive is the form every other leaf of that drive would build. The
//! rows here are the two things that claim rests on:
//!
//! 1. **The ceiling** (evidence-only): over one drive, the plain forms
//!    computed against the DISTINCT ids they were computed for. The
//!    ratio is the most a memo keyed by the id can remove.
//! 2. **The differential** ([`the_plain_memo_moves_no_decision`]): the
//!    same drive with the memo on and off — every verdict, every leaf
//!    and every decision column identical, and the serialization a byte
//!    comparison rather than a filtered one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the code it measures: the tier itself, the memo, the
// instrument that counts it, the driver that installs it, and the arc
// carrier's construction, whose spelling moves the plate's walk forms.
test_utils::gated_to![
    "crates/geom-core/src/sym.rs",
    "crates/geom-core/src/sym/",
    "crates/editor-core/src/drive.rs",
    "crates/sweep/src/swept.rs",
    "crates/editor-core/tests/fixture/",
    "crates/editor-core/tests/m10_3_r1_probes_interval.rs",
    "crates/editor-core/tests/m10_7_plate.rs",
    "crates/editor-core/tests/m10_derived_frame_tilted_interval.rs",
    "crates/editor-core/src/test_support.rs",
];

use std::collections::BTreeSet;
use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{MemoDial, ProfileDoc};
use geom_core::sym::profile::{start_profile, take_profile};
use geom_core::{SymBudget, SymRules, Tol};

use crate::fixture::on_pool;
use crate::m10_3_r1_probes_interval::{CHAMBER_LEAVES, bounded_chamber};
use crate::m10_7_plate::plate;
use crate::m10_derived_frame_tilted_interval::boss_on_tilted;

// The preamble below — `eps`, `slab`, `the_plate` — is copied from
// `m10_sym_profile_interval` verbatim, so that the two suites' numbers
// are about one document. It is one more instance of the class
// `work/tier/interval-test-preamble-is-copied-across-the-m10-files`
// counts, and that row records this copy and why it was taken over an
// import (an import makes this suite's gated marker name the exporting
// one, and couples the unit's rows to a file they do not depend on).
fn eps() -> f64 {
    Tol::witness().eps()
}

fn slab() -> ProfileDoc {
    bounded_chamber(60.0 * eps(), 30.0 * eps(), 100.0 * eps())
}

/// The two-hole plate at the tolerances `m10_sym_profile_interval`
/// profiles it at, so the two suites' numbers are about one document.
fn the_plate(tol: Tol) -> ProfileDoc {
    plate(5.0e-5, 1.0e-5, tol).0
}

/// **Every leaf's `frozen` column, in receipt order** — the certified
/// leaves then the refused ones, which is the order
/// `ParamBoxVerdict::serialize` writes them in. The one spelling the
/// rows here read the column through (`geom_core::SymCounts::frozen`
/// says what it means).
fn leaf_column(v: &ParamBoxVerdict) -> Vec<u64> {
    v.certified()
        .iter()
        .map(|l| l.decisions.frozen)
        .chain(v.refused().iter().map(|l| l.decisions.frozen))
        .collect()
}

/// The leaf budget the pins drive at — small enough that the row costs
/// seconds rather than the minutes the ceiling rows pay, and large
/// enough that the frontier spreads over several levels, so a premise
/// that only holds for the first leaf reds here.
const PIN_LEAVES: usize = 48;

fn config(max_leaves: usize) -> DriveConfig {
    DriveConfig {
        max_leaves,
        ..DriveConfig::default()
    }
}

/// Prints the hit-rate ceiling of a drive: the plain forms the walk
/// computed, the distinct ids it computed them for, and the ratio.
fn ceiling(label: &str, doc: &ProfileDoc, max_leaves: usize) {
    let tol = Tol::witness();
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    // Sequentially, with the memo OFF: the ceiling is what the tier
    // recomputes without one, so the run that measures it must be the
    // run that does the recomputing. The profile is thread-local, so
    // the sequential schedule is also the only one it sees whole.
    let cfg = DriveConfig {
        memo: editor_core::MemoDial::Off,
        ..config(max_leaves)
    };
    start_profile();
    let t0 = Instant::now();
    let v = drive(doc, &analyzed, &cfg, &editor_core::Stop::default(), tol).unwrap();
    let wall = t0.elapsed();
    let p = take_profile();
    let forms = p.walk(geom_core::sym::profile::Walk::Plain).forms;
    let distinct = p.plain_ids.len() as u64;
    let leaves = p.sessions;
    println!(
        "{label}: leaves {leaves} wall {wall:?} | plain forms {forms} \
         ({:.0} per leaf) | distinct ids {distinct} | ratio {:.1}x | \
         frozen {} | receipt {:?}",
        forms as f64 / leaves.max(1) as f64,
        forms as f64 / distinct.max(1) as f64,
        v.decisions().frozen,
        v.receipt(),
    );
}

/// **The ceiling on the slab** — the M10-3 chamber drive at the row's
/// own leaf budget.
#[test]
#[ignore = "evidence-only: the plain memo's hit-rate ceiling over the slab drive"]
fn plain_memo_ceiling_slab_drive() {
    ceiling("slab", &slab(), CHAMBER_LEAVES);
}

/// **The ceiling on the plate** — the two-hole plate at
/// [`PLATE_WALL_LEAVES`], not at the driver's default: a plate replay
/// is seven times a slab replay, and with the memo off a drive of this
/// document at `DEFAULT_MAX_LEAVES` ran past twenty minutes without
/// finishing on the measuring box.
#[test]
#[ignore = "evidence-only: the plain memo's hit-rate ceiling over the plate drive"]
fn plain_memo_ceiling_plate_drive() {
    let tol = Tol::witness();
    ceiling("plate", &the_plate(tol), PLATE_WALL_LEAVES);
}

/// The two drives of `doc` the differential compares: the memo on and
/// the memo off, sequentially, at `max_leaves`.
fn on_and_off(
    doc: &editor_core::ProfileDoc,
    max_leaves: usize,
) -> (ParamBoxVerdict, ParamBoxVerdict) {
    let tol = Tol::witness();
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let run = |memo: MemoDial| {
        drive(
            doc,
            &analyzed,
            &DriveConfig {
                max_leaves,
                memo,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .unwrap()
    };
    (run(MemoDial::Table), run(MemoDial::Off))
}

/// **The differential: the memo moves no decision.**
///
/// A plain form is a function of the node's content-hashed id, the
/// budget and the tier's dials — so a form the memo hands back is the
/// form the leaf would have built, and every verdict, every leaf and
/// every decision column is what it was. The drive's `frozen` column is
/// the same too, because it is the DISTINCT nodes frozen over the drive
/// in both lanes and a set does not care which leaf reached a node
/// first. That makes the whole serialization — and the content key over
/// it — a byte comparison rather than a filtered one.
///
/// **A LEAF's `frozen` is compared too, unmasked.** The column is that
/// leaf's NEED of the drive's frozen set and not the work it happened
/// to do (`geom_core::SymCounts::frozen`), so a leaf that inherits
/// every form still reports what its own reasoning rested on: the
/// saving the unit is for is in the WALL TIME and in
/// `MemoSize::forms`, not in a receipt column. The mask this row used
/// to compare through is gone with the meaning that needed it.
#[test]
fn the_plain_memo_moves_no_decision() {
    for (label, doc) in [("slab", slab()), ("plate", the_plate(Tol::witness()))] {
        let (on, off) = on_and_off(&doc, PIN_LEAVES);
        assert_eq!(
            on.serialize(),
            off.serialize(),
            "{label}: the drive-scoped plain memo changed the verdict's serialization"
        );
        assert_eq!(on.content_key(), off.content_key(), "{label}: content key");
        assert_eq!(on.receipt(), off.receipt(), "{label}: receipt");
        assert_eq!(
            on.decisions(),
            off.decisions(),
            "{label}: the drive receipt, `frozen` included — the distinct nodes frozen over a \
             drive do not depend on which leaf computed them"
        );
        assert_eq!(
            on.certified().len(),
            off.certified().len(),
            "{label}: certified leaves"
        );
        for (i, (a, b)) in on.certified().iter().zip(off.certified()).enumerate() {
            assert_eq!(a.box_, b.box_, "{label}: certified leaf {i}'s box");
            assert_eq!(
                a.verdict_vector_key, b.verdict_vector_key,
                "{label}: certified leaf {i}'s verdict vector"
            );
            assert_eq!(
                a.results, b.results,
                "{label}: certified leaf {i}'s results"
            );
            assert_eq!(
                a.decisions, b.decisions,
                "{label}: certified leaf {i}'s decision counts, `frozen` included"
            );
        }
        for (i, (a, b)) in on.refused().iter().zip(off.refused()).enumerate() {
            assert_eq!(a.box_, b.box_, "{label}: refused leaf {i}'s box");
            assert_eq!(a.reason, b.reason, "{label}: refused leaf {i}'s reason");
            assert_eq!(
                a.decisions, b.decisions,
                "{label}: refused leaf {i}'s decision counts, `frozen` included"
            );
        }
        // Non-vacuity, both ways: the memo really held the drive's forms,
        // and the leaves really took them — the work the leaves did
        // themselves fell, which is the whole point of the unit and the
        // one thing a memo that silently served nothing would still pass
        // every assertion above with.
        let memo = on.table_size();
        assert!(
            memo.forms > 0,
            "{label}: the memo held no form, so nothing above was a differential"
        );
        assert_eq!(
            off.table_size().forms,
            0,
            "{label}: the dial off must serve no form"
        );
        let own = |v: &ParamBoxVerdict| -> u64 { leaf_column(v).iter().sum() };
        println!(
            "{label}: memo {memo:?} | leaves' own frozen on {} off {} | drive frozen {}",
            own(&on),
            own(&off),
            on.decisions().frozen
        );
        // The leaf column is the SAME column in both lanes, which is
        // the whole of what made it a receipt column: with the memo off
        // a leaf froze every node its reasoning needed itself, so the
        // off lane's reading is that leaf's NEED already, and the on
        // lane — where the root leaf paid for nearly every freeze —
        // must reproduce it. Before SYM-13 the on lane read 0 here on
        // both documents against 50,112 off on the plate.
        assert_eq!(
            (own(&on) > 0, own(&on)),
            (memo.frozen > 0, own(&off)),
            "{label}: the leaves' NEED must be the same with the memo on and off, and \
             non-zero exactly where the drive froze ({} distinct nodes)",
            memo.frozen
        );
        assert_eq!(
            on.decisions().frozen,
            off.decisions().frozen,
            "{label}: both lanes report the same distinct drive column"
        );
    }
}

/// Everything two drives of one document must agree on.
fn assert_same(label: &str, a: &ParamBoxVerdict, b: &ParamBoxVerdict) {
    assert_eq!(a.serialize(), b.serialize(), "{label}: serialization");
    assert_eq!(a.content_key(), b.content_key(), "{label}: content key");
    assert_eq!(a.receipt(), b.receipt(), "{label}: receipt");
    assert_eq!(
        a.decisions(),
        b.decisions(),
        "{label}: the drive receipt, `frozen` included"
    );
    assert_eq!(
        a.certified().len(),
        b.certified().len(),
        "{label}: certified count"
    );
    assert_eq!(
        a.refused().len(),
        b.refused().len(),
        "{label}: refused count"
    );
    for (i, (x, y)) in a.certified().iter().zip(b.certified()).enumerate() {
        assert_eq!(x.box_, y.box_, "{label}: certified {i} box");
        assert_eq!(
            x.verdict_vector_key, y.verdict_vector_key,
            "{label}: certified {i} verdict vector"
        );
        assert_eq!(x.results, y.results, "{label}: certified {i} results");
        assert_eq!(
            x.decisions, y.decisions,
            "{label}: certified {i} decisions, `frozen` included"
        );
    }
    for (i, (x, y)) in a.refused().iter().zip(b.refused()).enumerate() {
        assert_eq!(x.box_, y.box_, "{label}: refused {i} box");
        assert_eq!(x.reason, y.reason, "{label}: refused {i} reason");
        assert_eq!(
            x.decisions, y.decisions,
            "{label}: refused {i} decisions, `frozen` included"
        );
    }
}

/// The leaf budget the FREEZING schedule row drives at. The plate
/// replay is seven times the slab's, and this row pays for three
/// drives, so it is read at the smallest budget that still bisects;
/// the row asserts `frozen` non-zero, so it cannot quietly degrade into
/// the slab's all-zero case.
const FREEZING_LEAVES: usize = 8;

/// The term budget the FREEZING row drives at. With the normal form in
/// lowest terms (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`)
/// the plate freezes nothing at the drive's default budget (its frozen
/// set was 1,044 nodes), so the row reads it at 16 terms, where its
/// forms outgrow the budget again (6 frozen over the eight leaves,
/// measured at the test profile) and the column it is about stays
/// non-zero.
const FREEZING_TERMS: usize = 16;

/// **A FREEZING document, across schedules and the dial** — the gap
/// both reviewers found in the unit's own coverage.
///
/// The M10-3 receipt-identity row drives the SLAB, which freezes
/// nothing at all, so there the one receipt column this unit moved is
/// pinned across schedules only at zero. This row drives the plate at
/// [`FREEZING_TERMS`], whose `frozen` is non-zero there, and asks that the sequential drive, the parallel
/// drive and the memo-off drive be byte-identical with that column
/// non-zero.
#[test]
fn a_freezing_drive_is_identical_across_schedules_and_the_dial() {
    let tol = Tol::witness();
    let doc = the_plate(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let run = |parallel, memo: MemoDial| {
        drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: FREEZING_LEAVES,
                parallel,
                memo,
                symbolic: editor_core::drive::SymbolicDials {
                    max_terms: FREEZING_TERMS,
                    ..editor_core::drive::SymbolicDials::default()
                },
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .unwrap()
    };
    let seq_on = run(false, MemoDial::Table);
    assert!(
        seq_on.decisions().frozen > 0,
        "the row is about the moved column and it must be non-zero here: {:?}",
        seq_on.decisions()
    );
    assert!(seq_on.table_size().forms > 0, "the memo held forms");
    println!(
        "plate at {FREEZING_LEAVES} leaves: {:?} decisions {:?} memo {:?}",
        seq_on.receipt(),
        seq_on.decisions(),
        seq_on.table_size()
    );
    assert_same(
        "plate seq on vs par on",
        &run(true, MemoDial::Table),
        &seq_on,
    );
    assert_same(
        "plate seq on vs seq off",
        &run(false, MemoDial::Off),
        &seq_on,
    );
}

/// **The adversary drives**, and the one place their numbers are
/// written: the gating row below drives all three.
///
/// A drive's level 0 is always ONE box (`drive`'s frontier starts as
/// one and each level's boxes split in two), so a later leaf can only
/// reach a node the earlier levels never published when the leaf DAGs
/// are not subsets of the root's. Cutting the symbolic budget produces
/// exactly that on the slab: the root box's predicates go indeterminate
/// where a narrower box's do not, so the narrower boxes' replays get
/// further and build what the root's never did — and at these budgets
/// what they build FREEZES — not on main since PR 7631 (the row cited
/// at [`RACING`]).
struct Racing {
    label: &'static str,
    leaves: usize,
    terms: usize,
    degree: u32,
    /// Whether this drive certifies any leaf at all. A drive that
    /// refuses every box compares an EMPTY `certified()` list, and the
    /// row says which of its arms is carrying that comparison rather
    /// than leaving it to be assumed.
    certifies: bool,
    /// How many distinct NEEDS its leaves must show — the row's guard
    /// against a column collapsed to one value, as strong as each drive
    /// supports
    /// (`work/boxfinish/the-memo-race-rows-slab-drive-freezes-nothing-since-7631.md`).
    /// Since an edge's wedge is levered at
    /// its faces' extent (`topo::wedge_reach`), every leaf's replay
    /// reads every face's boundary, so the slab's refused leaves all
    /// need one amount whichever door refused them, and a certified
    /// leaf needs the whole frozen set: two values on a drive that
    /// certifies, which each of these does.
    min_distinct: usize,
}

/// Three of them, because one document's leaf partition is one shape:
/// the unit's own race, whose eight leaves certify one; the second
/// reviewer's, whose twelve certify two; and a wider drive that
/// certifies eight. No arm compares an empty `certified()` list.
///
/// All three run at 8 terms and degree 3, the budget at which the
/// decision path's own walks freeze on the slab (204 nodes, the certified
/// leaves needing 108 and the refused 60): a drive that freezes nothing
/// has no column to race, and at 8/4 the slab freezes nothing. On main
/// since PR 7631 they freeze nothing either
/// (`work/boxfinish/the-memo-race-rows-slab-drive-freezes-nothing-since-7631.md`).
const RACING: [Racing; 3] = [
    Racing {
        label: "race",
        leaves: 8,
        terms: 8,
        degree: 3,
        certifies: true,
        min_distinct: 2,
    },
    Racing {
        label: "race (the second reviewer's)",
        leaves: 12,
        terms: 8,
        degree: 3,
        certifies: true,
        min_distinct: 2,
    },
    Racing {
        label: "certifying",
        leaves: 64,
        terms: 8,
        degree: 3,
        certifies: true,
        min_distinct: 2,
    },
];

fn racing_config(r: &Racing, parallel: bool, memo: MemoDial) -> DriveConfig {
    DriveConfig {
        max_leaves: r.leaves,
        parallel,
        memo,
        symbolic: editor_core::drive::SymbolicDials {
            max_terms: r.terms,
            max_degree: r.degree,
            ..editor_core::drive::SymbolicDials::default()
        },
        ..DriveConfig::default()
    }
}

/// **The gating row: every leaf reports ONE column, whatever the
/// schedule and whichever way the memo dial is set.** The column is
/// each leaf's NEED of the drive's frozen set
/// (`geom_core::SymCounts::frozen`), and the drives here are the ones
/// where a leaf's own freezes are not the root leaf's — where the old
/// work-count column could not have passed.
///
/// **What this row gates is AGREEMENT ACROSS LANES, not the column's
/// meaning.** A column that was uniformly wrong — every leaf reading
/// the same wrong number under every schedule — would pass everything
/// here; what pins the meaning is `geom-core`'s `sym_drive_memo` rows
/// at the scalar door (reached twice counted once, built-but-never-
/// asked counted zero, inherited counted all the same, and the
/// unrecorded branch in both orders). The non-vacuity below is against
/// the other failure: a document that quietly stopped freezing, or a
/// column that collapsed to one value for every leaf.
///
/// **What the old column did here.** With `frozen` as the work a leaf
/// happened to do, the `seq off` arm reds DETERMINISTICALLY on every
/// one of these drives — the off lane re-freezes per leaf while the on
/// lane leaves nearly everything to the root leaf. The parallel arms
/// red too, but that is a DRAW and not a reading: which leaf of a level
/// gets to a node first is the schedule's business, and the vector
/// differs from run to run (measured on the first drive here: leaf 1
/// read 369 in one run of four workers and 284 in another, against 0
/// sequentially).
#[test]
fn every_leaf_reports_one_column_under_every_schedule_and_both_dials() {
    // Pinned red: the drives below freeze nothing, so their NEED column is
    // vacuous; every lane comparison still runs
    // (`work/boxfinish/the-memo-race-rows-slab-drive-freezes-nothing-since-7631.md`).
    test_utils::pinned_red::row(
        eps(),
        &test_utils::pinned_red::every_row(),
        "the race row",
        &[VACUOUS_ON_MAIN],
        every_leaf_reports_one_column_under_every_schedule_and_both_dials_row,
    );
}

/// The drives whose NEED column main leaves vacuous (they freeze nothing).
const VACUOUS_ON_MAIN: &str =
    r#"vacuous on ["race", "race (the second reviewer's)", "certifying"]"#;

/// The row [`every_leaf_reports_one_column_under_every_schedule_and_both_dials`]
/// runs, under its pin.
fn every_leaf_reports_one_column_under_every_schedule_and_both_dials_row() {
    let tol = Tol::witness();
    let doc = slab();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let mut vacuous = Vec::new();
    for r in &RACING {
        let run = |parallel, memo: MemoDial| {
            drive(
                &doc,
                &analyzed,
                &racing_config(r, parallel, memo),
                &editor_core::Stop::default(),
                tol,
            )
            .unwrap()
        };
        let seq_on = run(false, MemoDial::Table);
        let base = leaf_column(&seq_on);
        println!(
            "{} slab at {} leaves, budget {}/{}: receipt {:?} | drive frozen {} | \
             leaves' NEED {base:?} | memo {:?}",
            r.label,
            r.leaves,
            r.terms,
            r.degree,
            seq_on.receipt(),
            seq_on.decisions().frozen,
            seq_on.table_size(),
        );
        // Non-vacuity: the document really freezes, the memo really
        // held forms, the leaves do not all need the same amount of the
        // set (the collapse to one value this row guards), and the
        // `certified()` comparison below is about something in the arm
        // that says it is.
        assert!(
            seq_on.table_size().forms > 0,
            "{}: the memo must hold forms: {:?}",
            r.label,
            seq_on.table_size()
        );
        if seq_on.decisions().frozen == 0 {
            vacuous.push(r.label);
        } else {
            assert!(
                base.iter().collect::<BTreeSet<_>>().len() >= r.min_distinct,
                "{}: the leaves must need at least {} different amounts: {base:?}",
                r.label,
                r.min_distinct
            );
        }
        assert_eq!(
            !seq_on.certified().is_empty(),
            r.certifies,
            "{}: the row's certified arm is vacuous unless this drive certifies: {:?}",
            r.label,
            seq_on.receipt()
        );
        for (label, v) in [
            ("par@2 on", on_pool(2, || run(true, MemoDial::Table))),
            ("par@4 on", on_pool(4, || run(true, MemoDial::Table))),
            ("seq off", run(false, MemoDial::Off)),
            ("par@4 off", on_pool(4, || run(true, MemoDial::Off))),
        ] {
            let label = format!("{} {label}", r.label);
            // The column first, because it is what this row is about
            // and a whole-list comparison names the leaf rather than
            // the number.
            assert_eq!(leaf_column(&v), base, "{label}: the leaves' NEED moved");
            // Then the whole leaf lists, on the drives that used to
            // break a whole-list comparison.
            assert_eq!(
                v.certified(),
                seq_on.certified(),
                "{label}: certified leaves"
            );
            assert_eq!(v.refused(), seq_on.refused(), "{label}: refused leaves");
            assert_eq!(v.serialize(), seq_on.serialize(), "{label}: serialization");
            assert_eq!(
                v.content_key(),
                seq_on.content_key(),
                "{label}: content key"
            );
        }
    }
    assert!(vacuous.is_empty(), "vacuous on {vacuous:?}");
}

/// **R2's own end-to-end row, kept whole** — two freezing documents
/// (a boss on a tilted pose read off a cube, and the plate) at
/// the unit's pin budget, driven sequentially, on one, two and four
/// rayon workers, and with the dial off, everything byte-identical.
///
/// `#[ignore]`d for its cost, not its value: at 48 leaves the tilted
/// document alone is ~275 s per drive in the test profile. The numbers
/// R2 measured, and this lane re-took: `frozen` 632 on the tilted
/// document and 1,044 on the plate, identical on every lane above.
#[test]
#[ignore = "evidence-only: two freezing documents across four thread counts and the dial"]
fn a_freezing_drive_is_identical_across_thread_counts_too() {
    let tol = Tol::witness();
    for (label, doc) in [
        ("tilted-derived", boss_on_tilted(1.0e-3, true)),
        ("plate", the_plate(tol)),
    ] {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let run = |parallel, memo: MemoDial| {
            drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: PIN_LEAVES,
                    parallel,
                    memo,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            )
            .unwrap()
        };
        let t0 = Instant::now();
        let seq_on = run(false, MemoDial::Table);
        let on_wall = t0.elapsed();
        let t0 = Instant::now();
        let seq_off = run(false, MemoDial::Off);
        println!(
            "{label} at {PIN_LEAVES} leaves: seq on {on_wall:?} off {:?} | decisions {:?} | \
             memo {:?}",
            t0.elapsed(),
            seq_on.decisions(),
            seq_on.table_size()
        );
        assert!(
            seq_on.decisions().frozen > 0,
            "{label}: frozen is the column"
        );
        assert_same(&format!("{label} seq off"), &seq_off, &seq_on);
        for threads in [1, 2, 4] {
            let par = on_pool(threads, || run(true, MemoDial::Table));
            assert_same(&format!("{label} par@{threads}"), &par, &seq_on);
        }
        let par_off = on_pool(2, || run(true, MemoDial::Off));
        assert_same(&format!("{label} par@2 off"), &par_off, &seq_on);
    }
}

/// **The memo is valid for one budget and one set of dials**, dial by
/// dial.
///
/// The plain walk reads exactly two of the eight — `const_fold` and
/// `early` (`combine`'s `a0`) — and `within` reads the budget, so those
/// three are what a plain form's identity actually depends on. The
/// earlier shape of this row flipped the budget and then ALL eight
/// dials at once, which cannot tell a guard that tracks the two from
/// one that tracks the whole struct (R2 MINOR-4, R1 S2). Each is
/// flipped alone here, including one the plain walk does not read:
/// `accepts` refuses that one too, because it compares the whole
/// `SymRules` CONSERVATIVELY — refusing over a dial the walk ignores
/// costs hits and nothing else, and `DriveMemo::accepts`'s own doc
/// says so.
#[test]
fn a_drive_memo_refuses_a_leaf_it_was_not_made_for() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let rules = SymRules::shipped();
    let memo = geom_core::sym::DriveMemo::new(budget, rules);
    assert!(memo.accepts(budget, rules));

    for (what, other) in [
        (
            "max_terms",
            SymBudget {
                max_terms: 64,
                ..budget
            },
        ),
        (
            "max_degree",
            SymBudget {
                max_degree: 32,
                ..budget
            },
        ),
    ] {
        assert!(
            !memo.accepts(other, rules),
            "a different {what} freezes different nodes, so the forms are different forms"
        );
    }

    // The two the plain walk reads, each alone.
    assert!(
        !memo.accepts(
            budget,
            SymRules {
                const_fold: !rules.const_fold,
                ..rules
            }
        ),
        "`const_fold` decides whether rule A0 folds in the plain walk (`combine`'s `a0`)"
    );
    assert!(
        !memo.accepts(
            budget,
            SymRules {
                early: !rules.early,
                ..rules
            }
        ),
        "`early` decides whether A0 applies in the plain walk or only alongside it"
    );
    // And one it does not read: refused anyway, conservatively.
    assert!(
        !memo.accepts(
            budget,
            SymRules {
                sqrt_square: !rules.sqrt_square,
                ..rules
            }
        ),
        "`sqrt_square` is a rule the PLAIN walk never applies, and the guard still refuses it: \
         it compares the whole `SymRules`, which costs a drive its hits and never a decision"
    );
}

/// **The number** — the slab and the plate driven with the memo on and
/// off, sequentially and in parallel, with the memo's size beside each.
///
/// Evidence-only and `#[ignore]`d, in `m10_sym_profile_interval`'s
/// mould: a wall time is a reading of one box on one day and not a
/// contract the tier makes, so it is re-taken by re-running the row and
/// nothing reds when it moves.
#[test]
#[ignore = "evidence-only: the drive's wall time with the plain memo on and off"]
fn plain_memo_wall_times() {
    let tol = Tol::witness();
    for (label, doc, max_leaves) in [
        ("slab", slab(), CHAMBER_LEAVES),
        ("plate", the_plate(tol), PLATE_WALL_LEAVES),
    ] {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for memo in [MemoDial::Off, MemoDial::Table] {
            for parallel in [false, true] {
                let cfg = DriveConfig {
                    max_leaves,
                    parallel,
                    memo,
                    ..DriveConfig::default()
                };
                let t0 = Instant::now();
                let v = drive(&doc, &analyzed, &cfg, &editor_core::Stop::default(), tol).unwrap();
                println!(
                    "{label} {max_leaves} leaves memo={memo:?} parallel={parallel}: \
                     wall {:?} | receipt {:?} | decisions {:?} | memo {:?}",
                    t0.elapsed(),
                    v.receipt(),
                    v.decisions(),
                    v.table_size(),
                );
            }
        }
    }
}

/// The plate's leaf budget for the wall-time row — the plate replay is
/// seven times the slab's, so the row is read at a budget that costs
/// minutes rather than the driver's default, which on this document is
/// a number no lane has ever driven to.
const PLATE_WALL_LEAVES: usize = 256;

/// **The callgrind target for the memo** — `CAD_SYM_MEMO_DOC`
/// (`slab` | `plate`, default `slab`) driven sequentially to
/// `CAD_SYM_MEMO_LEAVES` leaves (default 8) with the plain memo on
/// unless `CAD_SYM_MEMO=0`, and nothing else in the process.
///
/// `m10_sym_profile_interval::sym_profile_callgrind_replay` measures ONE
/// leaf, where a drive memo is empty and can only cost; this row is the
/// same instrument at the scale the memo exists for, so the number it
/// prints is an instruction count rather than a wall time on a shared
/// box. The command that takes it is in the unit's PR body.
#[test]
#[ignore = "evidence-only: the callgrind target — drives one document, nothing else"]
fn sym_memo_callgrind_drive() {
    let tol = Tol::witness();
    let doc = match std::env::var("CAD_SYM_MEMO_DOC").as_deref() {
        Ok("plate") => the_plate(tol),
        _ => slab(),
    };
    let max_leaves: usize = std::env::var("CAD_SYM_MEMO_LEAVES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let memo = if std::env::var("CAD_SYM_MEMO").as_deref() == Ok("0") {
        MemoDial::Off
    } else {
        MemoDial::Table
    };
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let cfg = DriveConfig {
        max_leaves,
        memo,
        ..DriveConfig::default()
    };
    let t0 = Instant::now();
    let v = drive(&doc, &analyzed, &cfg, &editor_core::Stop::default(), tol).unwrap();
    println!(
        "drive {max_leaves} leaves memo={memo:?}: wall {:?} receipt {:?} decisions {:?} \
         memo {:?}",
        t0.elapsed(),
        v.receipt(),
        v.decisions(),
        v.table_size()
    );
}

/// **The probe that looks for a RACE**: a drive where two leaves of one
/// level reach a freezing node no earlier level published, so that the
/// leaves' own `frozen` column records which of them got there first.
///
/// Env-driven so that a candidate is a run and not a build:
/// `CAD_NEED_DOC` (`slab` | `plate` | `tilted`), `CAD_NEED_LEAVES`,
/// `CAD_NEED_TERMS` and `CAD_NEED_DEGREE` (the symbolic budget, the
/// dials a tight setting freezes the whole document through),
/// `CAD_NEED_THREADS` (a comma list of rayon widths). Prints each
/// leaf's own column where it is non-zero, the drive's column beside
/// it, and whether the whole leaf LISTS agree across the schedules.
#[test]
#[ignore = "evidence-only: hunts a drive whose leaves race for a freezing node"]
fn the_leaf_column_across_schedules_probe() {
    let tol = Tol::witness();
    let doc = match std::env::var("CAD_NEED_DOC").as_deref() {
        Ok("plate") => the_plate(tol),
        Ok("tilted") => boss_on_tilted(1.0e-3, true),
        _ => slab(),
    };
    let env = |k: &str, d: usize| -> usize {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    // Defaulted to the first adversary the gating row drives, so the
    // probe and the row are one spelling of it rather than two.
    let max_leaves = env("CAD_NEED_LEAVES", RACING[0].leaves);
    let dials = editor_core::drive::SymbolicDials {
        max_terms: env("CAD_NEED_TERMS", RACING[0].terms),
        max_degree: env("CAD_NEED_DEGREE", RACING[0].degree as usize) as u32,
        ..editor_core::drive::SymbolicDials::default()
    };
    let threads: Vec<usize> = std::env::var("CAD_NEED_THREADS")
        .unwrap_or_else(|_| "2,4".to_owned())
        .split(',')
        .filter_map(|t| t.parse().ok())
        .collect();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let run = |parallel, memo: MemoDial| {
        drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves,
                parallel,
                memo,
                symbolic: dials,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .unwrap()
    };
    let own = leaf_column;
    let report = |label: &str, v: &ParamBoxVerdict, base: Option<&ParamBoxVerdict>| {
        let o = own(v);
        let nz: Vec<(usize, u64)> = o
            .iter()
            .enumerate()
            .filter(|&(_, &f)| f != 0)
            .map(|(i, &f)| (i, f))
            .collect();
        println!(
            "{label}: receipt {:?} | drive frozen {} | leaves' own sum {} over {} leaves, \
             {} non-zero {:?} | memo {:?}",
            v.receipt(),
            v.decisions().frozen,
            o.iter().sum::<u64>(),
            o.len(),
            nz.len(),
            &nz[..nz.len().min(12)],
            v.table_size(),
        );
        if let Some(b) = base {
            println!(
                "  vs base: certified lists equal {} | refused lists equal {} | \
                 serialize equal {} | drive decisions equal {}",
                v.certified() == b.certified(),
                v.refused() == b.refused(),
                v.serialize() == b.serialize(),
                v.decisions() == b.decisions(),
            );
        }
    };
    println!(
        "doc={:?} leaves={max_leaves} dials={dials:?}",
        std::env::var("CAD_NEED_DOC")
    );
    let seq = run(false, MemoDial::Table);
    report("seq on", &seq, None);
    for t in &threads {
        let par = on_pool(*t, || run(true, MemoDial::Table));
        report(&format!("par@{t} on"), &par, Some(&seq));
    }
    let off = run(false, MemoDial::Off);
    report("seq off", &off, Some(&seq));
}
