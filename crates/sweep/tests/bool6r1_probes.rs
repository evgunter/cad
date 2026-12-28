//! **BOOL-6 review probes (R1)** — executed checks of the per-slab
//! stacking fold, written by a reviewer and not by the implementing
//! lane.
//!
//! What these rows add to `bool6_per_slab_stacking.rs` is the
//! POPULATION and the EDGES: how many `sweep::LoftRead::Stacking` samples one loft
//! now mints, whether the slab margin is the step itself at the band's
//! two edges, whether the fold's vertex PAIRING carries any
//! information, and what a pair of sections with different vertex
//! counts reaches.
//!
//! Two of these rows are not here: `a_spine_curled_past_pi_still_faces_out_everywhere`
//! and `a_curl_past_a_full_turn_refuses_where_the_spine_revisits_itself`
//! were taken into the unit's own suite at the fix pass, on the
//! ruling that the accept side's orientation and the self-overlap the
//! fold newly reaches are acceptance facts and not review probes.
//! They are marked as adopted from here at their new home.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_spine_places;
use geom_core::k_stats::Bracket;
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::{Point2, Tol};
use profile::RawLoop;
use profile::SketchPlane;
use sweep::test_support::{loft_prism_sections, stacked_at};
use sweep::{LoftError, loft_body};

use crate::common;
use common::quad;

/// A small square section, far smaller than any spine radius here.
fn sq() -> sweep::Section {
    quad([(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)])
}

/// The same square, authored starting one corner later — the SAME
/// point set and the same winding, a rotated traversal order.
fn sq_rotated() -> sweep::Section {
    quad([(0.05, -0.05), (0.05, 0.05), (-0.05, 0.05), (-0.05, -0.05)])
}

/// Lofts the arc-spine family at one curl, keeping the body.
fn arc_spine_lofted(curl: f64, stations: usize) -> Result<sweep::Lofted<f64>, LoftError> {
    let sections = vec![sq(); stations];
    let v_degree = stations.min(4) - 1;
    loft_body::<f64>(
        &sections,
        &arc_spine_places(curl, stations),
        &sweep::LoftMatch::InOrder,
        v_degree,
        Tol::witness(),
    )
}

fn arc_spine_loft(curl: f64, stations: usize) -> Result<(), LoftError> {
    arc_spine_lofted(curl, stations).map(|_| ())
}

/// A forward stack of `k` equal sections one metre apart.
fn forward_stack(k: usize) -> (Vec<sweep::Section>, Vec<SketchPlane<f64>>) {
    #[allow(clippy::cast_precision_loss)]
    let zs: Vec<f64> = (0..k).map(|i| i as f64).collect();
    (vec![sq(); k], stacked_at(&zs))
}

/// Counts the `sweep::LoftRead::Stacking` verdicts one closure mints, and returns
/// them in decision order.
fn stacking_verdicts(run: impl FnOnce()) -> Vec<Sign> {
    let bracket = Bracket::open();
    run();
    bracket
        .finish()
        .verdicts
        .iter()
        .filter(|v| v.predicate == sweep::LoftRead::Stacking.erased())
        .map(|v| v.sign)
        .collect()
}

/// **The population: two `sweep::LoftRead::Stacking` samples per SLAB**, one per
/// section normal the slab spans, all Positive on a forward stack.
#[test]
fn the_fold_mints_two_loft_stacking_verdicts_per_slab() {
    for k in [2usize, 3, 4, 5, 9, 17] {
        let (sections, places) = forward_stack(k);
        let v_degree = k.min(4) - 1;
        let signs = stacking_verdicts(|| {
            let out = loft_body::<f64>(
                &sections,
                &places,
                &sweep::LoftMatch::InOrder,
                v_degree,
                Tol::witness(),
            );
            assert!(out.is_ok(), "the forward stack of {k} sections builds");
        });
        assert_eq!(
            signs.len(),
            2 * (k - 1),
            "{k} sections must mint {} sweep::LoftRead::Stacking samples, got {signs:?}",
            2 * (k - 1)
        );
        assert!(
            signs.iter().all(|s| *s == Sign::Positive),
            "every slab of a forward stack is Positive, got {signs:?}"
        );
    }
}

