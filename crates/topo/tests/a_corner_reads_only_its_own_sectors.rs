//! **A corner reads only a glued pair as one surface.** Two plane faces
//! meeting at a shared vertex, which the glue door did not glue, read
//! parallel at the corner's arm (`topo::FanRead::Parallel`, the normals'
//! cross levered at the shorter of the two corners' arms) refuse there:
//! `Coincidence(CornerCrossing)`, the Zero rejected by the question that
//! only a definite tilt passes, its margin `θ·arm` and its offer the
//! tolerance that decides that tilt. An unglued Zero acts over no extent,
//! and a coplanar lump would speak for both faces' whole spans: here a
//! far bound stands hundreds of bands off the other plane.
//!
//! The poses: the designers' tool on a block's corner
//! (`test_support::tool_on_a_block_corner`, its corner's arm 1 mm),
//! generic and hinged along `b`, and a parallelepiped with a 1 mm and a
//! 10 m edge on its bottom cornered on a unit one below it.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, ErrorTextReading, Point3, Sign, SizedPass, Tol, Vec3};
use test_utils::offer::{Outcome, report, run};
use topo::test_support::{HINGED_ALONG_B, finished, mapped_cube, tool_on_a_block_corner};
use topo::{AtRestBody, BooleanDecision, BooleanError, Coincide, DeclarationRead};

/// The corner's arm in every pose here: 1 mm.
const ARM: f64 = 1e-3;

/// The tool on the block's corner at tilt `theta`, finished.
fn corner_pose(theta: f64, psi: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let (block, tool) = tool_on_a_block_corner(theta, psi, tol);
    [finished("block", block, tol), finished("tool", tool, tol)]
}

/// `A`, a parallelepiped with a 10 m and a 1 mm edge on its bottom at the
/// origin, and `B`, a unit one below it cornered there, its top dipping
/// `θ·(ta·x + tb·y)` and spanning the directions `b0`° to `b1`°.
fn needle_on_a_corner(
    theta: f64,
    (ta, tb): (f64, f64),
    (b0, b1): (f64, f64),
    tol: Tol,
) -> [AtRestBody<f64>; 2] {
    let o = Point3::new(0.0, 0.0, 0.0);
    let a = mapped_cube(
        |u, v, w| {
            o + Vec3::new(10.0, 0.0, 0.0) * u
                + Vec3::new(0.0, 1e-3, 0.0) * v
                + Vec3::new(0.0, 0.0, 1.0) * w
        },
        tol,
    );
    let dip = |deg: f64| {
        let (x, y) = (deg.to_radians().cos(), deg.to_radians().sin());
        Vec3::new(x, y, -theta * (ta * x + tb * y))
    };
    let (u, v) = (dip(b0), dip(b1));
    let b = mapped_cube(
        move |s, t, w| o + v * s + u * t + Vec3::new(0.0, 0.0, -1.0) * w,
        tol,
    );
    [finished("A", a, tol), finished("B", b, tol)]
}

