//! Scratch probe for the M10-7 lane: what the symbolic tier does on the
//! M10-3 fixtures. Evidence-only — it prints and asserts nothing that
//! gates.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI — and that is the disposition this file wants. Its
//! `probe`-gated half is the CURVED-geometry freeze count that D6's
//! measurement rests on, which needs a document big enough to be worth
//! a minute of somebody's attention and is worth nothing as a gate: it
//! has no threshold to cross. The numbers it prints are quoted at
//! `SymbolicDials` and in the unit's deviations, with this file named,
//! so a reader who doubts them re-runs it. Its ungated tests DO run on
//! every merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use geom_core::Tol;

use crate::m10_3_driver_interval::slab;

#[test]
#[ignore = "evidence-only probe: prints the tier's receipt"]
fn probe_the_tier_on_the_slab() {
    let _ = fixture::len(1.0);
    for half in [Tol::witness().eps() / 16.0, 0.05] {
        let doc = slab(1.0, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for (lane, dials) in [
            ("on", SymbolicDials::default()),
            ("rules off", editor_core::drive::SymbolicDials::rules_off()),
        ] {
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 8,
                    symbolic: dials,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            )
            .unwrap();
            println!(
                "half={half:e} tier={lane} certified={} refused={} decisions={:?}",
                v.receipt().certified,
                v.receipt().refused,
                v.decisions()
            );
        }
    }
}

/// Which predicate is still indeterminate over the macroscopic box.
#[test]
#[ignore = "evidence-only probe: names the surviving indeterminacies"]
fn probe_which_predicate_still_widens() {
    use editor_core::analysis::ParamBox;
    use editor_core::{CancelToken, EvalOptions, NodeResult, evaluate};
    use std::sync::Arc;

    let doc = slab(1.0, 0.05);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = ParamBox::of(&analyzed);
    let opts = EvalOptions {
        param_box: Some(Arc::new(box_)),
        ..EvalOptions::default()
    };
    let (ev, counts) = geom_core::sym::with_session(
        geom_core::SymBudget {
            max_terms: 1_000_000,
            max_degree: 100_000,
        },
        || {
            let ev: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
                evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
            ev
        },
    );
    println!("counts {counts:?}");
    for (id, r) in &ev.nodes {
        if let NodeResult::Failed(e) = r {
            println!("node {id:?} FAILED: {}", e.kind);
        }
    }
}

/// Which budget the macroscopic slab actually needs.
#[test]
#[ignore = "evidence-only probe: sweeps the freezing budget"]
fn probe_the_budget_the_slab_needs() {
    use editor_core::analysis::ParamBox;
    use editor_core::{CancelToken, EvalOptions, NodeResult, evaluate};
    use std::sync::Arc;

    let doc = slab(1.0, 0.05);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = ParamBox::of(&analyzed);
    let opts = EvalOptions {
        param_box: Some(Arc::new(box_)),
        ..EvalOptions::default()
    };
    for max_degree in [8u32, 16, 24, 32, 48, 64, 128, 256] {
        for max_terms in [64usize, 256, 1024, 4096] {
            let (ev, counts) = geom_core::sym::with_session(
                geom_core::SymBudget {
                    max_terms,
                    max_degree,
                },
                || {
                    let ev: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
                        evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
                    ev
                },
            );
            let failed = ev
                .nodes
                .values()
                .filter(|r| matches!(r, NodeResult::Failed(_)))
                .count();
            println!(
                "degree={max_degree:>4} terms={max_terms:>5} failed={failed} sym={} num={} frozen={}",
                counts.symbolic, counts.numeric, counts.frozen
            );
        }
    }
}

// ------------------------------------------- what the tier COSTS (D12)

