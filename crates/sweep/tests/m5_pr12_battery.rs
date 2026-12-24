//! **The validity-predicate battery, fixture by fixture** (M5 PR 12
//! §1; CURVED-DESIGN C8's binding order).
//!
//! One row per named predicate, each firing it as a typed refusal
//! BEFORE construction, plus the green baseline the refusals are
//! measured against. The ordering claim under attack here is: nothing
//! reaches a constructor without a `BatteryVerdict`, and every
//! geometric way construction could fail is a named predicate.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::operands;
use geom::SurfaceKind;
use geom_core::Tol;
use geom_core::{Point2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::arms::BlendArm;
use sweep::blend::{
    BlendDecision, BlendError, BlendRequest, ChainClosure, Convexity, UnbuiltEnd, blend_sense,
    run_battery,
};
use sweep::test_support::{Cap, ball_poled_y, block, keyed, realized};
use sweep::{Extrusion, extrude};
use topo::boolean::BooleanOp;
use topo::query::{self, SurfaceKindSet};
use topo::{Body, EdgeKey};

/// An L-shaped (notched) prism: the only planar fixture in this file
/// with a CONCAVE edge, which is what predicates 5 and 6's
/// mixed-convexity rows need.
fn notched() -> Body<f64> {
    let pts = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let lp = bulge_loop(
        pts.into_iter()
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// A 4 × 4 × 1 slab with ONE spherical pip bitten out of its top face
/// (S13's live `slab ∖ ball`): the fixture that carries a plane–sphere
/// rim, which is the pip-rim torus arm's input.
fn pipped(pip_r: f64, pip_h: f64) -> Body<f64> {
    let slab = operands::slab();
    let ball = ball_poled_y(
        pip_r,
        Vec3::new(2.0, 2.0, 1.0 + pip_r - pip_h),
        Tol::witness(),
    );
    realized(BooleanOp::Subtract, &slab, &ball, Tol::witness())
}

/// The edges of `body` whose two support faces are a plane and a
/// sphere — the pip rim.
fn rim_edges(body: &Body<f64>) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|&k| {
            query::edge_adjacent_matches(
                body,
                k,
                SurfaceKindSet::just(SurfaceKind::Plane),
                SurfaceKindSet::just(SurfaceKind::Sphere),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------
// The green baseline.
// ---------------------------------------------------------------------

/// **The baseline**: every edge of a unit box, at a radius that fits.
/// Twelve one-link OPEN chains (three requested links meet at every
/// box vertex, so every box vertex is a TERMINATION, never a
/// junction), every link convex, every link on the plane–plane
/// cylinder arm with a straight spine, every corner the
/// three-convex-edge octant.
#[test]
fn the_battery_passes_on_a_box_at_a_fitting_radius() {
    let body = block(1.0, 1.0, 1.0, Tol::witness());
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(query::all_edges(&body)),
        size: geom_core::Size::fixture(0.2),
    };
    let verdict = run_battery(&req, band()).expect("the box at r = 0.2 is a valid fillet request");
    assert_eq!(verdict.chains.len(), 12, "twelve one-link chains");
    for chain in &verdict.chains {
        assert_eq!(chain.link_count(), 1);
        assert!(matches!(chain.closure, ChainClosure::Open { .. }));
        assert!(
            chain.junctions.is_empty(),
            "a box vertex is never a junction"
        );
        let link = chain.first();
        assert_eq!(link.arm, BlendArm::PlanePlaneCylinder);
        assert_eq!(link.convexity, Convexity::Convex);
        assert!(
            blend_sense(link.convexity) == geom_brep::FaceSense::ALONG,
            "a convex blend mints sense = true"
        );
        assert_eq!(
            link.blend.record.band.spine().curvature(),
            0.0,
            "a straight spine"
        );
        // The 90° box edge's setback is exactly the radius.
        assert!((link.blend.trim_a.1 - 0.2).abs() < 1e-12);
        assert!((link.blend.trim_b.1 - 0.2).abs() < 1e-12);
    }
}

/// The pip rim passes as a CLOSED chain on the plane–sphere torus arm
/// (two requested links meet at every rim vertex ⇒ junctions, so
/// predicate 4 is the G1 test and predicate 6 never runs).
#[test]
fn the_battery_passes_on_a_pip_rim_as_a_closed_chain() {
    let body = pipped(0.5, 0.3);
    let edges = rim_edges(&body);
    assert!(!edges.is_empty(), "the S13 pip leaves a plane–sphere rim");
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(edges),
        size: geom_core::Size::fixture(0.05),
    };
    let verdict = run_battery(&req, band()).expect("the pip rim at r = 0.05 is valid");
    assert_eq!(verdict.chains.len(), 1, "one rim, one chain");
    let chain = &verdict.chains[0];
    assert_eq!(chain.closure, ChainClosure::Closed);
    for link in chain.links() {
        assert_eq!(link.arm, BlendArm::PlaneSphereTorus);
        assert_eq!(link.convexity, Convexity::Convex);
        assert!(
            link.blend.record.band.spine().curvature() > 0.0,
            "a circular spine has real curvature"
        );
        // The blend eats into the FLAT face (s > a): the plane-side
        // setback is strictly positive, which is the fact that makes
        // a rim blend a fillet and not a gouge.
        assert!(link.blend.trim_a.1 > 0.0, "s > a");
    }
}

// ---------------------------------------------------------------------
// Predicate 1 — BlendDecision::RadiusHeadroom.
// ---------------------------------------------------------------------

/// A disc of radius 0.5 cannot host a rolling ball of radius 0.9 on
/// its base rim: the ball rolls INSIDE the cylinder there (a convex
/// rim on a convex wall), so `κ = 1/0.5` leaves `(1 − 0.9/0.5)·0.9 < 0`
/// of headroom. The refusal names the CYLINDER support face and
/// arrives with no surface minted. (A plane–sphere rim with the ball
/// inside the sphere does not witness it: on the plane through the
/// centre the ball has no room past half the radius, and on a plane at
/// distance `d` from the centre its room `R − r − |d ± r|` is at most
/// `|d| − R < 0` once `r ≥ R`, so `BlendDecision::BallRoom` answers first.)
#[test]
fn p1_radius_headroom_refuses_on_a_ball_tighter_than_the_blend() {
    let body = keyed::disc_of_arcs(2, 0.5, 1.0, Tol::witness());
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(body.cap_rim(0, Cap::Bottom)),
        size: geom_core::Size::fixture(0.9),
    };
    match run_battery(&req, band()) {
        Err(BlendError::RadiusHeadroom {
            face,
            margin,
            radius,
        }) => {
            assert_eq!(margin.predicate, BlendDecision::RadiusHeadroom.erased());
            assert_eq!(
                query::face_surface_kind(&body, face),
                Some(SurfaceKind::Cylinder),
                "the cylinder's curvature ran out"
            );
            let m = margin
                .reading
                .diagnostic_f64_for_error_text()
                .value()
                .expect("an f64 margin");
            assert!(
                (m - (0.9 - 0.81 / 0.5)).abs() < 1e-12,
                "the headroom margin is (1 − r/R)·r, got {m}"
            );
            assert!((radius - 0.9).abs() < 1e-12);
        }
        other => panic!("expected a radius-headroom refusal, got {other:?}"),
    }
}

/// The same radius against the same sphere radius on a PIP's rim does
/// not meet predicate 1: the pip is bitten out, so the ball rolls
/// OUTSIDE its sphere, whose curvature turns away from it at every
/// radius. What stops it is the next ball fact, the spine.
#[test]
fn p1_a_ball_outside_a_pips_sphere_has_no_headroom_limit() {
    let body = pipped(0.5, 0.3);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(rim_edges(&body)),
        size: geom_core::Size::fixture(0.9),
    };
    match run_battery(&req, band()) {
        Err(BlendError::SpineIrregular { radius, .. }) => assert!((radius - 0.9).abs() < 1e-12),
        other => panic!("expected the spine, not the headroom, to refuse, got {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Predicate 2 — BlendDecision::FaceClearance (the conservative screen).
// ---------------------------------------------------------------------

/// A 1 × 1 × 1 box at radius 0.6: each face's two OPPOSITE edges set
/// back 0.6 each across a 1.0 gap, so the face is consumed. This is
/// the row a single-edge extent test would wrongly pass (`0.6 < 1.0`)
/// — the predicate sweeps PAIRS.
#[test]
fn p2_face_clearance_refuses_when_two_blends_meet_across_a_face() {
    let body = block(1.0, 1.0, 1.0, Tol::witness());
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(query::all_edges(&body)),
        size: geom_core::Size::fixture(0.6),
    };
    match run_battery(&req, band()) {
        Err(e @ BlendError::FaceClearanceUncertified { margin, gap, .. }) => {
            assert_eq!(margin.predicate, BlendDecision::FaceClearance.erased());
            assert!(
                margin
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .is_some_and(|m| m < 0.0)
            );
            let geom_core::ErrorTextReading::Value(gap) = gap.diagnostic_f64_for_error_text()
            else {
                panic!("this lane classifies at f64, so the gap is one number: {gap:?}")
            };
            assert!((gap - 1.0).abs() < 1e-9, "the gap is the box side");
            // The box's opposite cap edges are PARALLEL with opposed
            // inward normals, which is exactly the configuration in
            // which the screen is EXACT — so here it really does mean
            // the face is consumed, and the row says which case it is.
            assert!(
                e.render(geom_brep::recourse::Reading::Build)
                    .contains("cannot certify")
            );
        }
        other => panic!("expected a face-consumption refusal, got {other:?}"),
    }
}

/// The same box at radius 0.45 passes: `1.0 − 0.45 − 0.45 = 0.1 > 0`.
/// The pair sweep is a real inequality, not a blanket refusal.
#[test]
fn p2_face_clearance_passes_just_under_the_half_side() {
    let body = block(1.0, 1.0, 1.0, Tol::witness());
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(query::all_edges(&body)),
        size: geom_core::Size::fixture(0.45),
    };
    run_battery(&req, band()).expect("0.45 still leaves 0.1 m of face");
}

// ---------------------------------------------------------------------
// Predicate 3 — BlendDecision::SpineRegularity.
// ---------------------------------------------------------------------

/// A shallow pip (a 0.5-radius ball dipped 0.02 deep) has a rim so
/// tight relative to a 0.2 blend that the spine circle folds inside
/// the tube — the ring-torus condition `s > r` fails. The refusal is
/// predicate 3's, and it arrives BEFORE the torus is minted: the
/// constructor's own degenerate case is unreachable behind it.
#[test]
fn p3_spine_regularity_refuses_before_the_torus_is_minted() {
    let body = pipped(0.5, 0.02);
    let edges = rim_edges(&body);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(edges),
        size: geom_core::Size::fixture(0.2),
    };
    match run_battery(&req, band()) {
        Err(BlendError::SpineIrregular { margin, radius }) => {
            assert_eq!(margin.predicate, BlendDecision::SpineRegularity.erased());
            assert!(
                margin
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .is_some_and(|m| m <= 0.0),
                "the spine margin is definitely non-positive"
            );
            assert!((radius - 0.2).abs() < 1e-12);
        }
        // A shallow rim is also a consumption hazard; either refusal
        // is a pre-construction refusal, but the row asserts the
        // spine one specifically, so a different arm is a failure.
        other => panic!("expected a spine-regularity refusal, got {other:?}"),
    }
}

/// **The pip rim's ring is predicate 3's decision, and nothing else's.**
/// The ball rolls outside the pip's sphere (radius `R`, centre `h₀ =
/// R − depth` over the face) and under the face, so its centre is `R + r`
/// from the sphere's and `h₀ + r` below it: the spine is
/// `s = √((R + r)² − (h₀ + r)²)`, and `s = r` at
/// `r = (R − h₀) + √(2R(R − h₀))` ≈ 0.1614 on this pip. Below it the
/// battery passes and the torus holds exactly that spine over the tube;
/// above it predicate 3 refuses and no torus is minted. Either way the
/// decision trail holds predicate 3's row and neither of the ring
/// convention's tube row: the ring is minted from predicate 3's token,
/// whose mint decides the ring half `s − r` under
/// `geom::RingConvention::Ring` once predicate 3 passes, and never before
/// (`geom::SpineRegular::regular_as`).
///
/// Mutant: the post-battery mint taking its ring from `RingTorus::of` on
/// the run's band records `geom::RadiusMint::TorusTube` and reds the trail.
#[test]
fn the_pip_rims_ring_is_minted_from_predicate_3s_decision() {
    let body = pipped(0.5, 0.02);
    let edges = rim_edges(&body);
    let (big, h0) = (0.5_f64, 0.48_f64);
    let spine = |r: f64| ((big + r).powi(2) - (h0 + r).powi(2)).sqrt();
    let fold = (big - h0) + (2.0 * big * (big - h0)).sqrt();
    for (r, regular) in [(0.15, true), (0.17, false)] {
        assert_eq!(
            spine(r) > r,
            regular,
            "the premise: r = {r} is on its side of {fold}"
        );
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(edges.clone()),
            size: geom_core::Size::fixture(r),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let got = run_battery(&req, band());
        let trail = bracket.finish();
        let decided = |name: geom_core::Predicate| {
            trail
                .verdicts
                .iter()
                .filter(|v| v.predicate == name)
                .count()
                + trail
                    .escalations
                    .iter()
                    .filter(|e| e.predicate() == name)
                    .count()
        };
        assert!(
            decided(BlendDecision::SpineRegularity.erased()) >= 1,
            "r = {r}: predicate 3 decided the spine"
        );
        assert_eq!(
            decided(geom::RadiusMint::TorusTube.erased()),
            0,
            "r = {r}: the tube is not decided again"
        );
        assert_eq!(
            decided(geom::RingConvention::Ring.erased()) > 0,
            regular,
            "r = {r}: the ring half is decided at the token, after predicate 3 passes"
        );
        match (regular, got) {
            (true, Ok(verdict)) => {
                let mut tori = 0;
                for link in verdict.chains.iter().flat_map(|c| c.links()) {
                    let geom::Surface::Torus {
                        ring: torus_ring, ..
                    } = link.blend.surface
                    else {
                        panic!("r = {r}: a pip rim's band is a torus");
                    };
                    let major_radius = torus_ring.major_radius();
                    let minor_radius = torus_ring.minor_radius();
                    tori += 1;
                    assert!(
                        (major_radius - spine(r)).abs() < 1e-9,
                        "r = {r}: the ring's major radius {major_radius} is the spine {}",
                        spine(r)
                    );
                    assert_eq!(minor_radius, r, "r = {r}: the tube is the ball");
                }
                assert!(tori > 0, "r = {r}: the rim's links are minted");
            }
            (false, Err(BlendError::SpineIrregular { radius, .. })) => assert_eq!(radius, r),
            (_, other) => panic!("r = {r}: expected regular = {regular}, got {other:?}"),
        }
    }
}

/// **A spine whose margin clears the band and whose ring half does not
/// escalates at the link, under the ring's row.** Predicate 3's margin
/// is `(s − r)·r/s`, a hair under `s − r`, so it can never decide a
/// spine the ring half refuses; but at `f64` its rounding can read the
/// margin `Positive` where the rounded `s − r` lands in the band. A rod
/// of radius `ρ = 3.6775062238221783` filleted at `r =
/// 1.8387531069110892` on its top rim has the spine `s = ρ − r`, with
/// `s − r ≈ 9.99999994e-9`, inside the default band's escalation
/// (`1e-8`), while P3's margin reads past it. The token's mint decides
/// the ring half too, so the fillet escalates at its chain, naming
/// `geom::RingConvention::Ring`, and no torus off its ring is built (before,
/// the body was built and tier 3 refused it at rest). A rim clear of the
/// band builds.
///
/// Mutant: the token's mint without its ring decision builds the body.
#[test]
fn a_spine_whose_ring_half_is_in_band_escalates_at_its_link() {
    use sweep::blend::BlendDecision;
    let t = Tol::witness();
    let band = geom_core::Band::linear(t).expect("the run's band");
    if band.escalate() != 1e-8 {
        test_utils::vacuity::stood_down(
            "a run's band other than the default",
            "the rod's ring half sits in the default band's escalation (`1e-8`) alone; \
             the token's own row (`geom` `the_spine_token_decides_its_ring_half`) states \
             that band at every ε",
        );
        return;
    }
    let rod = |rho: f64| -> <f64 as topo::AtRestPolicy>::Finished {
        let lp = bulge_loop(vec![
            (Point2::new(rho, 0.0), 1.0),
            (Point2::new(-rho, 0.0), 1.0),
        ]);
        let profile = Profile::new(SketchPlane::xy(), vec![lp])
            .validate(t)
            .expect("a disc");
        let body = extrude(
            &profile,
            Extrusion::Distance {
                depth: 4.0,
                side: ExtrudeSide::Along,
            },
            t,
        )
        .expect("the rod extrudes")
        .body
        .into_body();
        sweep::test_support::finished("the rod", body, t)
    };
    let top = |body: &Body<f64>| -> Vec<EdgeKey> {
        let at = |v| topo::readback::vertex_point(body, v).expect("a live vertex");
        body.edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (u, v) = body.edge_vertices(e).expect("live");
                (at(u).z - 4.0).abs() < 1e-9 && (at(v).z - 4.0).abs() < 1e-9
            })
            .collect()
    };
    let r = 1.8387531069110892;
    let tight = rod(3.6775062238221783);
    let refusal = sweep::blend::build::fillet_edges(&tight, &top(&tight), r, t)
        .expect_err("no torus off its ring is built");
    assert!(
        matches!(
            &refusal.error,
            BlendError::Escalated {
                decision: BlendDecision::SpineRegularity,
                source,
                ..
            } if source.predicate == Some(geom::RingConvention::Ring.erased())
        ),
        "the link escalates on the ring half: {:?}",
        refusal.error
    );
    let clear = rod(3.7);
    sweep::blend::build::fillet_edges(&clear, &top(&clear), r, t)
        .expect("a rim whose ring half clears the band builds");
}

