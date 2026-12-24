//! M5 PR 8 — the idealized/realized differential suite for the
//! BVH-backed reduction sweep (PERF-PLAN §4.4, C10: the pattern is
//! only permitted WITH this suite). Three pins over the boolean demo
//! bodies (brick scenarios from the M3 acceptance heritage; the Band 4
//! corpus rides the editor-core twin of this suite):
//!
//! 1. **Superset**: realized candidates ⊇ idealized ACCEPTED pairs,
//!    per sweep direction (supersets allowed, misses fatal).
//! 2. **Bit-equal results**: full ops through `Realized` and
//!    `Idealized` produce byte-identical `Debug` forms (D9).
//! 3. **Planted degradation**: one face box planted empty loses that
//!    face's accepted pairs and the superset comparator CATCHES it —
//!    the suite is able to fail.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, finished};
use geom_core::Tol;
use geom_core::k_stats::{Bracket, Mark, Verdict};
use topo::{
    AtRestBody, Body, BooleanOp, BooleanResult, PlantedDegradation, SweepStrategy, boolean_op_with,
    sweep_traces, sweep_traces_with_pad,
};

/// A bridge, one deep along `y`: two feet on `z = 0`, over `x` in `[0, 1]`
/// and `[2, 3]`, and a deck across them from `z = 1` to `2`.
fn bridge() -> Body<f64> {
    use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
    let outline = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (2.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    let (tol, mut body) = (Tol::witness(), Body::new());
    let at = |x: f64, z: f64, y: f64| geom_core::Point3::new(x, 1.0 - y, z);
    prism_ops(
        &mut body,
        &outline,
        (0.0, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// The demo-body scenarios: (name, A, B) brick pairs from the M3
/// acceptance heritage — crossing, flush-stacked, corner kiss,
/// disjoint, nested; and a brick through one foot of a bridge, flush with
/// both: its floor's edges are split at one foot, and the vertices and the
/// pieces read against the other, which lies on their plane and holds none.
fn scenarios() -> Vec<(&'static str, AtRestBody<f64>, AtRestBody<f64>)> {
    let rows: [(&'static str, Body<f64>, Body<f64>); 7] = [
        (
            "crossing bricks",
            brick((0.0, 4.0), (0.0, 2.0), (0.0, 2.0), Tol::witness()),
            brick((1.0, 3.0), (-1.0, 3.0), (1.0, 3.0), Tol::witness()),
        ),
        (
            "flush-stacked bricks",
            brick((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), Tol::witness()),
            brick((0.0, 2.0), (0.0, 2.0), (1.0, 2.0), Tol::witness()),
        ),
        (
            "corner kiss",
            brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
            brick((1.0, 2.0), (1.0, 2.0), (1.0, 2.0), Tol::witness()),
        ),
        (
            "disjoint bricks",
            brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
            brick((5.0, 6.0), (5.0, 6.0), (5.0, 6.0), Tol::witness()),
        ),
        (
            "nested bricks",
            brick((0.0, 4.0), (0.0, 4.0), (0.0, 4.0), Tol::witness()),
            brick((1.0, 3.0), (1.0, 3.0), (1.0, 3.0), Tol::witness()),
        ),
        (
            "skew edge cross",
            brick((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), Tol::witness()),
            brick((1.0, 3.0), (1.0, 3.0), (-0.5, 2.5), Tol::witness()),
        ),
        (
            "one foot of a bridge",
            brick((-1.0, 0.5), (0.25, 0.75), (0.0, 0.5), Tol::witness()),
            bridge(),
        ),
    ];
    let tol = Tol::witness();
    rows.into_iter()
        .map(|(name, a, b)| (name, finished(name, a, tol), finished(name, b, tol)))
        .collect()
}

/// Pin 1: realized candidate set ⊇ idealized accepted set, both
/// directions, every scenario.
#[test]
fn realized_candidates_superset_of_idealized_accepted() {
    for (name, a, b) in scenarios() {
        let (r_ab, r_ba) =
            sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).unwrap();
        let (i_ab, i_ba) =
            sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
        assert_eq!(
            r_ab.lost_accepted(&i_ab),
            vec![],
            "{name}: A→B lost accepted pairs"
        );
        assert_eq!(
            r_ba.lost_accepted(&i_ba),
            vec![],
            "{name}: B→A lost accepted pairs"
        );
        // The realized examined sequence is a restriction of the
        // idealized one (same exact path, fewer candidates).
        assert!(
            r_ab.is_restriction_of(&i_ab),
            "{name}: A→B realized examined sequence is not a restriction of the idealized one"
        );
        assert!(
            r_ba.is_restriction_of(&i_ba),
            "{name}: B→A realized examined sequence is not a restriction of the idealized one"
        );
    }
}

/// The tree must actually PRUNE somewhere (evidence the realized path
/// engages): disjoint operands examine strictly fewer pairs.
#[test]
fn disjoint_bodies_are_pruned() {
    let a: Body<f64> = brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let b: Body<f64> = brick((5.0, 6.0), (5.0, 6.0), (5.0, 6.0), Tol::witness());
    let (r_ab, r_ba) = sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).unwrap();
    let (i_ab, i_ba) =
        sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
    assert_eq!(r_ab.examined().len() + r_ba.examined().len(), 0);
    assert!(i_ab.examined().len() + i_ba.examined().len() > 0);
}

/// A boolean run, and what its record holds a leaf of a drive to: its
/// decisions, and the candidates its searches left standing.
type Recorded = (
    Result<BooleanResult<f64>, topo::BooleanError>,
    (Vec<Verdict>, Vec<Mark>),
);

fn recorded(
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    strategy: SweepStrategy,
) -> Recorded {
    let bracket = Bracket::open();
    let out = boolean_op_with(op, a, b, strategy, Tol::witness());
    let mut record = bracket.finish();
    record.marks.retain(|m| m.candidate().is_some());
    (out, (record.verdicts, record.marks))
}

/// Pin 2: full boolean results bit-equal through either strategy —
/// same bodies, same bytes (`Debug` form, the D9 pin), for every op
/// and scenario, declared flush contacts included. Split per the fix
/// pass (item 4): known-good rows must be `Ok` and their PAYLOADS
/// byte-equal — a both-`Err` row can no longer pass silently; the
/// explicitly-listed expected refusals must be `Err` on BOTH sides
/// with byte-equal refusals. **The records are equal too**: the
/// idealized sweep reads every pair the tree passes by, and reads each
/// clear, so neither it nor a wide leaf's boxes leave a decision the
/// realized sweep lacks. Red where a clear pair is kept, or where a pair
/// the sweep builds from is called clear.
#[test]
fn results_bit_equal_realized_vs_idealized() {
    // Typed refusals, listed by hand and re-derived if a scenario
    // changes: (scenario, op) rows whose result is an expected
    // refusal in BOTH strategies (probed; each is a genuine kernel
    // refusal, not a suite artifact).
    let expected_refusals: &[(&str, BooleanOp)] = &[
        // (Empty: the flush-stacked UNION builds through the join,
        // identically in both strategies; its Ok payloads ride the
        // byte-equality assertion below like every green row.)
    ];
    for (name, a, b) in scenarios() {
        for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
            let (real, kept) = recorded(op, &a, &b, SweepStrategy::Realized);
            let (ideal, kept_ideal) = recorded(op, &a, &b, SweepStrategy::Idealized);
            assert_eq!(
                kept, kept_ideal,
                "{name} / {op:?}: a pair the boxes pass by left its decisions where the \
                 sweep read it"
            );
            let refusal_row = expected_refusals.contains(&(name, op));
            match (&real, &ideal) {
                (Ok(r), Ok(i)) => {
                    assert!(!refusal_row, "{name} / {op:?}: expected refusal, got Ok");
                    assert_eq!(
                        format!("{r:?}"),
                        format!("{i:?}"),
                        "{name} / {op:?}: Ok payloads diverged"
                    );
                    // The vacuity guard's other half: Empty is only
                    // legitimate where a regularized result IS empty
                    // (measure-zero contact / disjoint intersects).
                    let empty_ok = matches!(
                        (name, op),
                        ("disjoint bricks", BooleanOp::Intersect)
                            | ("flush-stacked bricks", BooleanOp::Intersect)
                            | ("corner kiss", BooleanOp::Intersect)
                    );
                    assert!(
                        matches!(r, BooleanResult::Body(_)) || empty_ok,
                        "{name} / {op:?}: unexpectedly empty result"
                    );
                }
                (Err(re), Err(ie)) => {
                    assert!(
                        refusal_row,
                        "{name} / {op:?}: BOTH strategies refused but the row is not \
                         listed as an expected refusal — pin 2 must not pass vacuously \
                         (realized: {re:?})"
                    );
                    assert_eq!(
                        format!("{re:?}"),
                        format!("{ie:?}"),
                        "{name} / {op:?}: refusals diverged"
                    );
                }
                _ => panic!(
                    "{name} / {op:?}: strategies disagree about success: \
                     realized {real:?} vs idealized {ideal:?}"
                ),
            }
        }
    }
}

/// Pin 3: plant one face box empty and the superset comparator MUST
/// report the loss — proof the suite can fail.
#[test]
fn planted_degradation_is_caught() {
    let a: Body<f64> = brick((0.0, 4.0), (0.0, 2.0), (0.0, 2.0), Tol::witness());
    let b: Body<f64> = brick((1.0, 3.0), (-1.0, 3.0), (1.0, 3.0), Tol::witness());
    let (i_ab, _) = sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
    let &(_, face) = i_ab
        .accepted()
        .first()
        .expect("crossing bricks accept A→B events");
    let plant = PlantedDegradation { face };
    let (r_ab, _) =
        sweep_traces(&a, &b, SweepStrategy::Realized, Some(plant), Tol::witness()).unwrap();
    let missing = r_ab.lost_accepted(&i_ab);
    assert!(
        missing.iter().any(|&(_, f)| f == face),
        "planted-empty face box must lose its accepted pairs (got {missing:?})"
    );
}

// ---- fix-pass item 1: the sweep_pad derivation, PINNED ----

/// The flush-tower fixture: A = [0,1]³, B = laterally-shrunk brick
/// hovering `gap` above A's top face — the ONLY near-contact is B's
/// bottom vertices against A's top face plane (side planes are ≥0.25
/// apart, definite at every ε row).
fn tower(gap: f64) -> (Body<f64>, Body<f64>) {
    (
        brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
        brick(
            (0.25, 0.75),
            (0.25, 0.75),
            (1.0 + gap, 2.0 + gap),
            Tol::witness(),
        ),
    )
}

/// Pin 1(a): accepted / escalated / examined / pruned transitions land
/// exactly where `boxes::sweep_pad`'s derivation says. Gaps are in
/// units of the run band (zero = ε, escalate = K·ε, pad = escalate +
/// 2·zero), so the pin holds at every ε row.
#[test]
fn sweep_pad_derivation_transitions() {
    let tol = geom_core::Tol::witness().get();
    let (zero, escalate) = (tol.eps, tol.k * tol.eps);
    let pad = escalate + 2.0 * zero;

    // Accepted: gap ≤ zero (the decide's inclusive coincidence zone).
    // Interior points only: an exactly-threshold gap lands on either
    // side after the construction arithmetic's own rounding (the
    // margin reaches the decide through profile/extrude evaluation),
    // so the derivation's INEQUALITIES are pinned via interior gaps.
    for gap in [0.0, 0.25 * zero, 0.75 * zero] {
        let (a, b) = tower(gap);
        let (r_ab, r_ba) =
            sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).unwrap();
        let (i_ab, i_ba) =
            sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
        assert!(
            !r_ab.accepted().is_empty() || !r_ba.accepted().is_empty(),
            "gap {gap:e}: flush contact must be accepted"
        );
        assert_eq!(r_ab.lost_accepted(&i_ab), vec![], "gap {gap:e}");
        assert_eq!(r_ba.lost_accepted(&i_ba), vec![], "gap {gap:e}");
    }

    // Escalated: gap strictly inside (zero, escalate) — BOTH
    // strategies refuse (the boxes overlap: escalate < pad, so the
    // tree never hides an in-band margin here).
    let mid = 0.5 * (zero + escalate);
    let (a, b) = tower(mid);
    assert!(
        sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).is_err(),
        "in-band gap must escalate (realized)"
    );
    assert!(
        sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).is_err(),
        "in-band gap must escalate (idealized)"
    );

    // Examined-not-accepted: escalate ≤ gap ≤ 2·pad (each side is
    // padded by `pad`, so box reach is 2·pad plus outward ulps).
    // Interior points again (2·escalate, not escalate — see above).
    for gap in [2.0 * escalate, pad, 2.0 * pad] {
        let (a, b) = tower(gap);
        let (r_ab, r_ba) =
            sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).unwrap();
        assert!(
            !r_ab.examined().is_empty() || !r_ba.examined().is_empty(),
            "gap {gap:e}: still a candidate inside 2·pad"
        );
        assert!(
            r_ab.accepted().is_empty() && r_ba.accepted().is_empty(),
            "gap {gap:e}: definitely-separate gap must accept nothing"
        );
    }

    // Pruned: beyond 2·pad the pair space empties under the tree
    // while the idealized scan still walks it.
    let (a, b) = tower(4.0 * pad);
    let (r_ab, r_ba) = sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness()).unwrap();
    let (i_ab, i_ba) =
        sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
    assert_eq!(
        r_ab.examined().len() + r_ba.examined().len(),
        0,
        "beyond 2·pad the tree prunes everything"
    );
    assert!(i_ab.examined().len() + i_ba.examined().len() > 0);
    assert!(i_ab.accepted().is_empty() && i_ba.accepted().is_empty());
}