/// **The two-section slab margin IS the step**, at both band edges.
/// A pure `+z` stack of a 4-vertex square sums four copies of
/// `(0, 0, step)` and divides by four, so the margin the fold hands
/// `sweep::LoftRead::Stacking` must be `step` to the bit — and the loft's verdict
/// must therefore agree with `decide` called on `Margin::of(step)`
/// directly, at ε, at `K·ε`, and either side of both. If the fold had
/// rescaled, re-normalised or re-ordered anything, these rows are
/// where it would show.
#[test]
fn the_two_section_slab_margin_is_the_step_itself() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let (eps, k) = (tol.eps(), tol.k());
    for step in [
        0.5 * eps,
        eps,
        1.0001 * eps,
        0.5 * (1.0 + k) * eps,
        k * eps,
        1.0001 * k * eps,
        1.0,
    ] {
        let sections = vec![sq(), sq()];
        let stack = stacked_at(&[0.0, step]);
        // The loft's own verdict: a slab no thicker than `(K + 1)ε` has an
        // edge that is nowhere past the band of a face it leaves, and the
        // question of its finish refuses it for that.
        let got = topo::test_support::answered_unasked(|| {
            loft_body::<f64>(&sections, &stack, &sweep::LoftMatch::InOrder, 1, tol).map(|_| ())
        });
        let want = geom_core::k_stats::decide(sweep::LoftRead::Stacking, Margin::of(step), band);
        match (want, &got) {
            (Ok(Sign::Positive), Ok(())) => {}
            (Ok(Sign::Zero), Err(LoftError::DegenerateStacking { slab: 0 })) => {}
            (Ok(Sign::Negative), Err(LoftError::ReversedStacking { slab: 0 })) => {}
            (Err(_), Err(LoftError::CornerEscalated { slab: 0, .. })) => {}
            _ => panic!("step {step:e}: decide said {want:?}, the loft said {got:?}"),
        }
    }
}

/// **A reversed two-section loft still names slab 0.**
#[test]
fn a_reversed_two_section_loft_names_slab_zero() {
    let sections = vec![sq(), sq()];
    match loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, -1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    ) {
        Err(LoftError::ReversedStacking { slab: 0 }) => {}
        other => panic!("expected ReversedStacking naming slab 0, got {other:?}"),
    }
}

/// **The band edge inside a forward stack, at whatever ε the run
/// commits.** Three interior steps — one below ε, one at the band's
/// midpoint, one above `K·ε` — inside an otherwise honest stack, each
/// asserted against `decide` on the same number. Run at three ε rows
/// this pins that the fold's band tracks the run's tolerance rather
/// than a digit written into the fold.
#[test]
fn an_interior_slab_at_the_band_edges_tracks_the_run_band() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let (eps, k) = (tol.eps(), tol.k());
    for step in [0.5 * eps, 0.5 * (1.0 + k) * eps, 2.0 * k * eps] {
        let sections = vec![sq(), sq(), sq(), sq()];
        let places = stacked_at(&[0.0, 1.0, 1.0 + step, 2.0]);
        let got =
            loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol).map(|_| ());
        let want = geom_core::k_stats::decide(sweep::LoftRead::Stacking, Margin::of(step), band);
        match (want, &got) {
            (Ok(Sign::Positive), Ok(())) => {}
            (Ok(Sign::Zero), Err(LoftError::DegenerateStacking { slab: 1 })) => {}
            (Ok(Sign::Negative), Err(LoftError::ReversedStacking { slab: 1 })) => {}
            (Err(_), Err(LoftError::CornerEscalated { slab: 1, .. })) => {}
            _ => panic!("interior step {step:e}: decide said {want:?}, loft said {got:?}"),
        }
    }
}

