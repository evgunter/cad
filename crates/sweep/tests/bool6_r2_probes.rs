//! Review probes for the per-slab stacking fold (BOOL-6, issue 368).
//!
//! Additive rows written against the frozen head. Each row names the
//! claim it attacks; none is a spec row.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_spine_places;
use geom_core::k_stats::Bracket;
use geom_core::{Point2, Tol};
use profile::RawLoop;
use sweep::ProfileLoop;
use sweep::test_support::{loft_prism_sections, stacked_at};
use sweep::{LoftError, SkinError, loft_body};

use crate::common;
use common::quad;

fn four_squares() -> Vec<sweep::Section> {
    vec![loft_prism_sections()[0].clone(); 4]
}

/// A 4-section stack whose middle slab steps by EXACTLY `step`: the
/// slab's base sits at z = 0 so `(0 + step) - 0` is `step` bit for
/// bit, the four identical displacements sum to `4·step` exactly and
/// divide back to `step` exactly. The fold's margin IS `step`.
fn middle_step(step: f64) -> Result<(), LoftError> {
    let places = stacked_at(&[-1.0, 0.0, step, 1.0]);
    loft_body::<f64>(
        &four_squares(),
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .map(|_| ())
}

fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}
fn next_down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

/// **Claim 2 attack: one slab exactly at each band edge.** The band is
/// `|m| ≤ ε ⇒ Zero`, `|m| ≥ K·ε ⇒ definite`, strictly between ⇒
/// escalate. Every edge and both its neighbours, at the run's own ε.
#[test]
fn r2_middle_slab_at_every_band_edge_at_the_run_band() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let zero_edge = eps;
    let escalate_edge = k * eps;
    let degenerate = |s: f64| match middle_step(s) {
        Err(LoftError::DegenerateStacking { slab }) => assert_eq!(slab, 1, "step {s:e}"),
        other => panic!("step {s:e}: expected DegenerateStacking slab 1, got {other:?}"),
    };
    let escalates = |s: f64| match middle_step(s) {
        Err(LoftError::CornerEscalated {
            slab,
            corner,
            source,
            ..
        }) => {
            assert_eq!((slab, corner), (1, 0), "step {s:e}");
            assert_eq!(
                source.predicate,
                Some(sweep::LoftRead::CornerPinned.erased()),
                "step {s:e}"
            );
        }
        other => panic!("step {s:e}: expected CornerEscalated slab 1, got {other:?}"),
    };
    let builds = |s: f64| match middle_step(s) {
        Ok(()) => {}
        other => panic!("step {s:e}: expected a build, got {other:?}"),
    };
    degenerate(0.5 * zero_edge);
    degenerate(next_down(zero_edge));
    degenerate(zero_edge);
    escalates(next_up(zero_edge));
    escalates(0.5 * (zero_edge + escalate_edge));
    escalates(next_down(escalate_edge));
    builds(escalate_edge);
    builds(next_up(escalate_edge));
    builds(2.0 * escalate_edge);
    // The same edges reversed: the sign is read off the margin, the
    // magnitude off the band.
    match middle_step(-escalate_edge) {
        Err(LoftError::ReversedStacking { slab }) => assert_eq!(slab, 1),
        other => panic!("expected ReversedStacking slab 1, got {other:?}"),
    }
    escalates(-next_down(escalate_edge));
    degenerate(-zero_edge);
}