/// Pin 1(b): the suite CATCHES a pad regression — at pad = 0 the
/// tolerance-zone contact (gap = 0.5·zero, accepted by the exact
/// predicates) is pruned, and the superset comparator reports it.
#[test]
fn pad_zero_regression_is_caught() {
    let gap = 0.5 * geom_core::Tol::witness().get().eps;
    let (a, b) = tower(gap);
    let (i_ab, i_ba) =
        sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness()).unwrap();
    let (r_ab, r_ba) = sweep_traces_with_pad(
        &a,
        &b,
        SweepStrategy::Realized,
        None,
        Some(0.0),
        Tol::witness(),
    )
    .unwrap();
    let lost = r_ab.lost_accepted(&i_ab).len() + r_ba.lost_accepted(&i_ba).len();
    assert!(
        lost > 0,
        "pad = 0 must LOSE the tolerance-zone contact and the comparator must say so"
    );
}

// ---- fix-pass item 8: the documented error-channel divergence, PINNED ----

/// Bricks grazing an INFINITE face plane far from the face itself:
/// A sits laterally 4 m from B, with A's bottom exactly `k·zero`
/// above the plane of B's top face. The reduce module docs promise:
/// pruning can drop only spurious escalations, never a value — so
///
/// - k < 1 (coincidence zone): idealized examines the pair, classifies
///   the endpoint against the face, gets a definite lateral `Out` —
///   both strategies agree green; results bit-equal.
/// - 1 < k < K (the ambiguity band): idealized ESCALATES on the
///   grazing side margin; realized prunes the pair and completes —
///   EXACTLY the documented error-channel divergence, pinned here.
/// - k > K (definite): both green, results bit-equal.
#[test]
fn grazing_infinite_plane_divergence_is_exactly_as_documented() {
    let tol = geom_core::Tol::witness().get();
    let zero = tol.eps;
    // Multipliers straddling the band edges (K = tol.k, default 10);
    // interior points only (threshold-exact gaps are fp-fragile
    // through the construction arithmetic — see the pad pin above).
    assert!(
        tol.k > 5.0 && tol.k < 20.0,
        "band pin assumes default-ish K"
    );
    for k in [0.5, 2.0, 5.0, 9.0, 20.0] {
        let d = k * zero;
        let a = finished(
            "the far brick",
            brick::<f64>((5.0, 6.0), (0.0, 1.0), (1.0 + d, 2.0 + d), Tol::witness()),
            Tol::witness(),
        );
        let b = finished(
            "the unit brick",
            brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
            Tol::witness(),
        );
        let realized = sweep_traces(&a, &b, SweepStrategy::Realized, None, Tol::witness());
        let idealized = sweep_traces(&a, &b, SweepStrategy::Idealized, None, Tol::witness());
        let (r_ab, r_ba) = realized.expect("realized never examines the remote pair");
        assert_eq!(
            r_ab.examined().len() + r_ba.examined().len(),
            0,
            "k = {k}: laterally-remote pair must be pruned"
        );
        if k > 1.0 && k < tol.k {
            let err = idealized.expect_err("in-band grazing margin must escalate idealized");
            assert!(
                format!("{err:?}").contains(topo::ReduceRead::VertexFaceSide.key()),
                "k = {k}: the escalation is the grazing side test, got {err:?}"
            );
        } else {
            let (i_ab, i_ba) = idealized.expect("out-of-band grazing is green idealized");
            assert!(i_ab.examined().len() + i_ba.examined().len() > 0);
            assert!(
                i_ab.accepted().is_empty() && i_ba.accepted().is_empty(),
                "k = {k}: a remote graze must accept nothing"
            );
        }
        // The VALUE-channel pin: out of band the full boolean is
        // byte-equal through either strategy. IN band the idealized
        // sweep refuses at its grazing side test, and the realized one,
        // having pruned the remote pair, answers: the operands are
        // disjoint, and every containment witness reads `Out`
        // (`every_grazing_witness_reads_out_against_the_far_brick`).
        for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
            let real = boolean_op_with(op, &a, &b, SweepStrategy::Realized, Tol::witness());
            let ideal = boolean_op_with(op, &a, &b, SweepStrategy::Idealized, Tol::witness());
            if k > 1.0 && k < tol.k {
                let re = real.unwrap_or_else(|e| panic!("k = {k} / {op:?}: realized: {e:?}"));
                let volume = re.body().map(|bb| {
                    topo::test_support::pinned_volume("the measured body", &bb.body, Tol::witness())
                        .volume
                });
                let disjoint = match op {
                    BooleanOp::Union => Some(2.0),
                    BooleanOp::Intersect => None,
                    BooleanOp::Subtract => Some(1.0),
                };
                assert!(
                    match (volume, disjoint) {
                        (Some(v), Some(w)) => (v - w).abs() < 1e-9,
                        (None, None) => true,
                        _ => false,
                    },
                    "k = {k} / {op:?}: the disjoint answer, got volume {volume:?}"
                );
                let ie = ideal.expect_err("in-band idealized refuses at the sweep");
                assert!(
                    format!("{ie:?}").contains(topo::ReduceRead::VertexFaceSide.key()),
                    "k = {k} / {op:?}: idealized refusal site, got {ie:?}"
                );
            } else {
                assert_eq!(
                    format!("{:?}", real.unwrap()),
                    format!("{:?}", ideal.unwrap()),
                    "k = {k} / {op:?}: value channel diverged"
                );
            }
        }
    }
}