/// One run of an op on the pair.
type Run = (&'static str, Result<topo::BooleanResult<f64>, BooleanError>);

/// The six runs: each op in both operand orders.
fn six([a, b]: &[AtRestBody<f64>; 2], tol: Tol) -> [Run; 6] {
    [
        ("A ∩ B", topo::intersect(a, b, tol)),
        ("B ∩ A", topo::intersect(b, a, tol)),
        ("A ∖ B", topo::subtract(a, b, tol)),
        ("B ∖ A", topo::subtract(b, a, tol)),
        ("A ∪ B", topo::union(a, b, tol)),
        ("B ∪ A", topo::union(b, a, tol)),
    ]
}

/// Asserts `out` is the corner's crossing refusal at `margin`, offering
/// its measured margin over K as an offered bound is told: what
/// `an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt` holds
/// every pose to. That the offer executes is `the_corners_offer_executes`'s.
fn assert_corner_crossing(
    label: &str,
    out: &Result<topo::BooleanResult<f64>, BooleanError>,
    margin: f64,
    band: Band,
) {
    let Err(err) = out else {
        panic!("{label}: refuses on an escalation: {out:?}");
    };
    let Some((decision, diag)) = err.escalated() else {
        panic!("{label}: refuses on an escalation: {out:?}");
    };
    assert_eq!(
        decision,
        BooleanDecision::Coincidence(Coincide::CornerCrossing, DeclarationRead::Moot),
        "{label}: the corner's crossing question: {diag:?}"
    );
    assert_eq!(
        diag.predicate,
        Some(topo::FanRead::Parallel.erased()),
        "{label}: the tilt at the arm"
    );
    assert_eq!(
        diag.margin.rejected_sign(),
        Some(Sign::Zero),
        "{label}: a Zero, rejected"
    );
    assert_eq!(
        diag.margin.rejected_passing(),
        Some(SizedPass::Positive),
        "{label}: rejected by the question only a definite tilt passes: {:?}",
        diag.margin
    );
    let ErrorTextReading::Value(m) = diag.margin.diagnostic_f64_for_error_text() else {
        panic!("{label}: a value margin: {diag:?}");
    };
    assert!(
        (m - margin).abs() <= 1e-6 * margin,
        "{label}: the tilt levered at the arm, {margin:e}, got {m:e}"
    );
    let text = err.render(geom_brep::recourse::Reading::Build);
    // The offer is the measured tilt over K as an offered bound is told,
    // where a run admits it.
    match (
        band.offer_deciding(m),
        test_utils::offer::offered_below(&text),
    ) {
        (Some(want), Some(offer)) => {
            assert!(
                geom_core::test_support::is_told_offer_of(offer, band.tolerance_deciding(m)),
                "{label}: offers {offer:e}, not the measured tilt over K, {:e}, told: {text}",
                band.tolerance_deciding(m)
            );
            assert_eq!(
                offer, want,
                "{label}: offers the rule's telling of the tilt over K: {text}"
            );
        }
        (None, None) => assert!(
            text.contains("no tolerance a run admits decides this rise"),
            "{label}: below the floor, says so: {text}"
        ),
        (want, got) => panic!("{label}: offers {got:?} where a run admits {want:?}: {text}"),
    }
    assert!(
        text.contains("move the parts so the two faces clearly cross at that corner"),
        "{label}: the corner's lever: {text}"
    );
}

/// The generic and hinged corner poses and the needle pose, at two tilts
/// scaled to the run's band, through every op in both orders: each the
/// corner's crossing refusal on the arm's tilt, but the tilted needle swept
/// first, which refuses on its far long edge's run first
/// ([`assert_the_far_edges_run_refused`]).
///
/// Above ε 1e-7 the two tool poses meet the tool's own fixture first:
/// its short edge `c` leans `1e-4` m off the block's corner, and its long
/// edge `a` turns `0.0995` rad off the block's `x` edge, so the edge
/// contact reads `≈ 9.95e-6` whatever the tilt (measured at both tilts
/// and both poses), in band at ε 1e-6. There they refuse that
/// containment (`topo::ContainRead::Edge`), pinned. The needle poses have no
/// such edge and refuse on the corner at every ε.
#[test]
fn an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let tool_meets_its_edge_first = tol.eps() > 1e-7;
    for k in [100.0, 300.0] {
        let theta = k * band.zero();
        for (pose, psi) in [("generic", 0.0), ("hinged", HINGED_ALONG_B)] {
            let bodies = corner_pose(theta, psi, tol);
            let margin = theta / (1.0 + theta * theta).sqrt() * ARM;
            for (op, out) in six(&bodies, tol) {
                let label = format!("{pose}, θ = {k}ε, {op}");
                if tool_meets_its_edge_first {
                    assert_edge_contact_first(&label, &out);
                } else {
                    assert_corner_crossing(&label, &out, margin, band);
                }
            }
        }
        for (tilt, span) in [((1.0, 0.0), (-45.0, 45.0)), ((0.6, -0.8), (30.0, 60.0))] {
            let bodies = needle_on_a_corner(theta, tilt, span, tol);
            let margin = theta / (1.0 + theta * theta).sqrt() * ARM;
            for (op, out) in six(&bodies, tol) {
                let label = format!("needle, tilt {tilt:?}, span {span:?}, θ = {k}ε, {op}");
                if tilt == (0.6, -0.8) && op.starts_with('A') {
                    assert_the_far_edges_run_refused(&label, &out);
                } else {
                    assert_corner_crossing(&label, &out, margin, band);
                }
            }
        }
    }
}