/// The same edges at the certified scalar. The margin is not an exact
/// interval there (the lift and the world transform round outward),
/// so the exact edges are RECORDED rather than pinned, and only the
/// off-edge steps are asserted to agree with the f64 lane: the stacking
/// door's three refusals, and for the step it passes, the refusal the
/// loft meets after it.
#[test]
fn r2_middle_slab_band_edges_at_interval() {
    use geom_core::Interval;
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let run = |s: f64| {
        loft_body::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&four_squares()),
            &sweep::test_support::lift_places::<Interval>(
                &stacked_at(&[-1.0, 0.0, s, 1.0]),
                geom_core::Tol::witness(),
            ),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        )
        .map(|_| ())
    };
    for (name, s) in [
        ("0.5eps", 0.5 * eps),
        ("eps", eps),
        ("next_up(eps)", next_up(eps)),
        ("mid", 0.5 * (eps + k * eps)),
        ("next_down(K eps)", next_down(k * eps)),
        ("K eps", k * eps),
        ("2 K eps", 2.0 * k * eps),
        ("-K eps", -(k * eps)),
    ] {
        println!("R2 interval step {name} = {s:e}: {:?}", run(s));
    }
    assert!(matches!(
        run(0.5 * eps),
        Err(LoftError::DegenerateStacking { slab: 1 })
    ));
    assert!(matches!(
        run(0.5 * (eps + k * eps)),
        Err(LoftError::CornerEscalated { slab: 1, .. })
    ));
    // Past the door, the skin's interior knot is a chord-length
    // parameter, an enclosure at `Interval` that no carrier holds yet
    // (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
    // The refusal is pinned so the row goes red when that lands: once
    // the loft builds, this step asserts `is_ok()`.
    match run(2.0 * k * eps) {
        Err(LoftError::Skin(SkinError::Structure(e)))
            if matches!(
                e.refusal(),
                geom_core::spline::SplineError::CarrierKnotNotAPoint { .. }
            ) => {}
        other => panic!(
            "a step past the band passes the stacking door and refuses at the carrier's \
             door; once it lofts, assert that here: {other:?}"
        ),
    }
    assert!(matches!(
        run(-2.0 * k * eps),
        Err(LoftError::ReversedStacking { slab: 1 })
    ));
}