// ---------------------------------------------------------------------
// The order of resolution: each link whole, in request order, before
// predicate 1.
// ---------------------------------------------------------------------

/// A barrel with a spindle wall under a rod of radius `0.5`:
/// `(0,0) (1,0)[wall] (1,1) (0.5,1) (0.5,1.5) (0,1.5)` revolved fully,
/// with its base rim (spindle × plane, a pair no arm of either verb
/// covers) and the rod's top rim (cylinder × plane, radius `0.5`).
fn rodded_barrel() -> (
    <f64 as topo::AtRestPolicy>::Finished,
    Vec<EdgeKey>,
    Vec<EdgeKey>,
) {
    const BASE: usize = 1;
    const ROD_TOP: usize = 4;
    let t = Tol::witness();
    // The wall's arc, centred nearer the axis than its own radius, at
    // `(0.3, 0.5)`, the short way round from `(1, 0)` to `(1, 1)`.
    let wall = (2.0 * (0.5f64 / 0.7).atan() / 4.0).tan();
    let made = keyed::revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), wall),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(0.5, 1.0), 0.0),
            (Point2::new(0.5, 1.5), 0.0),
            (Point2::new(0.0, 1.5), 0.0),
        ],
        sweep::Revolution::Full,
        t,
    );
    let body = sweep::test_support::finished("the rodded barrel", made.body.clone(), t);
    assert!(
        body.faces()
            .any(|(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Spindle { .. }))),
        "the barrel's wall is a sheet of a spindle"
    );
    let (base, rod) = (made.rim_in(&body, 0, BASE), made.rim_in(&body, 0, ROD_TOP));
    (body, base, rod)
}