/// EVIDENCE-ONLY, and the source of deviation D12's numbers: what one
/// leaf replay and one drive cost with the tier on against the pair
/// with every symbolic rule off ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)),
/// and how many forms freeze on CURVED geometry.
///
/// Run it, do not read it: the numbers move with the machine. What the
/// PR quotes is a RATIO measured in one process, which is the part that
/// travels.
#[test]
#[ignore = "evidence-only: prints the tier's cost and freeze counts"]
fn m10_7_what_the_tier_costs() {
    use std::time::Instant;
    let tol = Tol::witness();

    let drive_cost = |name: &str, doc: &editor_core::ProfileDoc, leaves: usize| {
        let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
        for (lane, dials) in [
            ("on", SymbolicDials::default()),
            ("rules off", editor_core::drive::SymbolicDials::rules_off()),
        ] {
            let cfg = DriveConfig {
                max_leaves: leaves,
                symbolic: dials,
                ..DriveConfig::default()
            };
            let t0 = Instant::now();
            let v = drive(doc, &analyzed, &cfg, &editor_core::Stop::default(), tol);
            let dt = t0.elapsed();
            match v {
                Ok(v) => println!(
                    "COST {name} leaves={leaves} tier={lane}: {dt:?} certified={} refused={} \
                     decisions={:?}",
                    v.receipt().certified,
                    v.receipt().refused,
                    v.decisions()
                ),
                Err(e) => println!("COST {name} leaves={leaves} tier={lane}: {dt:?} refused {e}"),
            }
        }
    };

    // The slab, at the macroscopic box the unit's headline row uses.
    let doc = slab(1.0, 0.05);
    drive_cost("slab/macroscopic", &doc, 32);
    drive_cost("slab/256", &doc, 256);

    // CURVED geometry — where the freezes come from `i128` coefficient
    // overflow rather than from the dials, which is D6's gap.
    #[cfg(feature = "probe")]
    {
        let (bracket, _, _) = crate::m10_7_r1_probes_interval::bracket_pub(0.5e-3, false, tol);
        drive_cost("bracket/curved", &bracket, 32);
        for max_terms in [4096usize, 1 << 20] {
            let analyzed = analyzed_box(&bracket, &AnalysisPolicy::default());
            let cfg = DriveConfig {
                max_leaves: 32,
                symbolic: SymbolicDials {
                    max_terms,
                    max_degree: 4096,
                    ..SymbolicDials::default()
                },
                ..DriveConfig::default()
            };
            match drive(
                &bracket,
                &analyzed,
                &cfg,
                &editor_core::Stop::default(),
                tol,
            ) {
                Ok(v) => println!(
                    "FREEZE bracket/curved terms={max_terms} degree=4096: decisions={:?}",
                    v.decisions()
                ),
                Err(e) => println!("FREEZE bracket/curved terms={max_terms}: refused {e}"),
            }
        }
    }
}

/// **The curved bracket certifies at the pair, and at a zero budget
/// certifies nothing** — the bracket line of the cost table in
/// `drive.rs` (`SymbolicDials`'s docs), held as a row: R1's filleted
/// bracket at 0.5 mm, 32 leaves, at the shipped dials and at
/// [`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off).
/// The table's times are not held; what it says each run buys is.
/// Red if the tier stops certifying a leaf of the curved bracket, or
/// if a decision at a zero budget is answered by an expression.
#[cfg(feature = "probe")]
#[test]
fn the_curved_bracket_certifies_at_the_pair_and_nothing_at_a_zero_budget() {
    let tol = Tol::witness();
    let (bracket, _, _) = crate::m10_7_r1_probes_interval::bracket_pub(0.5e-3, false, tol);
    let analyzed = analyzed_box(&bracket, &AnalysisPolicy::default());
    let at = |dials: SymbolicDials| {
        drive(
            &bracket,
            &analyzed,
            &DriveConfig {
                max_leaves: 32,
                symbolic: dials,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the bracket drives")
    };
    let shipped = at(SymbolicDials::default());
    assert!(
        shipped.receipt().certified > 0,
        "the shipped dials certify: {:?}",
        shipped.receipt()
    );
    let off = at(SymbolicDials::rules_off());
    assert_eq!(
        off.receipt().certified,
        0,
        "a zero budget certifies nothing: {:?}",
        off.receipt()
    );
}