/// Asserts `out` is the typed frontier on `A`'s far long edge against
/// `B`'s top: the tilted needle swept first. That edge, at `y = 1` mm,
/// ends within the band of `B`'s top off its face and stays in band past
/// the `60°` edge into it, crossing the plane a millimetre along inside
/// the face. The crossing is the end's (C5's end rule), and `B`'s
/// boundary cuts the run between it and the end: the event is the
/// boundary's meeting, which the face reading does not place, and it
/// refuses ahead of the corner.
fn assert_the_far_edges_run_refused(
    label: &str,
    out: &Result<topo::BooleanResult<f64>, BooleanError>,
) {
    assert!(
        matches!(
            out,
            Err(BooleanError::CurvedPierceUnsupported {
                operand: topo::Operand::A,
                ..
            })
        ),
        "{label}: the typed frontier on the far edge's run: {out:?}"
    );
}

/// Asserts `out` is the tool pose's edge contact read in band
/// (`topo::ContainRead::Edge`, margin `≈ 9.95e-6`), which the tool's fixture
/// meets ahead of the corner above ε 1e-7.
fn assert_edge_contact_first(label: &str, out: &Result<topo::BooleanResult<f64>, BooleanError>) {
    let Some((BooleanDecision::Containment { .. }, diag)) =
        out.as_ref().err().and_then(BooleanError::escalated)
    else {
        panic!("{label}: the edge contact's containment: {out:?}");
    };
    assert_eq!(
        diag.predicate,
        Some(topo::ContainRead::Edge.erased()),
        "{label}"
    );
    let ErrorTextReading::Value(m) = diag.margin.diagnostic_f64_for_error_text() else {
        panic!("{label}: a value margin: {diag:?}");
    };
    assert!(
        (m - 9.95e-6).abs() < 1e-2 * 9.95e-6,
        "{label}: the fixture's edge contact, whatever the tilt: {m:e}"
    );
}

/// What the six runs of a corner pose at the design tilt `1e-7` did, at
/// the tolerance this process runs at: the first refusal, keyed by its
/// decision and predicate, or a pass.
fn six_at_the_design_tilt(psi: f64) -> Outcome {
    let tol = Tol::witness();
    let bodies = corner_pose(1e-7, psi, tol);
    six(&bodies, tol)
        .into_iter()
        .find_map(|(_, out)| out.err())
        .map_or(Outcome::Pass, |err| Outcome::Refused {
            key: match err.escalated() {
                Some((decision, diag)) => format!("{decision:?} {:?}", diag.predicate),
                None => format!("{err:?}"),
            },
            defect: false,
            text: err.render(geom_brep::recourse::Reading::Build),
        })
}

#[test]
#[ignore = "a child row: the_corners_offer_executes runs it"]
fn generic_corner_six_runs() {
    report("generic_corner_six_runs", &six_at_the_design_tilt(0.0));
}

#[test]
#[ignore = "a child row: the_corners_offer_executes runs it"]
fn hinged_corner_six_runs() {
    report(
        "hinged_corner_six_runs",
        &six_at_the_design_tilt(HINGED_ALONG_B),
    );
}

/// The document door's pair budget
/// (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
const PAIRS: usize = 65_536;