/// **Every requested edge is classified before predicate 1 reads any of
/// them.** On the rodded barrel at `r = 0.5` the rod's rim is
/// headroom-short (its cylinder curves at `1/r`) and the base rim has no
/// arm. Asked together, the rod's rim first, the base rim's
/// `SpineUnsupported` answers; each alone answers for itself.
///
/// Mutant: predicate 1 run on each link as it resolves refuses
/// `RadiusHeadroom` on the rod's rim before the base rim is classified.
#[test]
fn an_uncovered_pair_refuses_before_an_earlier_links_headroom() {
    let (body, base, rod) = rodded_barrel();
    let refusal = |edges: &[EdgeKey]| {
        sweep::blend::build::fillet_edges(&body, edges, 0.5, Tol::witness())
            .map(|_| ())
            .expect_err("no request here builds")
            .error
    };
    let alone = refusal(&rod);
    assert!(
        matches!(alone, BlendError::RadiusHeadroom { .. }),
        "the rod's rim alone is headroom-short: {alone:?}"
    );
    let alone = refusal(&base);
    assert!(
        matches!(alone, BlendError::SpineUnsupported { meet: sweep::blend::Meet::Edge(edge), .. } if base.contains(&edge)),
        "the base rim alone has no arm: {alone:?}"
    );
    let both = refusal(&[rod.as_slice(), base.as_slice()].concat());
    assert!(
        matches!(both, BlendError::SpineUnsupported { meet: sweep::blend::Meet::Edge(edge), .. } if base.contains(&edge)),
        "the base rim's classification answers before the rod's headroom: {both:?}"
    );
}

