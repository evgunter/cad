//! M4 PR 6 spec D6.2 — the ε-change diff CI row (goldened), the
//! first REAL two-ε diff (discharging PR 4 review Finding 6's wait).
//!
//! One process hosts ONE ε (`geom_core::Tolerance` commits once —
//! spec D4's standing constraint), so the two runs of a SetTolerance
//! audit can never share an address space. The audit's shape is
//! therefore persist-grade BY CONSTRUCTION: each run evaluates in its
//! own process, serializes its verdict populations
//! ([`editor_core::resolve::verdict_summary`]), and the report comes from
//! [`editor_core::resolve::diff_summaries`], which reports where each
//! predicate's sign counts moved.
//!
//! The fixture is margin-thin by design: a profile segment with
//! sagitta 7.5e-7 (bulge 1.5e-6 on a unit chord). At ε = 1e-9 the
//! `profile::Gate::SegmentStraightness` predicate decides POSITIVE (a real arc); at
//! ε = 1e-4 it decides ZERO (straight). Both ε values keep the margin
//! far outside the escalation band (K = 10), so both runs stay Ok;
//! the report — the exact net shifts plus the arc→straight branch's
//! reshaped decision structure as loud divergence rows — is goldened
//! below, field by field.
//!
//! The sagitta sits 25% inside ε = 1e-6 rather than on it, so the suite's
//! own ε = 1e-6 row reads the fixture as a line with room to spare. At
//! sagitta 1e-6 (bulge 2e-6) that row read the margin exactly at the
//! band's edge, and an ulp of the sagitta's `sin/cos` spelling of the
//! stored sweep escalated it. (At bulge 1.9e-6 the ε = 1e-12 row
//! refuses the loop `NonSimple` instead: the arc's carrier sits at
//! r ≈ 1.3e5, where a line/arc contact point is rounded past the band.
//! 1.5e-6 is clear of both.)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, EvalOptions, Node, ProfileDoc, load, resolve::RunStatus, resolve::verdict_summary,
    save,
};
use fixture::{desc, insert, len2, scl};
use geom_core::Sign;
use geom_core::Tol;

/// The env var carrying the child probe's output path.
const PROBE_OUT: &str = "M4_PR6_EPS_PROBE_OUT";

/// The two audit ε values (chosen so the 7.5e-7 sagitta is definite on
/// both sides — no escalation-band contact at K = 10).
const EPS_OLD: &str = "1e-9";
const EPS_NEW: &str = "1e-4";

/// The margin-thin fixture: one profile whose third segment carries
/// bulge 1.5e-6 (sagitta 7.5e-7 on the unit chord) — a single
/// `profile::Gate::SegmentStraightness` margin between the two audit ε values.
fn thin_profile_doc() -> ProfileDoc {
    let (doc, _) = insert(
        ProfileDoc::empty_derived("m4_pr6_eps_diff", Tol::witness()),
        Node::Profile({
            // v4: the thin bulge authors as an arc_to step with its
            // AUTHORED bulge (the program stores exactly the value the
            // retired form stored on the vertex).
            use editor_core::{LoopProgram, ProgramArcData, ProgramStep, ProgramTarget};
            let mut d = desc(vec![]);
            d.loops = vec![LoopProgram::Chain(vec![
                ProgramStep::At(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]))),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 1.0]))),
                // The (1,1) → (0,1) segment's thin bulge.
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.0, 1.0])),
                    b: scl(1.5e-6),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])];
            d
        }),
    );
    doc
}

/// CHILD MODE (no-op unless [`PROBE_OUT`] is set): evaluates the
/// fixture at THIS process's committed ε and writes its verdict
/// summary as JSON. The parent spawns this test twice with different
/// `CAD_TOLERANCE_EPS` values — the only way two ε values can exist
/// in one audit (module docs).
#[test]
fn child_eps_probe() {
    let Ok(out) = std::env::var(PROBE_OUT) else {
        return; // Normal suite run: the parent drives this test.
    };
    let doc = thin_profile_doc();
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let summary = verdict_summary(&ev);
    let json = serde_json::to_string(&summary).expect("summary serializes");
    std::fs::write(&out, json).expect("probe output writable");
}