/// **Claim 2 attack: the top loop's vertex ORDER rotated relative to
/// the base's.** A 2×1 rectangle lofted onto the same rectangle turned
/// a quarter turn in its own plane, written from the image of the
/// base's first corner: the canonical start is the authored one, so
/// the by-index pairing is the quarter turn the author drew. The mean displacement is the centroid displacement whatever
/// the pairing (a sum of differences telescopes), so the verdict is
/// the centroid's: builds at 1, reversed at −1 — the verdicts the
/// un-rotated stack gives. At ε/2 the two rectangles cross in one
/// plane, which the clearance names before the step is read.
#[test]
fn r2_a_rotated_top_loop_still_measures_the_centroid() {
    let rect = quad([(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
    let turned = quad([(0.5, -1.0), (0.5, 1.0), (-0.5, 1.0), (-0.5, -1.0)]);
    let sections = vec![rect, turned];
    let at = |z: f64| stacked_at(&[0.0, z]);
    let tol = Tol::witness();
    let a = loft_body::<f64>(&sections, &at(1.0), &sweep::LoftMatch::InOrder, 1, tol);
    assert!(a.is_ok(), "turned quarter: {:?}", a.err());
    assert!(matches!(
        loft_body::<f64>(
            &sections,
            &at(0.5 * tol.eps()),
            &sweep::LoftMatch::InOrder,
            1,
            tol
        ),
        Err(LoftError::SectionsTouch {
            slab: 0,
            segments: [
                sweep::LoopSegment {
                    loop_index: 0,
                    segment: 0
                },
                sweep::LoopSegment {
                    loop_index: 0,
                    segment: 0
                }
            ],
            shared: 0,
        })
    ));
    assert!(matches!(
        loft_body::<f64>(&sections, &at(-1.0), &sweep::LoftMatch::InOrder, 1, tol),
        Err(LoftError::ReversedStacking { slab: 0 })
    ));
    // And a 45° turn of a square (a twisted loft), three sections.
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let sq = quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    let diamond = quad([
        (0.0, -h * 2.0),
        (h * 2.0, 0.0),
        (0.0, h * 2.0),
        (-h * 2.0, 0.0),
    ]);
    let twisted = vec![sq.clone(), diamond, sq];
    let t = loft_body::<f64>(
        &twisted,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    );
    assert!(t.is_ok(), "twisted: {:?}", t.err());
}

/// **Claim 2 attack: sections with different vertex counts.** The
/// match refuses them before the fold can pair anything; the fold's own `next.len() != base.len()` arm is not
/// reachable through `loft_body`.
#[test]
fn r2_differing_vertex_counts_are_the_matchs_refusal() {
    let pent = vec![ProfileLoop::polygon(
        [
            (1.0, 0.0),
            (0.3, 0.95),
            (-0.8, 0.59),
            (-0.8, -0.59),
            (0.3, -0.95),
        ]
        .iter()
        .map(|&(x, y)| Point2::new(x, y)),
    )];
    let sections = vec![loft_prism_sections()[0].clone(), pent];
    match loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    ) {
        Err(LoftError::Skin(SkinError::Match(sweep::MatchError::VertexCounts {
            counts, ..
        }))) => {
            assert_eq!(counts, [(0, 4), (1, 5)]);
        }
        other => panic!("expected the match's refusal, got {other:?}"),
    }
}

/// **Claim 6: the door mints `2(k − 1)` `sweep::LoftRead::Stacking` samples per
/// loft**, two per slab — and stops at the first non-positive verdict,
/// so a refusal at slab 1's base decide of four sections leaves THREE
/// verdicts. The door reads each slab whole before the next, and a slab
/// in band escalates at its first corner (`sweep::LoftRead::CornerPinned`), before
/// its own step: slab 0 read whole (four corners decided, its two
/// `sweep::LoftRead::Stacking` samples), then slab 1's first corner escalates.
#[test]
fn r2_the_door_mints_two_samples_per_slab_and_stops_at_the_first_refusal() {
    let count_of = |name: geom_core::Predicate, run: &dyn Fn()| {
        let b = Bracket::open();
        run();
        let rec = b.finish();
        let v = rec.verdicts.iter().filter(|v| v.predicate == name).count();
        let e = rec
            .escalations
            .iter()
            .filter(|e| e.source.predicate == Some(name))
            .count();
        (v, e)
    };
    let count = |run: &dyn Fn()| count_of(sweep::LoftRead::Stacking.erased(), run);
    let tol = Tol::witness();
    let five = vec![loft_prism_sections()[0].clone(); 5];
    assert_eq!(
        count(&|| {
            loft_body::<f64>(
                &five,
                &stacked_at(&[0.0, 1.0, 2.0, 3.0, 4.0]),
                &sweep::LoftMatch::InOrder,
                2,
                tol,
            )
            .unwrap();
        }),
        (8, 0)
    );
    assert_eq!(
        count(&|| {
            loft_body::<f64>(
                &five[..2],
                &stacked_at(&[0.0, 1.0]),
                &sweep::LoftMatch::InOrder,
                1,
                tol,
            )
            .unwrap();
        }),
        (2, 0)
    );
    assert_eq!(
        count(&|| {
            let _ = loft_body::<f64>(
                &five[..4],
                &stacked_at(&[0.0, 1.0, 0.5, 2.0]),
                &sweep::LoftMatch::InOrder,
                2,
                tol,
            );
        }),
        (3, 0)
    );
    let mid = 0.5 * (1.0 + tol.k()) * tol.eps();
    let in_band = || {
        let _ = loft_body::<f64>(
            &five[..4],
            &stacked_at(&[-1.0, 0.0, mid, 1.0]),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        );
    };
    assert_eq!(count(&in_band), (2, 0));
    assert_eq!(
        count_of(sweep::LoftRead::CornerPinned.erased(), &in_band),
        (4, 1)
    );
}

/// **What the fold newly admits.** A unit-radius circular spine past a
/// full turn returns through its own start: the suite's own
/// `2.2π / 17 stations` row lofts a tube that passes through itself.
/// This row records what the tiers say about that body — the fold is
/// local by ruling, so this is not the fold's to refuse, but the PR
/// presents 9.0 and 13.0 rad as plain wins and nothing downstream
/// says otherwise.
#[test]
fn r2_a_spine_past_a_full_turn_builds_a_self_overlapping_body() {
    let sections = vec![quad([(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)]); 17];
    let tol = Tol::witness();
    let curl = 2.2 * core::f64::consts::PI;
    let built = loft_body::<f64>(
        &sections,
        &arc_spine_places(curl, 17),
        &sweep::LoftMatch::InOrder,
        3,
        tol,
    )
    .expect("the suite's own row says this builds");
    let g = topo::validate_geometric(&built.body, tol);
    println!("R2 self-overlap: tier-3 says {g:?}");
    assert!(topo::validate(&built.body).is_ok());
    assert!(topo::validate_closed(&built.body).is_ok());
}