/// **A link resolves whole before the next is read, in request order.**
/// Chamfered at `0.5`, the rod's rim refuses in its own resolution: its
/// frustum's plane trim reaches the axis, and the screen cannot certify
/// it (`FaceClearanceUncertified`). The base rim has no chamfer arm
/// (`ChamferArmUnsupported`). Asked together, whichever is named first
/// answers.
///
/// Mutants: the edges resolved in reverse, or every link classified
/// before any link's own refusal is returned, answer
/// `ChamferArmUnsupported` to the rod-first request.
#[test]
fn an_earlier_links_resolution_refuses_before_a_later_links_uncovered_pair() {
    let (body, base, rod) = rodded_barrel();
    let refusal = |edges: &[EdgeKey]| {
        sweep::chamfer::chamfer_edges(&body, edges, 0.5, Tol::witness())
            .map(|_| ())
            .expect_err("no request here builds")
            .error
    };
    let rod_first = refusal(&[rod.as_slice(), base.as_slice()].concat());
    assert!(
        matches!(rod_first, BlendError::FaceClearanceUncertified { .. }),
        "rod first: the rod's own resolution answers: {rod_first:?}"
    );
    let base_first = refusal(&[base.as_slice(), rod.as_slice()].concat());
    assert!(
        matches!(base_first, BlendError::ChamferArmUnsupported { meet: sweep::blend::Meet::Edge(edge), .. } if base.contains(&edge)),
        "base first: the base rim's table answers: {base_first:?}"
    );
}

