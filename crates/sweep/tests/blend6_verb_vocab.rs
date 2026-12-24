//! **The verb a shared blend refusal speaks** — measured through the
//! two public doors, `fillet_edges` and `chamfer_edges`.
//!
//! The two verbs share one refusal vocabulary by design (the
//! near-parallel-enum failure class is what the reuse exists to
//! avoid), so the door that raised a refusal is the only party that
//! knows which verb the caller asked for. This suite pins what each
//! door's caller actually READS.
//!
//! The measured baseline this suite was born with (every shared arm's
//! `Display` opening with a hard-coded `"fillet"`, so a
//! `chamfer_edges` caller was told a fillet refused) is fixed by the
//! `BlendRefusal` wrapper: the door attaches the verb ONCE, the inner
//! error is verb-neutral, and the rows below hold both doors to it —
//! including that no composition renders a verb prefix twice.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::half_round_end;
use geom_core::{Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, BlendRefusal};
use sweep::chamfer::chamfer_edges;
use sweep::test_support::{cube, rod_creases, rod_with_flat};
use sweep::{Extrusion, extrude};
use topo::query;
use topo::{Body, EdgeKey};

/// The cube side, meters.
const L: f64 = 1.0;
/// The blend size (radius or setback), meters.
const D: f64 = 0.1;

/// **The chamfer-purity claim, in one place**: a chamfer refusal's
/// text opens with the chamfer's verb and never says "fillet".
fn assert_speaks_as_the_chamfer(refusal: &BlendRefusal, label: &str) {
    let text = refusal.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.starts_with("chamfer: "),
        "the {label} refusal must open with the chamfer's verb: {text}"
    );
    assert!(
        !text.contains("fillet"),
        "the {label} refusal must not speak as the fillet: {text}"
    );
    assert_eq!(
        text.matches("chamfer: ").count(),
        1,
        "the verb prefix must render exactly once: {text}"
    );
}

/// The fillet-side single-prefix claim: the verb opens the text and
/// is not rendered twice by the door-plus-inner composition.
fn assert_speaks_once_as_the_fillet(refusal: &BlendRefusal, label: &str) {
    let text = refusal.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.starts_with("fillet: "),
        "the {label} refusal must open with the fillet's verb: {text}"
    );
    assert_eq!(
        text.matches("fillet: ").count(),
        1,
        "the verb prefix must render exactly once: {text}"
    );
    assert!(
        !text.contains("chamfer"),
        "a fillet refusal must not speak as the chamfer: {text}"
    );
}

/// **THE HEADLINE ROW, flipped.** An edge ending at a curved end face,
/// through `chamfer_edges`, refuses over the SHARED unbuilt-end arm; the
/// caller who asked for a chamfer reads `"chamfer: …"` with a recourse
/// that speaks of the band rather than telling them to fillet. The
/// suite's first commit measured the run-out reading
/// `"fillet assembly: …"`.
#[test]
fn a_chamfer_caller_reads_the_chamfer_verb_over_a_shared_run_out() {
    let (body, edge) = half_round_end();
    let err = chamfer_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &[edge],
        D,
        Tol::witness(),
    )
    .expect_err("a curved end face is an unbuilt end");
    assert!(
        matches!(err.error, BlendError::UnbuiltEnd(_)),
        "the shared end arm is what refused: {err:?}"
    );
    assert_speaks_as_the_chamfer(&err, "curved end face");
    let text = err.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains("end the blend at a flat-faced corner"),
        "the recourse speaks of the band, not the other verb: {text}"
    );
}

/// The shared BATTERY refusal under the chamfer's verb: a turn whose
/// bands' feet on its third edge are neither one point nor clearly
/// apart, which escalates.
#[test]
fn a_chamfer_caller_reads_the_chamfer_verb_over_a_shared_turn() {
    let (body, turn) = crate::common::operands::leaning_turn_in_band(Tol::witness());
    let err = chamfer_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &turn,
        D,
        Tol::witness(),
    )
    .expect_err("a turn read in band escalates");
    assert!(
        matches!(
            err.error,
            BlendError::Escalated {
                decision: sweep::blend::BlendDecision::TurnFeetGap
                    | sweep::blend::BlendDecision::TurnOverrunChord
                    | sweep::blend::BlendDecision::TurnFeet,
                ..
            }
        ),
        "the shared turn is what refused: {err:?}"
    );
    assert_speaks_as_the_chamfer(&err, "turn");
}