/// **The fold's vertex PAIRING carries no information** — and this is
/// an algebraic identity, not a defeated attack. A sum of differences
/// over a full zip telescopes to the difference of the two sums, so
/// the margin is the vertex CENTROID's displacement and no
/// correspondence can change it. The row executes the identity so the
/// docs' phrase "mean top-vertex displacement" is not read as a claim
/// about pairing.
///
/// The same two stacks, one with the top square authored from a
/// different corner, decide identically.
#[test]
fn a_rotated_top_traversal_decides_identically() {
    let tol = Tol::witness();
    for (zs, tag) in [(vec![0.0, 1.0], "forward"), (vec![0.0, -1.0], "reversed")] {
        let places = stacked_at(&zs);
        let straight = loft_body::<f64>(&[sq(), sq()], &places, &sweep::LoftMatch::InOrder, 1, tol)
            .map(|_| ());
        let rotated = loft_body::<f64>(
            &[sq(), sq_rotated()],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol,
        )
        .map(|_| ());
        let (a, b) = (
            stacking_verdicts(|| {
                let _ =
                    loft_body::<f64>(&[sq(), sq()], &places, &sweep::LoftMatch::InOrder, 1, tol);
            }),
            stacking_verdicts(|| {
                let _ = loft_body::<f64>(
                    &[sq(), sq_rotated()],
                    &places,
                    &sweep::LoftMatch::InOrder,
                    1,
                    tol,
                );
            }),
        );
        assert_eq!(
            a, b,
            "{tag}: rotating the top traversal changed the stacking verdicts \
             ({a:?} vs {b:?}); straight={straight:?} rotated={rotated:?}"
        );
    }
}

/// **Sections with different vertex counts never reach the fold.** The
/// fold's own guard is `next.len() != base.len()` →
/// `SectionStructure`; this row records which door actually answers a
/// triangle stacked under a square, so a reader knows whether that
/// guard is reachable through the public surface at all.
#[test]
fn a_triangle_under_a_square_is_refused_before_the_fold() {
    let tri = vec![sweep::ProfileLoop::polygon(
        [
            Point2::new(-0.05, -0.05),
            Point2::new(0.05, -0.05),
            Point2::new(0.0, 0.05),
        ]
        .into_iter(),
    )];
    let out = loft_body::<f64>(
        &[tri, sq()],
        &stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    );
    assert!(
        out.is_err(),
        "a 3-vertex section under a 4-vertex one must refuse, got {out:?}"
    );
    println!("   triangle-under-square refuses: {:?}", out.err());
}

/// **The straddle set the PR's table names, executed.** Curls 3.5,
/// 4.7 and 6.0 at 17 stations build. 9.0 and 13.0 pass a full turn, so
/// the spine revisits its own body, and the loft's at-rest finish
/// refuses them where it does ([`common::refused_a_turn_apart`]). The
/// same total curl refuses once the sampling puts a slab past π.
#[test]
fn the_straddle_set_builds_to_a_full_turn_and_the_sampling_wall_refuses() {
    for curl in [3.5, 4.7, 6.0] {
        let out = arc_spine_loft(curl, 17);
        assert!(
            out.is_ok(),
            "curl {curl} rad over 17 stations must build, got {out:?}"
        );
    }
    for curl in [9.0, 13.0] {
        common::refused_a_turn_apart(
            &format!("curl {curl} over 17 stations"),
            arc_spine_lofted(curl, 17),
            curl,
        );
    }
    match arc_spine_loft(10.0, 4) {
        Err(LoftError::ReversedStacking { slab }) => {
            assert_eq!(slab, 0, "the first slab past the wall is the one named");
        }
        other => panic!("10.0 rad over 4 stations is 3.33 rad per slab: got {other:?}"),
    }
}

/// **The fold reads no third section, measured by SUBSTITUTION.** Two
/// four-section stacks that agree on sections 1 and 2 and disagree
/// everywhere else decide slab 1 the same way — and the whole verdict
/// SEQUENCE up to the refusal is the same, which the unit's own row
/// (which reads only the refusal) does not say.
#[test]
fn the_verdict_sequence_up_to_a_refusal_is_slab_local() {
    let tol = Tol::witness();
    let sections = vec![
        loft_prism_sections()[0].clone(),
        loft_prism_sections()[0].clone(),
        loft_prism_sections()[0].clone(),
        loft_prism_sections()[0].clone(),
    ];
    let a = stacking_verdicts(|| {
        let _ = loft_body::<f64>(
            &sections,
            &stacked_at(&[0.0, 1.0, 0.5, 2.0]),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        );
    });
    let b = stacking_verdicts(|| {
        let _ = loft_body::<f64>(
            &sections,
            &stacked_at(&[0.0, 1.0, 0.5, 40.0]),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        );
    });
    assert_eq!(
        a,
        vec![Sign::Positive, Sign::Positive, Sign::Negative],
        "slab 0 decides Positive against both its normals, slab 1 Negative \
         against its base normal, and the fold stops there — slab 1's far \
         normal and slab 2 are never sampled"
    );
    assert_eq!(a, b, "the last section cannot reach slab 1's verdict");
}