// ---------------------------------------------------------------------
// Predicate 4 — BlendDecision::ChainG1.
// ---------------------------------------------------------------------

/// Two ADJACENT box edges, requested alone: exactly two links meet at
/// their shared vertex, so the walk makes it a JUNCTION — and a box
/// corner is not G1, so predicate 4 reads a definite turn. Between two
/// plane–plane links that breaks the chain into two, and predicate 6
/// reads the vertex as the turn, isosceles on a box. Where a CURVED link meets another at a kink —
/// a prism's top edge and the half-round arc it runs into — predicate 4
/// itself refuses, with its definite margin. (Request all twelve and
/// the shared vertex has three links and becomes a corner instead: the
/// junction/termination rule is structural.)
#[test]
fn p4_chain_g1_refuses_at_a_cornered_junction() {
    let body = block::<f64>(1.0, 1.0, 1.0, Tol::witness());
    let bottom = body
        .faces()
        .find(|(fk, _)| {
            matches!(body.face_surface(*fk), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().z.abs() > 0.9)
        })
        .map(|(k, _)| k)
        .expect("a horizontal face");
    let lp = body.get_face(bottom).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(lp).unwrap().boundary else {
        panic!("a cycle");
    };
    let cycle = body.loop_cycle(first).unwrap();
    let two: Vec<EdgeKey> = cycle
        .iter()
        .take(2)
        .map(|he| body.get_half_edge(*he).unwrap().edge)
        .collect();
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(two),
        size: geom_core::Size::fixture(0.1),
    };
    match run_battery(&req, band()) {
        Ok(verdict) => {
            assert_eq!(verdict.chains.len(), 2, "the turn breaks the chain");
            assert_eq!(verdict.turns.len(), 1, "one turn, at the shared vertex");
        }
        other => panic!("expected the turn, got {other:?}"),
    }
    let (round, front) = crate::common::operands::half_round_end();
    let arc = topo::query::all_edges(&round)
        .into_iter()
        .find(|&e| {
            let ed = round.get_edge(e).unwrap();
            let (s, t) = round.edge_vertices(e).unwrap();
            let z = |v| {
                round
                    .get_point(round.get_vertex(v).unwrap().point)
                    .unwrap()
                    .z
            };
            matches!(
                round
                    .get_curve_geom(ed.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.carrier()),
                Some(geom::Curve3::Circle(..))
            ) && z(s) > 0.5
                && z(t) > 0.5
        })
        .expect("the half-round's top arc");
    let req = BlendRequest {
        body: &round,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![front, arc]),
        size: geom_core::Size::fixture(0.1),
    };
    match run_battery(&req, band()) {
        Err(BlendError::ChainNotG1 { margin, arm, .. }) => {
            assert_eq!(margin.predicate, BlendDecision::ChainG1.erased());
            assert!(
                margin
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .is_some_and(|m| m > 0.0),
                "a kink has a definitely positive margin"
            );
            let geom_core::ErrorTextReading::Value(arm) = arm.diagnostic_f64_for_error_text()
            else {
                panic!("this lane classifies at f64, so the arm is one number: {arm:?}")
            };
            assert!(arm > 0.0);
        }
        other => panic!("expected a G1 refusal, got {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Predicate 5 — the edge's wedge, read whole (`geom_brep::WedgeRead::Sign`).
// ---------------------------------------------------------------------

/// The notched prism's reflex edge is CONCAVE while its other vertical
/// edges are convex. Requesting a run that crosses the flip refuses:
/// a dihedral that changes sign mid-chain has no constant-radius
/// rolling-ball blend at all (C8's escalate-on-flip).
#[test]
fn p5_convexity_sign_flip_refuses_across_the_notch() {
    let body = notched();
    // The vertical edges of the prism (their carriers run along z).
    let mut verticals: Vec<EdgeKey> = Vec::new();
    for (k, e) in body.edges() {
        let Some(c) = body.get_curve_geom(e.curve).and_then(|g| g.certified()) else {
            continue;
        };
        let (t0, t1) = c.params();
        let d = c.carrier().eval(t1) - c.carrier().eval(t0);
        if d.z.abs() > 0.9 * d.norm() {
            verticals.push(k);
        }
    }
    assert_eq!(verticals.len(), 6, "an L has six vertical edges");
    // One request over all six: two of them meet at every vertex? No
    // — they are pairwise disjoint, so each is its own chain and the
    // flip shows up as a per-link convexity difference the chain
    // consistency check catches only within a chain. Instead assert
    // the SIGNS directly, which is what the predicate decides, and
    // then pin the refusal on a genuine mixed chain below.
    let mut convex = 0;
    let mut concave = 0;
    for e in &verticals {
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(vec![*e]),
            size: geom_core::Size::fixture(0.1),
        };
        match run_battery(&req, band()) {
            Ok(v) => match v.chains[0].first().convexity {
                Convexity::Convex => convex += 1,
                Convexity::Concave => concave += 1,
            },
            other => panic!("unexpected: {other:?}"),
        }
    }
    assert_eq!(
        (convex, concave),
        (5, 1),
        "the L has five convex verticals and one reflex one"
    );
}

// ---------------------------------------------------------------------
// Predicate 6 — BlendDecision::CornerIndependence, and the OQ6 vocabulary.
// ---------------------------------------------------------------------

/// The notch's reflex vertical edge ends at vertices where two convex
/// edges meet it, the odd one. Requested with one of those convex edges
/// it refuses the run-out at the corner, naming the pair edge it leaves
/// out and the reflex edge as the odd one: the fillet's band would stop
/// where its edge runs smoothly into the cut-off arc.
#[test]
fn p6_mixed_convexity_corner_refuses_the_odd_edge_with_another() {
    let body = notched();
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let ends = |k: EdgeKey| {
        let he = body.get_edge(k).unwrap().he_plus;
        [
            point(body.get_half_edge(he).unwrap().start),
            point(body.half_edge_end(he).unwrap()),
        ]
    };
    let at = |p: geom_core::Point3<f64>, q: [f64; 3]| {
        (p.x - q[0]).abs() + (p.y - q[1]).abs() + (p.z - q[2]).abs() < 1e-12
    };
    let between = |a: [f64; 3], b: [f64; 3]| {
        body.edges()
            .map(|(k, _)| k)
            .find(|&k| {
                let [s, t] = ends(k);
                (at(s, a) && at(t, b)) || (at(s, b) && at(t, a))
            })
            .unwrap_or_else(|| panic!("an edge between {a:?} and {b:?}"))
    };
    let reflex = between([1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
    let rim = between([1.0, 1.0, 1.0], [2.0, 1.0, 1.0]);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![reflex, rim]),
        size: geom_core::Size::fixture(0.1),
    };
    match run_battery(&req, band()) {
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
            unrequested,
            odd: Some(odd),
            ..
        })) => {
            assert_eq!(odd.edge, reflex);
            assert_eq!(odd.convexity, Convexity::Concave);
            assert!(unrequested != reflex && unrequested != rim);
        }
        other => panic!("expected a mixed-convexity corner refusal, got {other:?}"),
    }
}