/// The grazing pose above, read witness by witness: every witness the
/// shell ladder can offer — each corner, edge midpoint and face centre
/// of either brick — reads `Out` against the other brick, at every gap
/// in the band. Each sits within the band of a carrier of the other's
/// faces (A's bottom, B's top, the side planes both share) while 4 m or
/// more from the face itself; a reading in band of a far face, or of a
/// ray's hit near a far face's loop, would refuse here instead.
#[test]
fn every_grazing_witness_reads_out_against_the_far_brick() {
    let tol = Tol::witness();
    let zero = tol.get().eps;
    let band = geom_core::Band::linear(tol).unwrap();
    for k in [2.0, 5.0, 9.0] {
        let d = k * zero;
        let ranges_a = [(5.0, 6.0), (0.0, 1.0), (1.0 + d, 2.0 + d)];
        let ranges_b = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
        let body = |r: [(f64, f64); 3]| -> Body<f64> { brick(r[0], r[1], r[2], tol) };
        for (name, own, other) in [
            ("A against B", ranges_a, body(ranges_b)),
            ("B against A", ranges_b, body(ranges_a)),
        ] {
            let at = |r: (f64, f64), i: usize| [r.0, 0.5 * (r.0 + r.1), r.1][i];
            for (i, j, l) in (0..27).map(|n| (n / 9, (n / 3) % 3, n % 3)) {
                if (i, j, l) == (1, 1, 1) {
                    continue; // the centre is no witness
                }
                let q = geom_core::Point3::new(at(own[0], i), at(own[1], j), at(own[2], l));
                let got = topo::point_in_solid(&other, q, band, tol);
                assert!(
                    matches!(got, Ok(topo::SolidContainment::Out)),
                    "k = {k}, {name}: witness {q:?} reads {got:?}, not Out"
                );
            }
        }
    }
}
