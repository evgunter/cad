//! The Probe-lane half of the M5 S2 review probes (arc-carrier fillet
//! corners): the F3 finding — k_stats gate sequence invariance within a
//! corner class, driven through the §2c fused family.
//!
//! Split out because `Probe` — the K-telemetry recording scalar — is
//! gated behind the `probe` cargo feature: it is a `Real` instantiation,
//! so every generic-over-`Real` body monomorphizes at it, and the
//! default build has no reason to pay for a diagnostics scalar; only
//! this file carries the whole-file gate.
//!
//! A corner is DERIVED here, so a carrier pair that meets twice
//! contributes both roots' gate blocks. The invariance claim is
//! unaffected — it is about the sequence being the same for the same
//! corner CLASS, not about its length.
//!
//! **The nightly executes this suite; the PR gate only builds it.** It is
//! rostered in `scripts/gates/probe-suite-census.sh` (`RUN_FLOOR`) and run
//! under the DEFAULT selection by `scripts/k_probe_sweep.sh` in the
//! nightly's dev-probe row, whose tally is floored by `--check-executed`,
//! so a red here reds the nightly. The PR gate compiles it (`clippy
//! --all-features`) and runs none of it, so a PR can merge green over a red
//! here. By hand:
//! `cargo test -p profile --features probe --test all -- review_s2_probe::`.

#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Point2;
use geom_core::Tol;
use profile::{ArcSweep, Center, Open, start};

/// F3: the recorded predicate-name sequence must be data-independent
/// within a corner class (fixed classification order). A class here
/// includes which candidates stand past the corner: reach fires on both
/// legs of every candidate, fit only on a corner-side one's. Both rows'
/// candidates are all corner-side, so each block is all four gates.
///
/// Both rows leave the tip ON the arrival carrier rather than closing:
/// the gate sequence is the fused verb's own, and a closing segment
/// would only add predicates from a different door.
#[test]
fn gate_sequence_is_data_independent_within_a_class() {
    use geom_core::Real;
    use geom_core::k_stats::{self, Probe};

    let pp = |x: f64, y: f64| Point2::new(Probe::from_f64(x), Probe::from_f64(y));
    let pr = Probe::from_f64;
    // The incoming ray leaves the origin along +x; the arrival carrier
    // is about (cx, 0) through the point below it, so the corner (2, 0)
    // is derived rather than authored.
    let seq_line_arc = |cx: f64, r: f64| {
        k_stats::start_recording();
        start(pp(0.0, 0.0))
            .toward(pr(1.0), pr(0.0), Tol::witness())
            .expect("the incoming ray runs +x")
            .fillet_arc(
                pr(r),
                Center {
                    c: pp(cx, 0.0),
                    winding: ArcSweep::Ccw,
                    p: pp(cx, -(cx - 2.0).abs()),
                },
                Tol::witness(),
            )
            .expect("constructs");
        k_stats::take_samples()
            .iter()
            .map(|s| s.predicate)
            .collect::<Vec<_>>()
    };
    let a = seq_line_arc(3.0, 0.5);
    let b = seq_line_arc(3.5, 0.25);
    assert_eq!(a, b, "line-by-arc gate sequence varies with data");
    let seq_arc_arc = |r: f64| {
        k_stats::start_recording();
        Open.arc_fillet_arc(
            Center {
                c: pp(-1.0, 0.0),
                winding: ArcSweep::Ccw,
                p: pp(1.0, 0.0),
            },
            pr(r),
            Center {
                c: pp(1.0, 0.0),
                winding: ArcSweep::Ccw,
                p: pp(-1.0, 0.0),
            },
            Tol::witness(),
        )
        .expect("constructs");
        k_stats::take_samples()
            .iter()
            .map(|s| s.predicate)
            .collect::<Vec<_>>()
    };
    let c = seq_arc_arc(0.5);
    let d = seq_arc_arc(0.3);
    assert_eq!(c, d, "arc-by-arc gate sequence varies with data");
    // The sequence ends with the last derived corner's per-candidate
    // blocks: each reaches both legs, reads the fillet's half turn
    // (PR 9017), and fits both legs.
    let tail: Vec<_> = c.iter().rev().take(10).rev().copied().collect();
    assert_eq!(
        tail,
        [
            profile::Gate::FilletLegReach.erased(),
            profile::Gate::FilletLegReach.erased(),
            profile::Gate::FilletHalfTurn.erased(),
            profile::Gate::FilletLegFit.erased(),
            profile::Gate::FilletLegFit.erased(),
            profile::Gate::FilletLegReach.erased(),
            profile::Gate::FilletLegReach.erased(),
            profile::Gate::FilletHalfTurn.erased(),
            profile::Gate::FilletLegFit.erased(),
            profile::Gate::FilletLegFit.erased()
        ],
        "full sequence: {c:?}"
    );
}