fn spawn_probe(eps: &str, out: &std::path::Path) -> editor_core::resolve::VerdictSummary {
    let exe = std::env::current_exe().expect("test exe path");
    // Self re-exec: name the probe by MODULE PATH, not by bare fn name.
    // `tests/all.rs` aggregates every suite into one binary, so libtest sees
    // this probe as `<this_module>::child_eps_probe`. Stripping the leading crate name off
    // `module_path!()` yields the right filter in the aggregated layout AND in
    // a standalone one (where `module_path!()` has no `::` at all).
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::child_eps_probe"),
        None => "child_eps_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env("CAD_TOLERANCE_EPS", eps)
        .env(PROBE_OUT, out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe at eps={eps} failed");
    let json = std::fs::read_to_string(out).expect("probe wrote");
    serde_json::from_str(&json).expect("summary parses")
}

#[test]
fn eps_change_diff_reports_exactly_the_shifted_predicate() {
    let dir = std::env::temp_dir();
    let old = spawn_probe(
        EPS_OLD,
        &dir.join(format!("m4pr6_eps_old_{}", std::process::id())),
    );
    let new = spawn_probe(
        EPS_NEW,
        &dir.join(format!("m4pr6_eps_new_{}", std::process::id())),
    );

    let shifts = editor_core::resolve::diff_summaries(&old, &new);
    // GOLDEN. A legitimate re-pin is a ratified change to what a log
    // holds or to the predicate vocabulary or the fixture — never a
    // number chased back into place — and it moves the populations,
    // never which predicates shift. Exactly ONE differing node — the
    // profile — both runs Ok. The populations are the profile node's
    // WHOLE log: its pre-pass's f64 validation, then the second pass's,
    // which the `f64` lane logs in the pass's place. The ε
    // re-classification reports as EXACTLY this net shift (the thin
    // segment_straightness margin, twice decided per validation pass,
    // in each of the two), and the arc→straight branch change
    // reports its reshaped decision structure as loud DIVERGENCE
    // rows (arc-only predicates leaving, chord, span and one-line gap
    // (`profile::Gate::SegmentGap`) probes recounting: the arc's pair reads, which
    // miss a far crossing of the side carriers and so read the segment
    // ends, are gone, and the straight pairs that replace them and
    // share no vertex each read their gap first) —
    // never absorbed, never guessed about (vdiff module docs).
    //
    // The `profile::Gate::ChordSide` Zero → Positive shift is NOT a reading crossing the
    // band, and it breaks this golden's rule that a re-pin moves no
    // predicate's shift. The straight branch's line pairs take their
    // shared vertex by construction (`profile::seg`'s `line_line`), but
    // the arc branch's line × arc pairs still read the arc's shared end
    // against the line, and that `profile::Gate::ChordSide` reads Zero.
    // So the arc branch carries four Zeros more, and the residual pairing
    // matches them against the straight branch's Positive surplus.
    // `profile/an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`
    // takes the curved arms' shared vertex by construction too, and its
    // fix removes this shift: re-pin then to the one
    // `profile::Gate::SegmentStraightness` shift.
    assert_eq!(
        shifts.nodes.len(),
        1,
        "exactly one differing node: {shifts:?}"
    );
    // The profile is the fixture's one node. The children built the
    // same document.
    let profile = thin_profile_doc().ids()[0];
    let delta = shifts.nodes.get(&profile).expect("profile node delta");
    let expected = editor_core::resolve::SummaryDelta {
        old_status: RunStatus::Ok,
        new_status: RunStatus::Ok,
        shifts: vec![
            editor_core::resolve::SummaryShift {
                predicate: profile::Gate::ChordSide.key().into(),
                from: Sign::Zero,
                to: Sign::Positive,
                count: 4,
            },
            editor_core::resolve::SummaryShift {
                predicate: profile::Gate::SegmentStraightness.key().into(),
                from: Sign::Positive,
                to: Sign::Zero,
                count: 4,
            },
        ],
        diverged: vec![
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::ArcDiameterClearance.key().into(),
                old_count: 4,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::ArcSpan.key().into(),
                old_count: 16,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                // The two line/arc joints of each validation pass read
                // their turn (`profile::Gate::PathJunctionTurn`), not this clearance,
                // and that count does not diverge: the straight branch's
                // joints read it too.
                predicate: profile::Gate::CarrierLineCircle.key().into(),
                old_count: 6,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::ChordSide.key().into(),
                old_count: 32,
                new_count: 40,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::CircleSide.key().into(),
                old_count: 12,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::ContactAtSharedVertex.key().into(),
                old_count: 12,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::LineSpan.key().into(),
                old_count: 16,
                new_count: 0,
            },
            editor_core::resolve::SummaryDivergence {
                predicate: profile::Gate::SegmentGap.key().into(),
                old_count: 4,
                new_count: 8,
            },
        ],
    };
    assert_eq!(delta, &expected, "the ε audit's goldened report drifted");
    // The report surface: exactly the shifted predicates, in order.
    let report = shifts.report();
    assert_eq!(report.len(), 2);
    assert!(report.iter().all(|(node, _)| *node == profile));

    // The no-edit control: a summary diffs empty against itself.
    assert!(editor_core::resolve::diff_summaries(&old, &old).is_empty());
}

#[test]
fn set_tolerance_round_trips_and_gates_load() {
    // The recorded-ε edit persists: a document SetTolerance re-stamped
    // loads ONLY in a process whose ε matches the new value (D4's
    // one-process-one-ε refusal is pinned in m4_pr6_refusal.rs; here
    // the matching side: a fresh child at the NEW ε loads the file
    // and reports the recorded value).
    let doc = editor_core::apply(
        &thin_profile_doc(),
        &editor_core::DocEdit::SetTolerance { eps: 1e-4 },
        Tol::witness(),
    )
    .expect("the edit records the new ε")
    .doc;
    let text = save(&doc, Tol::witness()).expect("save");
    // In THIS process the recorded 1e-4 conflicts unless ambient IS
    // 1e-4 — assert the door's decision matches the committed ε,
    // whichever matrix row we run under.
    let ambient = geom_core::Tol::witness().get().eps;
    match load(&text, Tol::witness()) {
        Ok(loaded) => {
            assert_eq!(ambient.to_bits(), 1e-4f64.to_bits());
            assert_eq!(loaded.epsilon().to_bits(), 1e-4f64.to_bits());
        }
        Err(editor_core::PersistError::ToleranceConflict { process, document }) => {
            assert_eq!(process.to_bits(), ambient.to_bits());
            assert_eq!(document.to_bits(), 1e-4f64.to_bits());
        }
        Err(other) => panic!("unexpected load refusal: {other:?}"),
    }
}