/// The fillet caller's verb stays right, and renders ONCE: the same
/// shared unbuilt-end arm through `fillet_edges` opens `"fillet: "` with
/// no second verb prefix anywhere in the composition.
#[test]
fn a_fillet_caller_reads_the_fillet_verb_once_over_the_same_shared_arm() {
    let (body, edge) = half_round_end();
    let err = fillet_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &[edge],
        D,
        Tol::witness(),
    )
    .expect_err("a curved end face is an unbuilt end");
    assert!(
        matches!(err.error, BlendError::UnbuiltEnd(_)),
        "the shared end arm is what refused: {err:?}"
    );
    assert_speaks_once_as_the_fillet(&err, "curved end face");
}

/// The chamfer's own arm still speaks as the chamfer — through the
/// wrapper now, with the verb rendered exactly once.
#[test]
fn the_chamfers_own_arm_speaks_as_the_chamfer_once() {
    let rod = rod_with_flat(Tol::witness());
    let edges = rod_creases(&rod);
    let err = chamfer_edges(
        &sweep::test_support::at_rest(&rod, Tol::witness()),
        &edges,
        0.02,
        Tol::witness(),
    )
    .expect_err("a cylinder along a ruling has no chamfer band");
    assert!(
        matches!(err.error, BlendError::ChamferArmUnsupported { .. }),
        "the chamfer's own arm table is what refused: {err:?}"
    );
    assert_speaks_as_the_chamfer(&err, "arm-table");
}

/// **The purity battery**: every distinct shared refusal the chamfer
/// door reaches from the shipped fixtures, each held to the
/// chamfer-purity claim. One test rather than one per row because
/// every row rebuilds the same fixtures
/// (implementer-discipline §8); each row carries its own label.
#[test]
fn every_reachable_chamfer_refusal_speaks_as_the_chamfer() {
    let body = cube::<f64>(L, Tol::witness());
    let edges = query::all_edges(&body);
    let t = Tol::witness();

    // Invalid input, checked at the door: a nonpositive setback.
    let nonpositive = chamfer_edges(&sweep::test_support::at_rest(&body, t), &edges[..1], 0.0, t)
        .expect_err("a zero setback has no band to build");
    assert!(matches!(nonpositive.error, BlendError::Size { .. }));
    assert_speaks_as_the_chamfer(&nonpositive, "nonpositive-size");

    // Invalid input: a repeated edge.
    let repeated = chamfer_edges(
        &sweep::test_support::at_rest(&body, t),
        &[edges[0], edges[0]],
        D,
        t,
    )
    .expect_err("a repeated edge would double a link");
    assert!(matches!(repeated.error, BlendError::Repeated { .. }));
    assert_speaks_as_the_chamfer(&repeated, "repeated-edge");

    // The shared clearance screen, on the chamfer's own setbacks: all
    // twelve edges at a setback too deep for the cube's faces.
    let clearance = chamfer_edges(&sweep::test_support::at_rest(&body, t), &edges, 0.55, t)
        .expect_err("two 0.55 m setbacks do not fit a 1 m face");
    assert!(matches!(
        clearance.error,
        BlendError::FaceClearanceUncertified { .. }
    ));
    assert_speaks_as_the_chamfer(&clearance, "clearance");

    // The oblique mixed corner: a mixed corner's odd edge with one other
    // where the face the other two share leans off square to it, which
    // the mixed corner's rule does not build (`ObliqueMixedCorner`).
    // Square, as at the L-bracket's reflex edge with one floor edge, the
    // request chamfers.
    let bracket = l_bracket();
    let odd_and_one = sweep::test_support::reflex_edge_and_floor_leg(&bracket, (0.5, 0.5));
    chamfer_edges(
        &sweep::test_support::at_rest(&bracket, t),
        &odd_and_one,
        D,
        t,
    )
    .expect("a square mixed corner's odd edge with one other chamfers");
    let leaning = crate::band_mixed_corner::leaning();
    let corner = chamfer_edges(
        &sweep::test_support::at_rest(&leaning, t),
        &crate::band_mixed_corner::leaning_odd_and_one(&leaning),
        D,
        t,
    )
    .expect_err("an oblique mixed corner's odd edge with one other has no rule built");
    assert!(matches!(
        corner.error,
        BlendError::ObliqueMixedCorner { .. }
    ));
    assert_speaks_as_the_chamfer(&corner, "oblique corner");
}