/// Whether every body the generic corner's six runs build at the design
/// tilt is embedded, at the tolerance this process runs at.
fn six_embedded_at_the_design_tilt() -> Outcome {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the band");
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: PAIRS,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    for (what, out) in six(&corner_pose(1e-7, 0.0, tol), tol) {
        let built = match out {
            Ok(topo::BooleanResult::Body(built)) => built,
            Ok(topo::BooleanResult::Empty) => panic!("{what} is no empty body"),
            Err(e) => panic!("{what} builds under the offer: {e:?}"),
        };
        let body = &built.body;
        let geometric = topo::geometric(body, tol).expect("tier 3 passes");
        let faces = body.faces().map(|(k, _)| k).collect();
        let verdict = topo::clearance::embedded(&geometric, faces, band, budgets).verdict;
        if !matches!(verdict, topo::clearance::Embedding::Embedded) {
            return Outcome::Refused {
                key: what.to_owned(),
                defect: false,
                text: format!("{verdict:?}"),
            };
        }
    }
    Outcome::Pass
}

#[test]
#[ignore = "a child row: the_corners_bodies_are_embedded_just_under_its_offer runs it"]
fn generic_corner_six_embedded() {
    report(
        "generic_corner_six_embedded",
        &six_embedded_at_the_design_tilt(),
    );
}

/// **The corner's bodies are embedded at the tolerance they build at.** Just
/// under the offer, two faces `1e-7` rad apart meet at a vertex alone beside
/// a 1 mm edge: a cell that holds the vertex and not the edge's end is
/// under a millimetre, and the cells beside it are nearer than the band to
/// the other face, however small. Red where such a cell is not asked on
/// cells grown to the vertex (`injective::to_vertex`).
#[test]
fn the_corners_bodies_are_embedded_just_under_its_offer() {
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    let under = test_utils::offer::BELOW * 1e-7 * ARM / geom_core::tolerance::DEFAULT_K;
    let got = run(&format!("{module}::generic_corner_six_embedded"), under);
    assert!(matches!(got, Outcome::Pass), "at {under:e}: {got:?}");
}

/// **The corner's offer executes.** At the design tolerance (1e-9) the
/// tool at tilt `1e-7` refuses on the arm's tilt, `1e-7·1 mm`, offering
/// that over K. Just under the offer the sentence quotes, the generic
/// pose builds in all six runs; the hinged pose, whose faces cross along
/// the short edge, meets the contact edge's placement in band there, a
/// decision of its own.
#[test]
fn the_corners_offer_executes() {
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    let design = 1e-9;
    let k = geom_core::tolerance::DEFAULT_K;
    let margin = 1e-7 / (1.0 + 1e-14_f64).sqrt() * ARM;
    let band = Band::new(design, k * design).expect("the design band");
    for (row, want) in [
        ("generic_corner_six_runs", None),
        (
            "hinged_corner_six_runs",
            Some(topo::ContainRead::Edge.key()),
        ),
    ] {
        let first = run(&format!("{module}::{row}"), design);
        let Outcome::Refused { key, text, .. } = &first else {
            panic!("{row} at {design:e}: refuses: {first:?}");
        };
        assert!(
            key.starts_with("Coincidence(CornerCrossing, Moot)"),
            "{row} at {design:e}: the corner's crossing: {first:?}"
        );
        let quoted = test_utils::offer::offered_below(text).expect("an offer");
        assert!(
            geom_core::test_support::is_offer_of_a_margin_within(
                band,
                quoted,
                margin,
                1e-6 * margin
            ),
            "{row}: quotes {quoted:e}, not the told offer of a tilt within 1e-6 of {margin:e} \
             over K: {text}"
        );
        let below = test_utils::offer::BELOW * quoted;
        let got = run(&format!("{module}::{row}"), below);
        match (want, &got) {
            (None, Outcome::Pass) => {}
            (Some(predicate), Outcome::Refused { key, .. })
                if key.contains(predicate) && !key.contains("CornerCrossing") => {}
            _ => panic!("{row} at {below:e}, just under the offer: {got:?}"),
        }
    }
}