/// **Followability, per verb (the issue-1278 rule)**: a recourse is a
/// claim about a SECOND request, so the pin executes that second
/// request as the same verb and asserts the promised outcome.
///
/// - clearance: "reduce the blend size" — the chamfer that refused at
///   0.55 m builds at 0.1 m;
/// - corner/run-out: "one cut off in a plane end face" — an edge ending
///   at a curved end face refuses, and one ending at plane end faces (a
///   cube's) builds;
/// - tangential: "blend an edge whose supports meet at a definite
///   angle" — the cube's edges are such edges, and they build.
#[test]
fn a_chamfer_recourse_followed_as_a_chamfer_reaches_its_promised_outcome() {
    let body = cube::<f64>(L, Tol::witness());
    let edges = query::all_edges(&body);
    let t = Tol::witness();

    let refused = chamfer_edges(&sweep::test_support::at_rest(&body, t), &edges, 0.55, t)
        .expect_err("two 0.55 m setbacks do not fit a 1 m face");
    assert!(matches!(
        refused.error,
        BlendError::FaceClearanceUncertified { .. }
    ));
    assert!(
        chamfer_edges(&sweep::test_support::at_rest(&body, t), &edges, D, t).is_ok(),
        "the reduced blend size the recourse names must build"
    );

    let (round, edge) = half_round_end();
    let run_out = chamfer_edges(&sweep::test_support::at_rest(&round, t), &[edge], D, t)
        .expect_err("a curved end face is an unbuilt end");
    assert!(matches!(run_out.error, BlendError::UnbuiltEnd(_)));
    assert!(
        chamfer_edges(&sweep::test_support::at_rest(&body, t), &edges[..1], D, t).is_ok(),
        "one edge ending at plane end faces, which the recourse names, must build"
    );
}

/// **The shared wedge read is chamfer-reachable, and speaks as the
/// chamfer**: the dihedral sign is metered during link RESOLUTION,
/// before the arm table, so a co-surface seam meridian (one sphere on
/// both sides, sine exactly zero) is a smooth seam `chamfer_edges`
/// leaves as it is, and a declared cusp's kiss reads as a knife there
/// and then meets the chamfer's one refusal for a pair its arms do not
/// cover, `ChamferArmUnsupported` — the chamfer's own arm table,
/// speaking as the chamfer.
#[test]
fn a_chamfer_leaves_a_co_surface_seam_and_refuses_a_cusp_as_the_chamfer() {
    let ball = sweep::test_support::revolved_about_y(
        vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
        sweep::Revolution::Full,
        Tol::witness(),
    );
    let seam = ball
        .edges()
        .map(|(k, _)| k)
        .find(|k| both_sides_spheres(&ball, *k))
        .expect("a full ball carries a co-surface seam meridian");
    sweep::test_support::assert_blends_as_without(
        sweep::blend::BlendKind::Chamfer,
        &ball,
        &[seam],
        &[seam],
        0.05,
        Tol::witness(),
    );
    let lune = sweep::test_support::extruded(
        profile::SketchPlane::xy(),
        vec![sweep::test_support::lune(Tol::witness())],
        1.0,
        Tol::witness(),
    );
    let kiss = lune
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let (a, b) = topo::readback::edge_sides(&lune, k).unwrap().faces();
            let surface = |f| lune.get_face(f).unwrap().surface;
            [a, b].iter().all(|&f| {
                matches!(
                    lune.get_surface(surface(f)),
                    Ok(geom::Surface::Cylinder { .. })
                )
            })
        })
        .expect("the lune's kiss is a strut between its two arcs' walls");
    let err = chamfer_edges(
        &sweep::test_support::at_rest(&lune, Tol::witness()),
        &[kiss],
        0.05,
        Tol::witness(),
    )
    .expect_err("a cusp's strip is not built");
    assert!(
        matches!(err.error, BlendError::ChamferArmUnsupported { meet: sweep::blend::Meet::Edge(edge), .. } if edge == kiss),
        "expected the chamfer's arm refusal on the kiss, got {:?}",
        err.error
    );
    assert_speaks_as_the_chamfer(&err, "knife");
}

/// **An ESCALATED margin under the chamfer's verb**: a setback whose
/// clearance margin lands inside the band escalates through the
/// funnel, and the message — which names the `BlendDecision`
/// both verbs meter under — still opens as the chamfer.
#[test]
fn a_chamfer_escalation_speaks_as_the_chamfer() {
    let body = cube::<f64>(L, Tol::witness());
    let edges = query::all_edges(&body);
    let eps = Tol::witness().get().eps;
    // gap 1.0, two setbacks: margin = 1.0 − 2d = 5·eps, inside the band.
    let d = 0.5 - 2.5 * eps;
    let err = chamfer_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &edges,
        d,
        Tol::witness(),
    )
    .expect_err("an in-band clearance margin escalates");
    match err.error {
        BlendError::Escalated { ref source, .. } => {
            assert_eq!(
                source.predicate,
                Some(sweep::blend::BlendDecision::FaceClearance.erased())
            );
        }
        ref other => panic!("expected the clearance escalation, got {other:?}"),
    }
    assert_speaks_as_the_chamfer(&err, "escalated");
}

/// **The seam recourse's carve promise holds under the chamfer too**: it
/// sends a caller to the whole rim, and the lantern's neck, a sphere
/// meeting a plane, chamfers whole.
#[test]
fn a_chamfer_on_a_whole_plane_sphere_rim_builds() {
    let body = sweep::test_support::keyed::lantern(Tol::witness());
    let rim = body.rim(0, sweep::test_support::lantern_rims::NECK);
    assert_eq!(rim.len(), 1, "the neck rim is one closed edge");
    let out = chamfer_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &rim,
        0.02,
        Tol::witness(),
    )
    .expect("the whole neck rim chamfers");
    topo::validate_geometric(&out.body, Tol::witness()).expect("tier-3 valid");
}

/// **A whole rim against a spindle sheet refuses at the arm table**: the
/// crowned post's shoulder is about the post's own axis, and no arm traces
/// it. Each verb's refusal speaks as that verb.
#[test]
fn a_rim_on_a_spindle_sheet_refuses_at_the_arm_table() {
    let post = sweep::test_support::crowned_post(Tol::witness());
    let rim = [post.one_edge_rim(0, 3)];
    let body = sweep::test_support::at_rest(&post.body, Tol::witness());
    let err = chamfer_edges(&body, &rim, 0.02, Tol::witness())
        .expect_err("a spindle sheet has no chamfer band");
    assert!(
        matches!(err.error, BlendError::ChamferArmUnsupported { .. }),
        "the arm table refuses the pair: {err:?}"
    );
    assert_speaks_as_the_chamfer(&err, "spindle rim");
    let err = fillet_edges(&body, &rim, 0.02, Tol::witness())
        .expect_err("a spindle sheet has no fillet band");
    assert!(
        matches!(err.error, BlendError::SpineUnsupported { .. }),
        "the arm table refuses the pair: {err:?}"
    );
    assert_speaks_once_as_the_fillet(&err, "spindle rim");
}

/// Both of `edge`'s supports are spheres (a co-surface seam meridian
/// candidate), and the edge is open.
fn both_sides_spheres(body: &Body<f64>, edge: EdgeKey) -> bool {
    match edge_surfaces(body, edge) {
        Some((a, b)) => {
            matches!(a, geom::Surface::Sphere { .. }) && matches!(b, geom::Surface::Sphere { .. })
        }
        None => false,
    }
}

/// The two stored support surfaces of an OPEN edge, by structural
/// reads only.
fn edge_surfaces(
    body: &Body<f64>,
    edge: EdgeKey,
) -> Option<(geom::Surface<f64>, geom::Surface<f64>)> {
    let e = body.get_edge(edge)?;
    let (start, end) = body.edge_vertices(edge)?;
    if start == end {
        return None; // closed rim, not the open-arc family
    }
    let face_of = |he: topo::HalfEdgeKey| -> Option<geom::Surface<f64>> {
        let l = body.get_half_edge(he)?.parent_loop;
        let f = body.get_loop(l)?.face;
        body.face_surface(f).ok().cloned()
    };
    Some((face_of(e.he_plus)?, face_of(e.he_minus)?))
}

/// An L-bracket: the six-vertex L profile extruded by 1 m. Its one
/// reflex profile corner becomes the body's one concave edge.
fn l_bracket() -> Body<f64> {
    let lp = bulge_loop(
        [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 0.5),
            (0.5, 0.5),
            (0.5, 1.0),
            (0.0, 1.0),
        ]
        .into_iter()
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("an L is a valid profile");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("an L-bracket extrudes")
    .body
    .into_body()
}

/// **A plane–cylinder rim's refusals speak as the chamfer.** The
/// chamfer's frustum reaches the closed-rim walks' own refusals, whose
/// recourses the fillet's rims share: a post's top requested in part
/// stops at a smooth seam vertex, and the foot and top of a boss too low
/// for both meet on its wall. Neither may speak as the fillet.
#[test]
fn a_plane_cylinder_rims_refusals_speak_as_the_chamfer() {
    let t = Tol::witness();
    let post =
        sweep::test_support::keyed::cylinder_of_arcs_at(2, 0.5, Point2::new(0.0, 0.0), 0.0, 1.0, t);
    let top = post.cap_rim(0, sweep::test_support::Cap::Top);
    let err = chamfer_edges(&sweep::test_support::at_rest(&post, t), &top[..1], D, t)
        .expect_err("half a rim stops at a smooth vertex");
    assert_speaks_as_the_chamfer(&err, "partial rim");

    let boss = sweep::test_support::keyed::boss_of_arcs(2, 2.0, 0.4, 1.0, 1.0 + 1.5 * D, t);
    let rims = [boss.foot(), boss.top()].concat();
    let err = chamfer_edges(&sweep::test_support::at_rest(&boss, t), &rims, D, t)
        .expect_err("a boss's foot and top meet on its wall");
    assert_speaks_as_the_chamfer(&err, "foot and top in one call");
}
