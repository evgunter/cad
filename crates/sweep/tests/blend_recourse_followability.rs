//! **Every `sweep::blend` recourse sentence, followed to its promised
//! outcome — or its gap named.**
//!
//! A recourse constant is a claim about a SECOND request. Asserting
//! that the sentence renders, or that some old refusal class is gone,
//! says nothing about whether the request it endorses is one the
//! kernel answers: the dead-recourse class was caught twice by
//! reviewers who executed the sentence and watched it re-refuse. So
//! every row here is COMPOSED — it reaches the refusal that carries
//! the constant, asserts the typed variant and the rendered sentence
//! (spelled against the constant, never a phrase of it), and then
//! EXECUTES the request the sentence names and asserts the outcome it
//! promises.
//!
//! **Where no fixture HERE reaches the refusal, the row says exactly
//! that.** A `*_has_no_witness_in_this_suite` row is a measurement of
//! this file, not an invariant of the door: on the bodies named in the
//! row, the constant's variant is not reached through
//! `fillet_edges`/`chamfer_edges`, and what the caller meets at the
//! nearest site is a DIFFERENT refusal carrying a different recourse.
//! Each such row names the PREMISE its fixture fixes — the property
//! that excludes the failing mode — because that premise is where the
//! next witness will come from. Two of these rows were wrong in
//! exactly that way and are gone: `FILLET3_GEOMETRY_RECOURSE` and
//! `FILLET3_RING_RECOURSE` are both front-door reachable, on a
//! ring that is neither lines nor circles and off the clearance screen's sample lattice
//! respectively, and `review_fillet_e2_probes.rs` holds both witnesses
//! (issue 1278's dead-recourse class, and PR 1753's).
//! Wording a fixture's reach as a door's reach is what hid them.
//!
//! Four constants are held composed elsewhere and are not duplicated
//! here — duplicating them would buy a second copy of the same
//! evidence at full fixture cost:
//! `review_blend1_r2_probes::the_seam_vertex_recourse_is_true_at_every_site_the_tag_fires`
//! (`FILLET3_SEAM_VERTEX_RECOURSE`),
//! `blend_tworims::colliding_bands_on_a_shared_wall_refuse_upfront`
//! (`FILLET3_CLEARANCE_SPLIT_RECOURSE`),
//! `review_fillet_e2_probes::the_ring_recourse_reaches_the_front_door_off_the_sample_lattice_and_is_followable`
//! (`FILLET3_RING_RECOURSE`) and
//! `contact_edge_must_carry::the_contact_recourse_is_followable_at_each_site_kind`
//! (`FILLET3_CONTACT_RECOURSE`, whose fixtures are derived from the
//! resolved band; the difference-branch site's own row is
//! `review_contact_edge_must_carry_r2_probes::r2_the_recourse_names_the_peak_and_the_smaller_radius_past_it`).
//!
//! **A recourse constant is not the only place a recourse lives.** Two
//! refusals map to `Recourse::None` in the recourse table — which
//! decides which named CONSTANT is appended, and appends none — and
//! then end their own `Display` arm with advice anyway. Those two are
//! rowed here on the same terms as the named constants
//! ([`a_nonpositive_size_gives_advice_the_recourse_table_says_it_has_none_of`],
//! [`a_repeated_edge_gives_advice_the_recourse_table_says_it_has_none_of`]):
//! no named constant is appended, the advice IS given, and the request
//! it names is executed. The table is not changed — what it routes is
//! which CONSTANT gets appended, and both rows assert that routing is
//! honoured.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::half_round_end;
use geom_core::{Band, Point2, Point3, Sign, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::build::{chamfer_edges, fillet_edges};
use sweep::blend::{
    ALL_RECOURSES, BlendDecision, BlendError, BlendSizeRefusal, CHAMFER_ARM_RECOURSE,
    FILLET3_ASSEMBLY_RECOURSE, FILLET3_BALL_ROOM_RECOURSE, FILLET3_CHAIN_RECOURSE,
    FILLET3_CLEARANCE_RECOURSE, FILLET3_CONVEXITY_RECOURSE, FILLET3_CORNER_INDEPENDENCE_RECOURSE,
    FILLET3_CORNER_RECOURSE, FILLET3_GEOMETRY_RECOURSE, FILLET3_KNIFE_RECOURSE,
    FILLET3_RADIUS_RECOURSE, FILLET3_RING_RECOURSE, FILLET3_SIZE_RECOURSE,
    FILLET3_SPINE_KIND_RECOURSE, FILLET3_SPINE_RECOURSE, FILLET3_TURN_RECOURSE, KnifeRefusal,
    UnbuiltEnd, corner_independence,
};
use sweep::test_support::dome_rims::EQUATOR;
use sweep::test_support::lantern_rims::NECK;
use sweep::test_support::waisted_rims::{BASE, WAIST};
use sweep::test_support::{
    Cap, ROD_FILLET, crowned_post, cube, keyed, prism, realized, rod_creases, rod_with_flat, spool,
};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::boolean::BooleanOp;
use topo::{Body, EdgeKey, query, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn v(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

/// `a ∖ b`, the one boolean these rows use.
fn subtract(a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    realized(BooleanOp::Subtract, a, b, tol())
}

/// A radius-0.3 ball centred at `c`. Same body the review probe dimples
/// its turned prism with, so the two fixtures differ in the ONE thing
/// their rows are about: whether the box is axis-aligned.
fn ball_at(c: Vec3<f64>) -> Body<f64> {
    let lp = bulge_loop(vec![v(0.0, -0.3, 1.0), v(0.0, 0.3, 0.0)]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let b = revolve(&vp, axis, Revolution::Full, tol()).unwrap().body;
    topo::transform_rigid(&b, &geom_core::RigidMotion::translation(c).unwrap()).unwrap()
}

/// The edges of `body` on LINE carriers — on a dimpled or pocketed box,
/// the box's own twelve.
fn line_edges(body: &Body<f64>) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|k| {
            body.get_edge(*k)
                .and_then(|e| body.get_curve_geom(e.curve))
                .and_then(|g| g.certified())
                .is_some_and(|c| matches!(*c.carrier(), geom::Curve3::Line(_)))
        })
        .collect()
}

/// The twelve edges of the OUTER unit box: line carriers whose midpoint
/// sits on `x = 0/1` or `y = 0/1`. A pocket's own rim is interior to the
/// top face, so this is what separates the request from the ring.
fn outer_box_edges(body: &Body<f64>) -> Vec<EdgeKey> {
    let on = |c: f64| c.abs() < 1e-9 || (c - 1.0).abs() < 1e-9;
    line_edges(body)
        .into_iter()
        .filter(|k| {
            let Some(g) = body
                .get_edge(*k)
                .and_then(|e| body.get_curve_geom(e.curve))
                .and_then(|g| g.certified())
            else {
                return false;
            };
            let (t0, t1) = g.params();
            let m = g.carrier().eval((t0 + t1) / 2.0);
            on(m.x) || on(m.y)
        })
        .collect()
}

/// The three edges meeting at `body`'s first vertex.
fn edges_at_first_vertex(body: &Body<f64>) -> Vec<EdgeKey> {
    let v0 = body.vertices().next().unwrap().0;
    query::all_edges(body)
        .into_iter()
        .filter(|k| {
            let (s, t) = body.edge_vertices(*k).unwrap();
            s == v0 || t == v0
        })
        .collect()
}

/// The refusal a request meets, or a panic naming what built instead.
fn refusal(body: &Body<f64>, edges: &[EdgeKey], r: f64, what: &str, chamfer: bool) -> BlendError {
    let out = if chamfer {
        chamfer_edges(&sweep::test_support::at_rest(body, tol()), edges, r, tol())
    } else {
        fillet_edges(&sweep::test_support::at_rest(body, tol()), edges, r, tol())
    };
    match out {
        Err(e) => e.error,
        Ok(_) => panic!("{what}: expected a refusal, the request built"),
    }
}

/// Execute the second request a recourse names and assert the outcome
/// it promises: a body that builds and passes tier-3 validation.
fn builds(body: &Body<f64>, edges: &[EdgeKey], r: f64, what: &str) {
    let out = fillet_edges(&sweep::test_support::at_rest(body, tol()), edges, r, tol())
        .unwrap_or_else(|e| panic!("{what}: the recourse's own request must build, got {e:?}"));
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("{what}: and the result must be tier-3 valid, got {e:?}"));
}

/// [`builds`] for the chamfer verb.
fn chamfers(body: &Body<f64>, edges: &[EdgeKey], r: f64, what: &str) {
    let out = chamfer_edges(&sweep::test_support::at_rest(body, tol()), edges, r, tol())
        .unwrap_or_else(|e| panic!("{what}: the recourse's own request must build, got {e:?}"));
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("{what}: and the result must be tier-3 valid, got {e:?}"));
}

/// The refusal carries exactly the recourse under test.
fn carries(err: &BlendError, recourse: &str, what: &str) {
    let shown = err.render(geom_brep::recourse::Reading::Build);
    assert!(
        shown.contains(recourse),
        "{what}: the refusal must carry its own recourse.\n  got: {shown}"
    );
}

// ------------------------------------------------------------------
// Followable: the second request the sentence names is answered.
// ------------------------------------------------------------------

/// **`FILLET3_RADIUS_RECOURSE` — "reduce the fillet radius".**
///
/// The unit disc's base rim is a plane–cylinder rim with a unit
/// cylinder's curvature headroom; `r = 2` exhausts it. The reduced
/// radius the sentence endorses then builds on the SAME request.
///
/// The sentence's other clause — "blend a support with more curvature
/// headroom" — names a different body, not a second request against
/// this one, and is not pinned here.
#[test]
fn the_radius_recourse_reduces_to_a_radius_that_builds() {
    let disc = keyed::disc_of_arcs(2, 1.0, 1.0, tol());
    let rim = disc.cap_rim(0, Cap::Bottom);
    let body = disc.body;
    let err = refusal(&body, &rim, 2.0, "r = 2 on a unit cylinder's rim", false);
    assert!(
        matches!(err, BlendError::RadiusHeadroom { .. }),
        "the curvature headroom is what refuses, got {err:?}"
    );
    carries(&err, FILLET3_RADIUS_RECOURSE, "radius headroom");
    builds(&body, &rim, 0.1, "the reduced radius");
}

/// **`FILLET3_CLEARANCE_RECOURSE` — "reduce the blend size".**
///
/// The waisted revolve's base rim at `r = 0.5` sets back further than
/// the cone wall is wide, so the screen cannot certify the wall
/// survives; the two setbacks are ONE chain's, so this is the
/// non-splittable sentence. The reduced size builds.
///
/// The sentence's other clause — "enlarge the band's support faces" — is a
/// different body, and is not pinned here.
#[test]
fn the_clearance_recourse_reduces_to_a_blend_size_that_builds() {
    let waisted = keyed::waisted(tol());
    let rim = waisted.rim(0, BASE);
    let body = waisted.body;
    assert_eq!(rim.len(), 1, "the base rim is one closed edge");
    let err = refusal(&body, &rim, 0.5, "r = 0.5 on the base rim", false);
    assert!(
        matches!(
            err,
            BlendError::FaceClearanceUncertified {
                cross_chain: false,
                ..
            }
        ),
        "one chain's two setbacks: the non-splittable clearance sentence, got {err:?}"
    );
    carries(&err, FILLET3_CLEARANCE_RECOURSE, "face clearance");
    builds(&body, &rim, 0.05, "the reduced blend size");
}

/// The plate bored by a declared-cusp lune: its kiss is a slit, a strut
/// where the plate's material meets itself across one tangent plane.
/// Returns the body, the kiss, and one of the plate's own vertical
/// corners, a definite-angle edge.
fn lune_slit_plate() -> (Body<f64>, EdgeKey, EdgeKey) {
    let plate = bulge_loop(sweep::test_support::corners(&[
        (-1.0, -1.0),
        (3.0, -1.0),
        (3.0, 5.0),
        (-1.0, 5.0),
    ]));
    let body = sweep::test_support::extruded(
        SketchPlane::xy(),
        vec![plate, sweep::test_support::lune(tol())],
        1.0,
        tol(),
    );
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let ends = |e: EdgeKey| {
        let (v0, v1) = body.edge_vertices(e).unwrap();
        [point(v0), point(v1)]
    };
    let on_cylinders = |e: EdgeKey| {
        let (a, b) = topo::readback::edge_sides(&body, e).unwrap().faces();
        [a, b]
            .iter()
            .all(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
    };
    let edges = query::all_edges(&body);
    let kiss = *edges
        .iter()
        .find(|&&e| on_cylinders(e))
        .expect("the slit is a strut between the two arcs' walls");
    let corner = *edges
        .iter()
        .find(|&&e| {
            ends(e)
                .iter()
                .all(|p| (p.x - 3.0).abs() < 1e-9 && (p.y - 5.0).abs() < 1e-9)
        })
        .expect("the plate's vertical corner at (3, 5)");
    (body, kiss, corner)
}

/// **`FILLET3_BALL_ROOM_RECOURSE` — "reduce the fillet radius until a
/// ball of it rolls along the edge touching both faces".**
///
/// The dome's equator is a plane through the centre of a unit sphere,
/// and the ball rests inside the sphere: no ball of `R/2` or more rolls
/// along the rim touching both (`sweep::blend::BlendDecision::BallRoom`, room `R − 2r`). At `r = 0.6` it
/// refuses so, and the reduced radius builds and validates.
#[test]
fn the_ball_room_recourse_is_followed_by_a_ball_that_fits() {
    let dome = keyed::dome(1.0, tol());
    let rim = [dome.one_edge_rim(0, EQUATOR)];
    let body = dome.body;
    let err = refusal(&body, &rim, 0.6, "a ball past half the sphere", false);
    assert!(
        matches!(
            err,
            BlendError::BallDoesNotFit { margin, .. }
                if margin.predicate == sweep::blend::BlendDecision::BallRoom.erased() && margin.sign == Sign::Negative
        ),
        "a ball past half the sphere does not fit, got {err:?}"
    );
    carries(&err, FILLET3_BALL_ROOM_RECOURSE, "ball room");
    builds(&body, &rim, 0.1, "the ball that fits");
}

/// **`FILLET3_KNIFE_RECOURSE` — "reduce the fillet radius until the
/// ball fits in the crescent".**
///
/// The lune's crescent opens to `R_big − R_small = 1`, so the slit's
/// ball does not exist at `r = 1.2` (`sweep::blend::BlendDecision::KnifeRoom`), and the
/// reduced radius the sentence names builds and validates.
#[test]
fn the_knife_recourse_is_followed_by_a_ball_that_fits_the_crescent() {
    let (body, kiss, _) = lune_slit_plate();
    let err = refusal(&body, &[kiss], 1.2, "a slit wider than its crescent", false);
    assert!(
        matches!(
            err,
            BlendError::KnifeEdge {
                margin,
                refusal: KnifeRefusal::NoRoom { .. },
                ..
            } if margin.predicate == sweep::blend::BlendDecision::KnifeRoom.erased() && margin.sign == Sign::Negative
        ),
        "a ball wider than the crescent has no room, got {err:?}"
    );
    carries(&err, FILLET3_KNIFE_RECOURSE, "knife room");
    builds(&body, &[kiss], 0.3, "the ball that fits the crescent");
}

/// **No fixture in this suite reaches `FILLET3_WEDGE_RECOURSE`** —
/// "blend an edge whose supports meet at a definite angle or definitely
/// tangent".
///
/// It is the lever of an in-band convexity sign only: an edge whose
/// dihedral is neither definite nor definitely zero at its arm. The
/// slit this row used to witness decides Zero, and a knife now builds
/// where its ball is defined, so the caller meets a band, not the
/// sentence. **The premise:** no door here authors an edge whose wedge
/// lands within the band of tangency, and this row goes red where the
/// slit stops building. The missing witness is its own row,
/// `work/band/the-in-band-wedge-recourse-has-no-witness.md`.
#[test]
fn the_wedge_recourse_has_no_witness_in_this_suite() {
    let (body, kiss, corner) = lune_slit_plate();
    builds(&body, &[kiss], 0.05, "the slit's own fillet");
    builds(&body, &[corner], 0.05, "the definite-angle edge");
}

/// **`FILLET3_CHAIN_RECOURSE` — at the junction it still fires at.**
///
/// Chain G1 refuses only where a CURVED link meets another at a
/// definite angle: between two plane–plane links a turn breaks the
/// chain into two ends instead. The witness is a prism's top front edge
/// and the half-round arc it meets at a kink. The sentence then says
/// to supply a tangent-continuous chain, and the row executes one: a
/// whole smooth rim, the dome's equator, builds. Its retired clause —
/// "request every edge of EVERY corner the chain terminates at" — is
/// gone with the run-out it answered: one edge of a cube, and the three
/// edges of one corner, each build now (`band_planar_cut_off`).
#[test]
fn the_chain_recourse_is_followed_by_a_tangent_continuous_chain() {
    // The boss's base arc and a boss's side round opposite ways, so no plan
    // builds their turn.
    let body = crate::band_mixed_corner::disc_corner();
    let es = crate::band_mixed_corner::at(&body, (0.0, -1.0, 0.0));
    let err = refusal(
        &body,
        &es[..2],
        0.1,
        "a line and an arc rounding opposite ways",
        true,
    );
    assert!(
        matches!(err, BlendError::ChainNotG1 { .. }),
        "a line meeting an arc at a corner is not tangent-continuous, got {err:?}"
    );
    carries(&err, FILLET3_CHAIN_RECOURSE, "chain not G1");
    assert!(
        !FILLET3_CHAIN_RECOURSE.contains("EVERY corner"),
        "the retired clause is gone: {FILLET3_CHAIN_RECOURSE}"
    );
    let d = keyed::dome(1.0, tol());
    builds(
        &d.body,
        &[d.one_edge_rim(0, EQUATOR)],
        0.1,
        "a whole smooth rim",
    );
}

/// **`FILLET3_CORNER_RECOURSE` — the ends it names, each built, and the
/// residue it names, refused.**
///
/// An edge ending at a curved end face refuses with this sentence. Its three positive clauses are then executed on a cube: the
/// edge alone, cut off in the plane end faces at both ends; two edges
/// of one corner whose feet on the third meet (a cube's, symmetric about
/// it), meeting in a mitre, or stand clearly apart, the far band
/// overrunning it; and every edge of every corner, the corner patch. Of the residue, the
/// third edge of a mitred corner blended in a later call refuses with
/// this sentence — whose last clause, requesting it in the same call,
/// builds.
#[test]
fn the_corner_recourse_names_a_fully_requested_uniform_corner_that_builds() {
    let (round, edge) = half_round_end();
    let err = refusal(&round, &[edge], 0.1, "a curved end face", false);
    assert!(
        matches!(
            err,
            BlendError::UnbuiltEnd(UnbuiltEnd::CurvedEndFace { .. })
        ),
        "a curved end face, got {err:?}"
    );
    carries(&err, FILLET3_CORNER_RECOURSE, "curved end face");
    let body = cube(1.0, tol());
    let edges = query::all_edges(&body);
    let corner = edges_at_first_vertex(&body);
    builds(&body, &edges[..1], 0.1, "the edge alone, cut off");
    builds(&body, &corner[..2], 0.1, "two edges of a symmetric corner");
    builds(&body, &edges, 0.1, "every corner fully requested");
    // Of the turns whose bands' feet stand apart, the leaning wall's and
    // the sheared box's supplementary corner's fillets each build the
    // overrun past the mitre. The supplementary corner's chamfer feet
    // coincide, so it mitres.
    let (leaning, _) = crate::common::operands::leaning_turn(0.5);
    let sheared = crate::common::operands::parallelepiped(0.3);
    let pair = |body: &topo::Body<f64>, v: [f64; 3], a: [f64; 3], b: [f64; 3]| {
        [
            crate::band_planar_cut_off::edge(body, v, a),
            crate::band_planar_cut_off::edge(body, v, b),
        ]
    };
    let supplementary = pair(&sheared, [2.3, 0.3, 1.0], [0.3, 0.3, 1.0], [2.3, 1.8, 1.0]);
    builds(
        &leaning,
        &pair(&leaning, [0.5, 0.0, 1.0], [2.0, 0.0, 1.0], [0.5, -1.5, 1.0]),
        0.1,
        "an asymmetric turn",
    );
    builds(&sheared, &supplementary, 0.1, "a supplementary turn");
    chamfers(
        &sheared,
        &supplementary,
        0.1,
        "a supplementary turn's chamfer",
    );
    let mitred = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &corner[..2],
        0.1,
        tol(),
    )
    .expect("the mitre builds");
    let third = mitred
        .naming
        .meridian_remnants
        .iter()
        .find(|(_, source)| *source == corner[2])
        .map(|(e, _)| *e)
        .expect("the third edge's surviving piece");
    let later = refusal(&mitred.body, &[third], 0.1, "the third edge later", false);
    assert!(
        matches!(
            later,
            BlendError::UnbuiltEnd(UnbuiltEnd::Valence { valence: 4, .. })
        ),
        "the turn foot has four edges, got {later:?}"
    );
    carries(&later, FILLET3_CORNER_RECOURSE, "turn foot");
    builds(&body, &corner, 0.1, "the third edge in the same call");
}

/// **`FILLET3_TURN_RECOURSE` — "make the two bands' feet meet, for a
/// chamfer move them clearly apart, or request that edge too".** The
/// leaning wall's chamfer at a lean the turn reads in band
/// (`band_turn_overrun_verdict`'s window, scaled with the run's band)
/// escalates and carries the sentence. Each end it names builds: the
/// feet meeting at equal face angles (no lean) and at supplementary ones
/// (the sheared box's corner), the feet clearly apart by a more
/// asymmetric corner (a lean of `0.5`) and by a larger setback (the same
/// lean at `0.5`), each the overrun, and the third edge requested in the
/// same call, the corner patch. The fillet's turn reads in band at a
/// `60°` corner skewed by a few millionths of a degree (its gap is linear
/// in the skew), and its ends build the same way: equal face angles, a
/// more asymmetric corner, a five times larger radius at the same skew,
/// and the third edge requested too. At a box corner leaning its wall
/// (`fillet_turn_recourse_at_a_box_corner`) a larger setback or a
/// slightly more asymmetric corner hands on to the far band's ellipse
/// in band, whose own recourse is then followed to a build.
#[test]
fn the_turn_recourse_builds_at_each_end_it_names() {
    use crate::band_planar_cut_off::edge;
    use crate::common::operands::{
        lean_in_band, leaning_turn, leaning_turn_in_band, parallelepiped,
    };
    let (leaning, bands) = leaning_turn_in_band(tol());
    let err = refusal(&leaning, &bands, 0.1, "a turn in band", true);
    assert!(
        matches!(
            err,
            BlendError::Escalated {
                decision: BlendDecision::TurnFeetGap
                    | BlendDecision::TurnOverrunChord
                    | BlendDecision::TurnFeet,
                ..
            }
        ),
        "a turn in band escalates on its readings, got {err:?}"
    );
    carries(&err, FILLET3_TURN_RECOURSE, "a turn in band");
    let (square, turn) = leaning_turn(0.0);
    chamfers(&square, &turn, 0.1, "equal face angles");
    let sheared = parallelepiped(0.3);
    let w = [2.3, 0.3, 1.0];
    chamfers(
        &sheared,
        &[
            edge(&sheared, w, [0.3, 0.3, 1.0]),
            edge(&sheared, w, [2.3, 1.8, 1.0]),
        ],
        0.1,
        "supplementary face angles",
    );
    let (apart, turn) = leaning_turn(0.5);
    chamfers(
        &apart,
        &turn,
        0.1,
        "the feet clearly apart, a more asymmetric corner",
    );
    let larger = chamfer_edges(
        &sweep::test_support::at_rest(&leaning, tol()),
        &bands,
        0.5,
        tol(),
    )
    .unwrap_or_else(|e| panic!("a larger setback: the recourse's request must build, got {e:?}"));
    validate_geometric(&larger.body, tol())
        .unwrap_or_else(|e| panic!("a larger setback: tier 3, got {e:?}"));
    assert!(
        !larger
            .coincidences
            .iter()
            .any(|r| r.relation == topo::Relation::CommonFoot),
        "a larger setback moves the feet apart: the overrun, not a mitre"
    );
    let s = lean_in_band(tol());
    let third = edge(&leaning, [s, 0.0, 1.0], [0.0, 0.0, 0.0]);
    chamfers(
        &leaning,
        &[bands[0], bands[1], third],
        0.1,
        "the third edge in the same call",
    );
    fillet_turn_recourse();
    fillet_turn_recourse_at_a_box_corner();
}

/// [`the_turn_recourse_builds_at_each_end_it_names`]'s fillet legs.
fn fillet_turn_recourse() {
    use crate::band_turn_overrun_probe::Cone;
    use crate::band_turn_overrun_verdict::corner;
    let z = Band::linear(tol()).expect("the run's band").zero() / 1e-9;
    let at = |b: f64| {
        corner(&Cone::angles(
            [60f64.to_radians(), b.to_radians()],
            90f64.to_radians(),
        ))
    };
    let (skewed, bands) = at(60.0 + 2e-6 * z);
    let err = refusal(&skewed, &bands, 0.1, "a fillet turn in band", false);
    assert!(
        matches!(
            err,
            BlendError::Escalated {
                decision: BlendDecision::TurnFeetGap
                    | BlendDecision::TurnOverrunChord
                    | BlendDecision::TurnFeet,
                ..
            }
        ),
        "a fillet turn in band escalates on its readings, got {err:?}"
    );
    carries(&err, FILLET3_TURN_RECOURSE, "a fillet turn in band");
    let (equal, turn) = at(60.0);
    builds(&equal, &turn, 0.1, "a fillet's equal face angles");
    let (apart, turn) = at(80.0);
    builds(
        &apart,
        &turn,
        0.1,
        "a fillet's feet apart, a more asymmetric corner",
    );
    let larger = fillet_edges(
        &sweep::test_support::at_rest(&skewed, tol()),
        &bands,
        0.5,
        tol(),
    )
    .unwrap_or_else(|e| panic!("a fillet's larger radius: the request must build, got {e:?}"));
    validate_geometric(&larger.body, tol())
        .unwrap_or_else(|e| panic!("a fillet's larger radius: tier 3, got {e:?}"));
    assert!(
        !larger
            .coincidences
            .iter()
            .any(|r| r.relation == topo::Relation::CommonFoot),
        "a larger radius moves the feet apart: the overrun, not a mitre"
    );
    // The corner is the origin; its third edge is the other one there.
    let at_origin = |v: topo::VertexKey| {
        let p = skewed
            .get_point(skewed.get_vertex(v).unwrap().point)
            .unwrap();
        p.x.abs() + p.y.abs() + p.z.abs() < 1e-12
    };
    let third = query::all_edges(&skewed)
        .into_iter()
        .find(|e| {
            let (v0, v1) = skewed.edge_vertices(*e).unwrap();
            !bands.contains(e) && (at_origin(v0) || at_origin(v1))
        })
        .expect("the corner's third edge");
    builds(
        &skewed,
        &[bands[0], bands[1], third],
        0.1,
        "a fillet's third edge in the same call",
    );
}

/// [`the_turn_recourse_builds_at_each_end_it_names`]'s fillet legs at
/// a box corner whose wall leans a few millionths of a degree
/// (`leaning_turn`, positive), where the far band is cut off at the
/// leaning wall. Its legs build: a five times larger radius, or a lean
/// ten times past the turn's band, the overrun, its far band ending in
/// the exact ellipse however near-circular; squared, the feet meet and
/// the corner mitres.
fn fillet_turn_recourse_at_a_box_corner() {
    use crate::common::operands::leaning_turn;
    let band = Band::linear(tol()).expect("the run's band");
    let z = band.zero() / 1e-9;
    let lean = |deg: f64| leaning_turn(deg.to_radians().tan());
    let fillet = |deg: f64, r: f64| {
        let (body, turn) = lean(deg);
        fillet_edges(&sweep::test_support::at_rest(&body, tol()), &turn, r, tol())
    };
    let (body, turn) = lean(2e-6 * z);
    let err = refusal(&body, &turn, 0.1, "a box fillet turn in band", false);
    assert!(
        matches!(
            err,
            BlendError::Escalated {
                decision: BlendDecision::TurnFeetGap
                    | BlendDecision::TurnOverrunChord
                    | BlendDecision::TurnFeet,
                ..
            }
        ),
        "a box fillet turn in band escalates on its readings, got {err:?}"
    );
    carries(&err, FILLET3_TURN_RECOURSE, "a box fillet turn in band");
    for (what, deg, r) in [
        ("a larger setback", 2e-6 * z, 0.5),
        ("a more asymmetric corner", 1e-4 * z, 0.1),
    ] {
        let out = fillet(deg, r).unwrap_or_else(|e| panic!("{what}: builds, got {:?}", e.error));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
        assert!(
            !out.coincidences
                .iter()
                .any(|c| c.relation == topo::Relation::CommonFoot),
            "{what}: the overrun"
        );
        // The leaning prism is `band_turn_overrun_oracles::leaning` at
        // unit height and scale, so its overrun oracle reads the build.
        let s = deg.to_radians().tan();
        let want = crate::band_turn_overrun_fillet::poly_taken(
            &crate::band_turn_overrun_oracles::leaning(s, 1.0, 1.0),
            &crate::band_turn_overrun_oracles::TURN,
            r,
        );
        let ((v0, p0), (v1, p1)) = (
            crate::band_planar_cut_off::volume_enclosure(&lean(deg).0),
            crate::band_planar_cut_off::volume_enclosure(&out.body),
        );
        assert!(
            p0 + p1 < crate::band_planar_cut_off::pad_ceiling()
                && (v0 - v1 - want).abs() < 1e-11 + crate::band_planar_cut_off::midpoint_tol(),
            "{what}: ΔV {} ± {:e} against the oracle's {want}",
            v0 - v1,
            p0 + p1
        );
    }
    let out = fillet(0.0, 0.1).unwrap_or_else(|e| panic!("squared: builds, got {:?}", e.error));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("squared: tier 3, got {e:?}"));
    assert!(
        out.coincidences
            .iter()
            .any(|c| c.relation == topo::Relation::CommonFoot),
        "squared, the feet meet: the mitre"
    );
}

/// **`FILLET3_CORNER_INDEPENDENCE_RECOURSE` — followed by each of its
/// levers, at the corner classifier itself.**
///
/// **No fixture in this suite reaches `sweep::blend::BlendDecision::CornerIndependence` in
/// band through a door.** The PREMISE: an in-band determinant at a
/// uniform trivalent corner needs three faces all nearly parallel to
/// one line — two faces nearly coplanar, or the apex of a tall, sharp
/// three-sided pyramid — and no builder these rows use mints either. So
/// the row runs the classifier both doors run (`battery::corner_independence`)
/// on such a trihedron, reads the refusal it carries, and executes each
/// lever the sentence names on the same corner: a face tilted clear, a
/// larger blend size, and the tolerance the ending offers.
#[test]
fn the_corner_independence_recourse_is_followed_by_each_of_its_levers() {
    // At the least ε the offered tolerance (its value and following it)
    // stands down; the escalation and the other two levers still run.
    let offers = !test_utils::the_offer_stands_down(
        geom_core::Tol::witness().eps(),
        "the_corner_independence_recourse_is_followed_by_each_of_its_levers",
    );
    let vertex = topo::VertexKey::default();
    let band = Band::linear(tol()).unwrap();
    let k = band.k();
    // `det(x, y, n) = n.z`, so the third face's tilt off the first is the
    // margin at size 1, inside the band.
    let t = (band.zero() + band.escalate()) / 2.0;
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let near = [x, y, Vec3::new((1.0 - t * t).sqrt(), 0.0, t)];
    let err = corner_independence(vertex, near, 1.0, band).unwrap_err();
    assert!(
        matches!(
            err,
            BlendError::Escalated {
                decision: BlendDecision::CornerIndependence,
                ..
            }
        ),
        "a nearly flat trihedron escalates the independence decision, got {err:?}"
    );
    let text = err.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains(FILLET3_CORNER_INDEPENDENCE_RECOURSE) && !text.contains("declare"),
        "{text}"
    );
    // The faces tilted clear of one line.
    corner_independence(vertex, [x, y, Vec3::new(0.0, 0.0, 1.0)], 1.0, band)
        .expect("an orthonormal corner passes");
    // A larger size, which the margin grows with.
    corner_independence(vertex, near, 2.0 * k, band).expect("the same corner at a larger size");
    if !offers {
        assert!(!text.contains("tighten the tolerance"), "{text}");
        return;
    }
    // The tolerance the ending names, at the margin's own value.
    let offered: f64 = text
        .split_once("tighten the tolerance below ")
        .and_then(|(_, tail)| tail.strip_suffix(" m"))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("the ending offers a valued tolerance: {text}"));
    assert!(
        geom_core::test_support::is_told_offer_of(offered, t / k),
        "{text}"
    );
    let tighter = Band::new(offered / 2.0, offered / 2.0 * k).unwrap();
    corner_independence(vertex, near, 1.0, tighter).expect("decided passing below the offer");
}

/// **`FILLET3_ASSEMBLY_RECOURSE` — the refusal it rides carries it, and
/// every door it names is executed.** Four of them: the open clause and
/// three readings of the closed clause's "whole latitude rim".
///
/// The refusal: an OPEN chain whose supports are not plane–plane (the
/// edge between a wedge wall and the sphere zone of a PARTIAL revolve),
/// which has no built termination at a corner whose three edges are all
/// requested — the sentence's own open-chain clause, so it is true at the
/// site that carries it.
///
/// The sentence names requests that carve, and each is built here:
/// one-link open plane–plane chains ending at fully requested
/// trivalent corners of one convexity (the cube whole), a whole
/// latitude rim (the dome's equator), the same on a CONCAVE rim (the
/// waisted revolve's waist, whose band adds material — a whole rim
/// carves at either material side), and a whole rim whose arcs all lie
/// on ONE face (the REPAIRED lantern's neck: `merge_coplanar_faces`
/// fuses each pole cap's two half-disks into one face, as every boolean
/// consumer must, leaving both arcs on ONE plane face with trivalent
/// crossings).
///
/// What is NOT pinned: "of one convexity" admits an all-concave
/// plane–plane corner, which no fixture here builds.
#[test]
fn the_assembly_recourse_names_four_doors_that_all_carve() {
    // A PARTIAL revolve of the dome profile: its equator is an arc
    // between a plane and a sphere that ends at the wedge's two cut
    // walls, which hold its axis.
    let wedge = keyed::revolved_about_y(
        sweep::test_support::dome_profile(1.0),
        sweep::Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    );
    let arc = wedge.rim_seed(0, EQUATOR);
    let wedge = wedge.body;
    builds(
        &wedge,
        &[arc],
        0.05,
        "an arc of a latitude rim ending at flat faces that hold its axis",
    );
    // An octant of a ball, each of whose arcs builds alone, with all
    // three edges at one of its corners requested together.
    let octant = sweep::test_support::revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), (core::f64::consts::PI / 8.0).tan()),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        sweep::Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    );
    let at_corner = |v| {
        let p = octant.get_vertex(v).unwrap().point;
        (octant.get_point(p).unwrap().x - 1.0).abs() < 1e-9
    };
    let flat = query::SurfaceKindSet::just(geom::SurfaceKind::Plane);
    let corner: Vec<_> = query::all_edges(&octant)
        .into_iter()
        .filter(|&e| {
            let (a, b) = octant.edge_vertices(e).unwrap();
            at_corner(a) || at_corner(b)
        })
        .collect();
    assert_eq!(corner.len(), 3, "the octant's corner is trivalent");
    let round = query::SurfaceKindSet::just(geom::SurfaceKind::Sphere);
    let arcs = corner
        .iter()
        .filter(|&&e| query::edge_adjacent_matches(&octant, e, flat, round));
    for &edge in arcs {
        builds(
            &octant,
            &[edge],
            0.05,
            "an arc of the octant's corner alone",
        );
    }
    let err = refusal(
        &octant,
        &corner,
        0.05,
        "a corner of an octant of a ball",
        false,
    );
    // The refusal is pinned by its exact detail, not by a substring that
    // several other `UnsupportedChain` arms also satisfy.
    assert!(
        matches!(&err, BlendError::UnsupportedChain { detail, .. }
            if *detail == "an open link is not plane–plane, ruled, or a band of revolution \
                 with both ends built"),
        "an open chain whose link is neither plane–plane, nor ruled, nor a band of revolution \
         ending at junctions and cut-offs has no built termination: {err:?}"
    );
    carries(&err, FILLET3_ASSEMBLY_RECOURSE, "unsupported chain");
    // The clause's conditions, each true of every open chain the surgery
    // carves and each a reader needs: a link neither plane–plane nor a
    // band of revolution ending at tangent junctions and flat faces
    // through its axis, or an end that is not a trivalent vertex between
    // planes, still refuses. Pinned one
    // by one, so dropping any is red.
    for condition in [
        "chains of plane\u{2013}plane links",
        "and tangent bands of revolution",
        "ending at trivalent vertices between planes",
        "an arc between flat faces through its axis",
    ] {
        assert!(
            FILLET3_ASSEMBLY_RECOURSE.contains(condition),
            "the assembly recourse lost {condition:?}: {FILLET3_ASSEMBLY_RECOURSE}"
        );
    }

    let d = keyed::dome(1.0, tol());
    let equator = d.one_edge_rim(0, EQUATOR);
    let d = d.body;

    let boxy = cube(1.0, tol());
    builds(
        &boxy,
        &query::all_edges(&boxy),
        0.1,
        "single plane–plane links at fully-requested corners",
    );
    // A cube whose bottom side was authored as a declared straight
    // continuation, its walls merged: the continuation's vertex is
    // joined at rest, so each rim reaches the blend as one link.
    let t = tol();
    let joined: profile::ProfileLoop<f64> = profile::start(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .and_then(|p| p.line(0.5, t))
        .and_then(|p| p.tangent().line_to(Point2::new(1.0, 0.0), t))
        .and_then(|p| p.turn(core::f64::consts::FRAC_PI_2, t))
        .and_then(|p| p.line(1.0, t))
        .and_then(|p| p.turn(core::f64::consts::FRAC_PI_2, t))
        .and_then(|p| p.line(1.0, t))
        .and_then(|p| p.line_to(profile::Start, t))
        .expect("the continuation authors")
        .into();
    let prof = Profile::new(SketchPlane::xy(), vec![joined])
        .validate(t)
        .expect("the profile validates");
    let mut merged = sweep::extrude(
        &prof,
        sweep::Extrusion::straight(1.0, ExtrudeSide::Along),
        t,
    )
    .expect("the prism extrudes")
    .body
    .into_body();
    merged
        .merge_coplanar_faces(t)
        .expect("the continuation's walls merge");
    builds(
        &merged,
        &query::all_edges(&merged),
        0.1,
        "plane–plane links of a merged continuation, each rim one link",
    );
    builds(&d, &[equator], 0.1, "a closed circular plane–sphere rim");
    let waisted = keyed::waisted(tol());
    let waist = waisted.rim(0, WAIST);
    let body = waisted.body;
    assert_eq!(waist.len(), 1, "the waist rim is one closed edge");
    builds(
        &body,
        &waist,
        0.05,
        "a concave closed rim, on the other material side",
    );
    let lantern = sweep::test_support::keyed::lantern(tol());
    let mut repaired = lantern.body.clone();
    repaired
        .merge_coplanar_faces(tol())
        .expect("the pole-split caps repair");
    let neck = lantern.rim_in(&repaired, 0, NECK);
    assert_eq!(neck.len(), 1, "the repaired neck rim is one closed edge");
    builds(
        &repaired,
        &neck,
        0.05,
        "a closed rim whose ONE host face carries every arc",
    );
}

/// **`FILLET3_SPINE_KIND_RECOURSE` — five support kinds, then two
/// families they may meet in.**
///
/// The crowned post's shoulder is a SPINDLE sheet, a kind no arm traces,
/// so it reaches the refusal that carries the sentence.
///
/// **What this row pins is that a representative request of each
/// family BUILDS**, which is the followability bar: the dome's
/// plane–sphere rim and the spool's torus–plane one for the coaxial
/// family, and the rod's
/// cylinder–plane crease — the ruled door's own pair, terminating in
/// transverse caps — for the ruled one. It is deliberately not a
/// completeness check over the arm table: whether the sentence names a
/// kind and a family for EVERY arm is decided by reading the table,
/// which
/// `verbs_arms2_arms::the_spine_kind_recourse_names_a_family_for_every_arm`
/// does. A clause naming a door that does not open is caught here; a
/// door the sentence forgets to name is caught there.
#[test]
fn the_spine_kind_recourse_names_an_analytic_pair_that_builds() {
    let post = crowned_post(tol());
    let err = refusal(
        &post.body,
        &[post.one_edge_rim(0, 3)],
        0.05,
        "an edge on a spindle sheet",
        false,
    );
    assert!(
        matches!(err, BlendError::SpineUnsupported { .. }),
        "the spindle sheet has no analytic arm, got {err:?}"
    );
    carries(&err, FILLET3_SPINE_KIND_RECOURSE, "spine unsupported");

    let coaxial = keyed::dome(1.0, tol());
    builds(
        &coaxial.body,
        &[coaxial.one_edge_rim(0, EQUATOR)],
        0.1,
        "a rim between two coaxial surfaces of revolution",
    );
    let s = spool(Revolution::Full, tol());
    let on_torus = |e: &EdgeKey| {
        let sides = topo::readback::edge_sides(&s, *e).unwrap();
        let torus = |f| matches!(s.face_surface(f), Ok(geom::Surface::Torus { .. }));
        torus(sides.plus.face) != torus(sides.minus.face)
    };
    let rim = query::all_edges(&s).into_iter().find(on_torus);
    builds(
        &s,
        &[rim.expect("the spool's torus wall meets a flat")],
        0.05,
        "a rim with a torus support",
    );

    // The ruled family's own pair, not a cube edge: a caller reading
    // "a ruling shared by two supports that are each a plane or a
    // cylinder" and holding a rod requests its cylinder–plane creases,
    // which carve between transverse caps.
    let rod = rod_with_flat(tol());
    builds(
        &rod,
        &rod_creases(&rod),
        ROD_FILLET,
        "a straight edge along a ruling shared by a cylinder and a plane",
    );
}

/// **`CHAMFER_ARM_RECOURSE` — "chamfer edges whose two supports are
/// both planes, or are planes, spheres, cylinders, cones or tori about
/// one axis that the edge runs round: a whole rim, an arc of one between
/// flat faces through its axis, or a rounded outline, its lines and arcs
/// together".**
///
/// The rod's crease is cylinder–plane along a ruling, which no arm of the
/// chamfer takes. The requests the sentence names are the cube, a dome's
/// equator, a post's top rim, a quarter post's top arc and a rounded
/// outline's top, and each
/// chamfers.
#[test]
fn the_chamfer_arm_recourse_names_a_plane_plane_pair_that_chamfers() {
    let rod = rod_with_flat(tol());
    let err = refusal(
        &rod,
        &rod_creases(&rod)[..1],
        0.05,
        "chamfering a crease along a ruling",
        true,
    );
    assert!(
        matches!(err, BlendError::ChamferArmUnsupported { .. }),
        "the chamfer's own arm table refuses, got {err:?}"
    );
    carries(&err, CHAMFER_ARM_RECOURSE, "chamfer arm unsupported");

    let boxy = cube(1.0, tol());
    chamfers(
        &boxy,
        &query::all_edges(&boxy),
        0.1,
        "a both-planes chamfer request",
    );
    let d = keyed::dome(1.0, tol());
    chamfers(
        &d.body,
        &[d.one_edge_rim(0, EQUATOR)],
        0.1,
        "a rim between a sphere and a plane",
    );
    let post = sweep::test_support::keyed::cylinder_of_arcs_at(
        2,
        0.5,
        Point2::new(0.0, 0.0),
        0.0,
        1.0,
        tol(),
    );
    chamfers(&post.body, &post.cap_rim(0, Cap::Top), 0.1, "a whole rim");
    let q = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    let quarter = crate::band_open_mixed_chain::outline::<f64>(
        &[(1.0, 0.0, q), (0.0, 1.0, 0.0), (0.0, 0.0, 0.0)],
        0.0,
        0.5,
    );
    let arc = crate::band_open_mixed_chain::edges_at(&quarter, 0.5, |x, y| x > 0.1 && y > 0.1);
    chamfers(&quarter, &arc, 0.1, "an arc of a rim");
    let rounded = prism(
        vec![
            (Point2::new(0.3, 0.0), 0.0),
            (Point2::new(1.7, 0.0), q),
            (Point2::new(2.0, 0.3), 0.0),
            (Point2::new(2.0, 0.9), q),
            (Point2::new(1.7, 1.2), 0.0),
            (Point2::new(0.3, 1.2), q),
            (Point2::new(0.0, 0.9), 0.0),
            (Point2::new(0.0, 0.3), q),
        ],
        0.5,
        tol(),
    );
    let top: Vec<EdgeKey> = query::all_edges(&rounded)
        .into_iter()
        .filter(|&e| {
            let (a, b) = rounded.edge_vertices(e).unwrap();
            let z = |v| {
                rounded
                    .get_point(rounded.get_vertex(v).unwrap().point)
                    .unwrap()
                    .z
            };
            z(a) > 0.25 && z(b) > 0.25
        })
        .collect();
    assert_eq!(top.len(), 8, "the rounded outline's top");
    chamfers(&rounded, &top, 0.1, "a rounded outline's top");
}

// ------------------------------------------------------------------
// No named constant. `Recourse::None` routes these two away from
// every constant above, and both advise anyway.
// ------------------------------------------------------------------

/// The refusal appends no named recourse constant — what the table
/// routes as `Recourse::None` — and still says something.
///
/// Reads [`ALL_RECOURSES`], the crate's one home for that list, rather
/// than a copy: these rows' whole content is that NONE of the list
/// appears, so a copy that fell behind would weaken them silently, and
/// the copy this suite used to keep is exactly the failure the home's
/// own doc records.
fn carries_no_named_recourse(err: &BlendError, what: &str) {
    let shown = err.render(geom_brep::recourse::Reading::Build);
    for (name, sentence) in ALL_RECOURSES {
        assert!(
            !shown.contains(sentence),
            "{what}: the `{name}` constant was appended, which the recourse table \
             routes away from this variant.\n  got: {shown}"
        );
    }
}

/// **`Size` advises "supply a positive radius or setback",
/// and the request it names builds.**
///
/// The recourse TABLE routes this variant to `Recourse::None`, and the
/// table's own doc calls it a variant with no advice to give — yet the
/// Display arm ends in a second request, which is a recourse by every
/// working definition this unit uses. So the sentence is followed here
/// on the same terms as a named one: the positive setback chamfers and
/// validates.
///
/// Reached through the CHAMFER door. The check is no longer only
/// there — FILLET-E1 put the shared size gate in `build.rs`, so the
/// fillet door answers `Size` too — and this row stays on
/// the chamfer because that is where the SETBACK half of the sentence
/// ("a positive radius or setback") is followable. The fillet door's
/// own row is E1's.
#[test]
fn a_nonpositive_size_gives_advice_the_recourse_table_says_it_has_none_of() {
    let body = cube(1.0, tol());
    let edges = query::all_edges(&body);
    for size in [0.0, -0.1] {
        let err = refusal(&body, &edges, size, "a nonpositive setback", true);
        assert!(
            matches!(err, BlendError::Size { .. }),
            "a nonpositive size is refused at the door, got {err:?}"
        );
        carries_no_named_recourse(&err, "a nonpositive setback");
        assert!(
            err.render(geom_brep::recourse::Reading::Build)
                .contains("supply a positive radius or setback"),
            "and it advises anyway: {err_at}",
            err_at = err.render(geom_brep::recourse::Reading::Build)
        );
    }
    chamfers(&body, &edges, 0.1, "the positive setback it names");
}

/// **A size under the band's zero advises a larger one, and the request
/// it names builds**: both doors carry the size's own lever, decided and
/// in band alike; the larger setback is followed through the chamfer, as
/// the nonpositive row above follows its own.
#[test]
fn a_size_under_the_bands_zero_is_followed_to_a_larger_one() {
    let body = cube(1.0, tol());
    let edges = query::all_edges(&body);
    let band = Band::linear(tol()).expect("the run's band forms");
    let finished = sweep::test_support::at_rest(&body, tol());
    for (size, what, decided_zero) in [
        (band.zero() / 1e3, "a size the band decides zero", true),
        (
            (band.zero() + band.escalate()) / 2.0,
            "a size in band",
            false,
        ),
    ] {
        for err in [
            fillet_edges(&finished, &edges, size, tol()).map(|_| ()),
            chamfer_edges(&finished, &edges, size, tol()).map(|_| ()),
        ] {
            let err = err.expect_err(what).error;
            let refused_as = if decided_zero {
                matches!(
                    err,
                    BlendError::Size {
                        refusal: BlendSizeRefusal::Band(_),
                    }
                )
            } else {
                matches!(
                    err,
                    BlendError::Escalated {
                        decision: BlendDecision::Size,
                        ..
                    }
                )
            };
            assert!(refused_as, "{what}: refused at the door, got {err:?}");
            carries(&err, FILLET3_SIZE_RECOURSE, what);
        }
    }
    chamfers(&body, &edges, 0.1, "the larger setback it names");
}

/// **`Repeated` advises "request each edge or contact once", and the request
/// it names builds.**
///
/// Same shape as the row above and the same table row: no constant is
/// appended, advice is given, and the deduplicated request carves.
#[test]
fn a_repeated_edge_gives_advice_the_recourse_table_says_it_has_none_of() {
    let body = cube(1.0, tol());
    let edges = query::all_edges(&body);
    let mut repeated = edges.clone();
    repeated.push(edges[0]);
    let err = refusal(&body, &repeated, 0.1, "a repeated edge", false);
    assert!(
        matches!(err, BlendError::Repeated { meet } if meet == sweep::blend::Meet::Edge(edges[0])),
        "the repeat is named, got {err:?}"
    );
    carries_no_named_recourse(&err, "a repeated edge");
    assert!(
        err.render(geom_brep::recourse::Reading::Build)
            .contains("request each edge or contact once"),
        "and it advises anyway: {err_at}",
        err_at = err.render(geom_brep::recourse::Reading::Build)
    );
    builds(&body, &edges, 0.1, "each edge requested once");
}

// ------------------------------------------------------------------
// No fixture HERE reaches the constant. Each row pins what the caller
// meets instead AND the premise its fixture fixes — never "the door
// cannot be reached", which is a claim no fixture can support and
// which two rows in this file got wrong.
// ------------------------------------------------------------------

/// **No fixture in this suite reaches `FILLET3_SPINE_RECOURSE`.**
///
/// The sentence endorses "a radius below the spine's own curvature
/// radius", which presumes the caller was told the spine folded. On the
/// one closed-form curved spine these fixtures can build — a
/// plane–sphere rim — the clearance screen answers at every radius from
/// the one that builds to `R/2`, and past it the ball does not fit
/// (`sweep::blend::BlendDecision::BallRoom`), so `SpineIrregular` is not what this caller
/// reads.
///
/// **The premise, stated as one:** on a plane–sphere rim the spine's
/// curvature limit, the face's clearance limit and the ball's room are
/// the same geometry, so the screen cannot be outrun. A body whose
/// spine folds while clearance stays ample is handed the sentence: the
/// lantern's sphere–cone shoulder is one, outside this suite
/// (`a_ball_with_no_room_at_its_rim_refuses_typed`), and its row is
/// filed.
/// That is the shape of witness to look for, and the two flipped
/// verdicts above are what makes the distinction worth writing down.
///
/// The nearest existing pin, `verbs_arms1_r1_probes::near_limit_radii_
/// refuse_typed`, accepts either variant and so does not decide this.
///
/// Red when a radius on this ladder starts refusing at the spine gate:
/// that is when the composed row is owed.
#[test]
fn the_spine_recourse_has_no_witness_in_this_suite_the_clearance_screen_answers_first() {
    let dome = keyed::dome(1.0, tol());
    let rim = [dome.one_edge_rim(0, EQUATOR)];
    let body = sweep::test_support::finished("body", dome.body, tol());
    let (mut built, mut clearance, mut no_room) = (0, 0, 0);
    for r in [0.35, 0.4, 0.45, 0.5, 0.55, 0.6, 0.7] {
        match fillet_edges(&body, &rim, r, tol()).map_err(|e| e.error) {
            Ok(_) => built += 1,
            Err(BlendError::SpineIrregular { .. }) => panic!(
                "r = {r} reaches the spine gate — {FILLET3_SPINE_RECOURSE} is followable now"
            ),
            Err(BlendError::FaceClearanceUncertified { .. }) => clearance += 1,
            Err(BlendError::BallDoesNotFit { .. }) => no_room += 1,
            Err(other) => panic!(
                "r = {r}: unexpected outcome {other_at}",
                other_at = other.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
    assert!(
        built >= 1 && clearance >= 2 && no_room >= 3,
        "the ladder must cross from building to refusing: {built} built, \
         {clearance} met the clearance screen, {no_room} found no room for the ball"
    );
}

/// **No fixture in this suite reaches `FILLET3_CONVEXITY_RECOURSE`.**
///
/// The sentence endorses splitting a chain at a convexity flip, which
/// presumes a G1 chain whose links disagree in sign.
///
/// **The premise, stated as one:** every G1 chain this kernel's doors
/// can express TODAY is a rim, and a rim's convexity is uniform, so a
/// body that mixes convexity mixes it at a CORNER and the corner tag
/// answers first. That is a property of the doors, not a theorem about
/// blends — a chain door admitting a non-rim G1 run is exactly where
/// the witness would come from, and this row goes red there.
///
/// The L prism is that body: its reflex edge makes its two ends
/// mixed-convexity vertices, and a request naming the reflex edge with
/// one other edge of its corner meets the run-out at the corner, never
/// `ConvexitySignFlip` (the whole body builds, through the mixed
/// corner). The adversarial
/// corpus agrees — `review_d2_adv_probes::d2_reached_variants` reaches
/// ten refusal classes over hundreds of requests and this is not one
/// of them.
#[test]
fn the_convexity_recourse_has_no_witness_in_this_suite() {
    let l = prism(
        vec![
            v(0.0, 0.0, 0.0),
            v(2.0, 0.0, 0.0),
            v(2.0, 1.0, 0.0),
            v(1.0, 1.0, 0.0),
            v(1.0, 2.0, 0.0),
            v(0.0, 2.0, 0.0),
        ],
        1.0,
        tol(),
    );
    let odd_and_one = sweep::test_support::reflex_edge_and_floor_leg(&l, (1.0, 1.0));
    let err = refusal(
        &l,
        &odd_and_one,
        0.1,
        "an L prism's reflex edge and one floor edge of its corner",
        false,
    );
    assert!(
        matches!(
            err,
            BlendError::UnbuiltEnd(UnbuiltEnd::RunOut { odd: Some(_), .. })
        ),
        "mixed convexity is met at the CORNER, not along a chain, got {err:?}"
    );
    assert!(
        !err.render(geom_brep::recourse::Reading::Build)
            .contains(FILLET3_CONVEXITY_RECOURSE),
        "and the caller is handed the mixed corner's recourse, not the convexity one"
    );
}

/// **`FILLET3_GEOMETRY_RECOURSE` names a ring and an order that
/// builds.**
///
/// The refusal is reached at a support face's RING of a carrier no
/// meter reads:
/// `review_fillet_e2_probes::the_geometry_recourse_reaches_the_front_door_at_an_elliptical_ring`
/// is the witness — a tilted bore through a cube's top face, the
/// twelve outer edges refused, because the ring is an ellipse and the
/// ring meters read lines and circles only.
///
/// This row follows the sentence. The old wording described only the
/// REQUEST ("blend edges whose supports are planes … carriers are lines
/// and circles"), which the twelve requested edges already satisfied —
/// a dead recourse of issue 1278's class. The sentence now says the
/// offending shape need not be one you requested and gives the lever
/// that exists: **cut the feature that leaves the ring AFTER the blend
/// rather than before it.** Executed here, on the same body, at the
/// same radius the bored body refuses.
///
/// Red if that order stops working, or if the sentence stops naming
/// the ring — either way the caller is back to advice they cannot act
/// on.
#[test]
fn the_geometry_recourse_names_a_ring_and_an_order_that_builds() {
    let bore = crate::common::tilted_bore();
    let bored = subtract(&cube(1.0, tol()), &bore);
    let outer = outer_box_edges(&bored);
    assert_eq!(outer.len(), 12, "the outer box's twelve edges");

    // The refusal, and that it is about the RING rather than anything
    // the caller named.
    let err = refusal(&bored, &outer, 0.1, "the outer edges of a bored box", false);
    assert!(
        matches!(err, BlendError::UnsupportedGeometry { .. }),
        "the ring's ellipse carriers are what refuse, got {err:?}"
    );
    let shown = err.render(geom_brep::recourse::Reading::Build);
    assert!(
        shown.contains(FILLET3_GEOMETRY_RECOURSE),
        "the caller is handed the geometry recourse: {shown}"
    );
    assert!(
        FILLET3_GEOMETRY_RECOURSE.contains("support face's own ring")
            && FILLET3_GEOMETRY_RECOURSE.contains("AFTER the blend"),
        "the sentence names the ring the refusal is about, and the order that \
         answers it: {FILLET3_GEOMETRY_RECOURSE}"
    );

    // Followed: blend first, cut the bore second.
    let blended = fillet_edges(
        &sweep::test_support::at_rest(&cube::<f64>(1.0, tol()), tol()),
        &outer_box_edges(&cube(1.0, tol())),
        0.1,
        tol(),
    )
    .expect("the bare cube's twelve edges blend")
    .body;
    let after = subtract(&blended, &bore);
    validate_geometric(&after, tol())
        .expect("and cutting the bore into the blended cube leaves a tier-3 valid body");
}

/// **On a LATTICE-ALIGNED dimple the clearance screen answers before
/// the ring check — a property of this fixture, not of the door.**
///
/// `FILLET3_RING_RECOURSE` is front-door reachable and followable;
/// `review_fillet_e2_probes::the_ring_recourse_reaches_the_front_door_off_the_sample_lattice_and_is_followable`
/// is the composed pin, and this row is not a second copy of it.
///
/// What is measured here is the ORDER, and its premise. The battery's
/// screen samples each boundary edge at `CHAIN_SAMPLES = 9` places; a
/// sampled gap is never smaller than the true one, so which check
/// answers first depends on whether the ring's closest approach to a
/// requested edge lands ON a sample. On an axis-aligned dimpled cube it
/// does, the two margins agree, and the screen answers — the caller
/// reads the CLEARANCE recourse. Turn the same body 30° and it does
/// not, and the exact ring check answers instead.
///
/// That premise — axis alignment — is the whole content of the row, and
/// stating it as a property of the door is what made this suite file
/// the ring recourse unreachable (PR 1753).
#[test]
fn the_ring_recourse_is_screened_first_on_a_lattice_aligned_dimple() {
    let dimpled = subtract(&cube(1.0, tol()), &ball_at(Vec3::new(0.5, 0.5, 1.1)));
    let box_edges = line_edges(&dimpled);
    assert_eq!(
        box_edges.len(),
        12,
        "the dimple leaves the twelve box edges"
    );

    builds(&dimpled, &box_edges, 0.2, "a setback that clears the ring");
    let err = refusal(
        &dimpled,
        &box_edges,
        0.25,
        "a setback that reaches it",
        false,
    );
    assert!(
        matches!(err, BlendError::FaceClearanceUncertified { .. }),
        "on THIS fixture the samples land on the closest approach, so the screen \
         meters the ring gap first, got {err:?}"
    );
    assert!(
        !err.render(geom_brep::recourse::Reading::Build)
            .contains(FILLET3_RING_RECOURSE),
        "and the caller reads the clearance recourse here, not the ring one"
    );
}

/// The brick `[−2, 2]² × [0, 2.5]`'s top front edge, `y = −2, z = 2.5`.
fn top_front_edge(body: &Body<f64>) -> [EdgeKey; 1] {
    [crate::band_planar_cut_off::edge(
        body,
        [-2.0, -2.0, 2.5],
        [2.0, -2.0, 2.5],
    )]
}

/// **The clearance recourse's reorder leg — "if that face came after
/// the edge, blend before it, re-picking the edges there".**
///
/// A bore of radius `0.1` along `z` at `(0, −1.8)` crosses the band a
/// `0.4` blend of the brick's top front edge puts there: its ring lies
/// in the top face's strip and its wall runs down through the band. The
/// blend defines the result (`S − R`) and does not build a crossing, so
/// the request on the bored brick refuses under both verbs: the ring
/// lies wholly inside the strip, a mouth the band could take, so the
/// screen stands down and the reach reads the wall, which runs out of
/// the band's material through its far side with no boundary witness
/// inside it, a bound (`FaceClearance`), and the caller reads the
/// clearance sentence. Followed: the edge is re-picked on the brick, blended,
/// and the bore subtracted after. The chamfer's band is a plane strip,
/// which the Boolean serves against the bore's cylinder, so the
/// reordered request builds, tier-3 valid. The fillet's band is a
/// cylinder skew to the bore's, which the Boolean reads on its section
/// value and carries, marched, and the reordered request builds too, its
/// spline-chorded walls measured by the rotational lane.
#[test]
fn the_reorder_leg_builds_where_the_boolean_serves_the_band() {
    use crate::common::bores::bored_brick;
    use crate::common::cavity::{brick, rod};
    let d = 0.4;
    let bored = bored_brick(0.0, -1.8, 0.1);
    let edge = top_front_edge(&bored);
    for chamfer in [true, false] {
        let err = refusal(&bored, &edge, d, "the bore crosses the band", chamfer);
        assert!(
            matches!(err, BlendError::FaceClearance { bounded: true, .. }),
            "chamfer {chamfer}: the bore's mouth is in the strip, so the reach reads its \
             wall, got {err:?}"
        );
        carries(&err, FILLET3_CLEARANCE_RECOURSE, "a bore crossing the band");
    }
    let block = brick(Point3::new(-2.0, -2.0, 0.0), Point3::new(2.0, 2.0, 2.5));
    let bore = rod(Point2::new(0.0, -1.8), 0.1, -0.5, 3.5);
    let edge = top_front_edge(&block);
    let rest = sweep::test_support::at_rest(&block, tol());
    let blended = |chamfer: bool| {
        let out = if chamfer {
            chamfer_edges(&rest, &edge, d, tol())
        } else {
            fillet_edges(&rest, &edge, d, tol())
        };
        out.unwrap_or_else(|e| {
            panic!(
                "chamfer {chamfer}: the brick's edge blends: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body
    };
    let cut = |b: &Body<f64>| {
        topo::subtract(
            &sweep::test_support::at_rest(b, tol()),
            &sweep::test_support::at_rest(&bore, tol()),
            tol(),
        )
    };
    let chamfered = cut(&blended(true))
        .unwrap_or_else(|e| {
            panic!(
                "the bore after the chamfer builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body()
        .expect("the bore leaves material")
        .body
        .clone()
        .into_body();
    validate_geometric(&chamfered, tol())
        .unwrap_or_else(|e| panic!("the reordered chamfer is tier-3 valid, got {e:?}"));
    // `S − R − H`: the brick, less the chamfer's prism `d²/2 · 4`, less
    // the bore up to the chamfer plane `z = 2.1 + (y + 2)`, which is
    // linear across the bore's disc and so averages to its centre's 2.3.
    let (v, pad) = crate::band_planar_cut_off::volume_enclosure(&chamfered);
    let closed = 40.0 - d * d / 2.0 * 4.0 - std::f64::consts::PI * 0.01 * 2.3;
    assert!(
        (v - closed).abs() <= pad + 1e-9,
        "the reordered chamfer is the rule's `S − R − H`: {v} ± {pad} vs {closed}"
    );
    let filleted = cut(&blended(false))
        .unwrap_or_else(|e| {
            panic!(
                "the bore after the fillet builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body()
        .expect("the bore leaves material")
        .body
        .clone()
        .into_body();
    validate_geometric(&filleted, tol())
        .unwrap_or_else(|e| panic!("the reordered fillet is tier-3 valid, got {e:?}"));
    // `S − R − H`: the brick, less the fillet's band `(1 − π/4)·d² · 4`,
    // less the bore up to the band's quarter round, whose height over
    // the bore's disc is `2.5 − d + √(d² − (y − y₀)²)`, `y₀ = −2 + d`:
    // with `y = −1.8 + 0.1·sin θ`, `∫ 2·√(0.01 − s²)·height ds` is
    // `∫ 0.02·cos²θ·height dθ`, smooth over `θ ∈ [−π/2, π/2]`.
    let height = |y: f64| 2.5 - d + (d * d - (y + 2.0 - d).powi(2)).sqrt();
    let bore = |t: f64| 0.02 * t.cos().powi(2) * height(-1.8 + 0.1 * t.sin());
    let half = std::f64::consts::FRAC_PI_2;
    let mut held = 0.0;
    for k in 0..16 {
        let a = -half + f64::from(k) * half / 8.0;
        held += crate::common::quadrature::gk15(&bore, a, a + half / 8.0).0;
    }
    let (v, pad) = crate::band_planar_cut_off::volume_enclosure(&filleted);
    let closed = 40.0 - (1.0 - std::f64::consts::FRAC_PI_4) * d * d * 4.0 - held;
    assert!(
        (v - closed).abs() <= pad + crate::common::differential::VOLUME_CLAIM,
        "the reordered fillet is the rule's `S − R − H`: {v} ± {pad} vs {closed}"
    );
}

/// **The ring recourse's reorder leg, walked to a build.** A bore of
/// radius `a = 0.02` along the unit cube's `(1, 1)` edge pokes `0.01`
/// across the trimline into the kept material: it crosses the band and
/// refuses `RingClearance` at the cap, carrying `FILLET3_RING_RECOURSE`,
/// under both verbs. Followed (the edge blended on the cube, the bore
/// subtracted after) the reorder builds tier-3 under both verbs, the
/// fillet's band and the bore being parallel cylinders, at the rule's
/// `S − R − H`: the chamfer less the disc's segment beyond the chord,
/// the fillet less the lens the disc shares with the arc's circle.
#[test]
fn the_ring_recourses_reorder_leg_builds_on_a_parallel_bore() {
    use crate::band_planar_cut_off::{D, Verb, edge, volume_enclosure};
    use crate::common::cavity::{cut, rod};
    use core::f64::consts::FRAC_1_SQRT_2;
    let crease = |body: &Body<f64>| [edge(body, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0])];
    let (a, poke) = (0.02, 0.01);
    for verb in [Verb::Chamfer, Verb::Fillet] {
        let (centre, kept) = match verb {
            // From the chord's midpoint `a − poke` towards the old vertex;
            // the segment of the disc beyond `poke` from its centre.
            Verb::Chamfer => (
                1.0 - D / 2.0 + (a - poke) * FRAC_1_SQRT_2,
                a * a * (poke / a).acos() - poke * (a * a - poke * poke).sqrt(),
            ),
            // From the arc's centre `1 − D`, `D + a − poke` along the ray;
            // the lens the disc shares with the arc's circle.
            Verb::Fillet => {
                let (d, r, big) = (D + a - poke, a, D);
                let lens = r * r * ((d * d + r * r - big * big) / (2.0 * d * r)).acos()
                    + big * big * ((d * d + big * big - r * r) / (2.0 * d * big)).acos()
                    - 0.5 * ((-d + r + big) * (d + r - big) * (d - r + big) * (d + r + big)).sqrt();
                (1.0 - D + d * FRAC_1_SQRT_2, lens)
            }
        };
        let bore = rod(Point2::new(centre, centre), a, -0.5, 1.5);
        let bored = cut("bore", &cube(1.0, tol()), &bore);
        let err = verb
            .run(&bored, &crease(&bored))
            .err()
            .unwrap_or_else(|| panic!("{verb:?}: a bore crossing the trimline refuses"));
        assert!(
            matches!(err, BlendError::RingClearance { bounded: false, .. }),
            "{verb:?}: the bore's ring crosses the cap's sliver, got {err:?}"
        );
        carries(&err, FILLET3_RING_RECOURSE, "a bore crossing the trimline");
        let plain = cube(1.0, tol());
        let blended = verb
            .run(&plain, &crease(&plain))
            .expect("the cube's edge blends")
            .body;
        let out = topo::subtract(
            &sweep::test_support::at_rest(&blended, tol()),
            &sweep::test_support::at_rest(&bore, tol()),
            tol(),
        )
        .unwrap_or_else(|e| panic!("{verb:?}: the reordered request builds, got {e:?}"))
        .body()
        .expect("the bore leaves material")
        .body
        .clone()
        .into_body();
        validate_geometric(&out, tol())
            .unwrap_or_else(|e| panic!("{verb:?}: the reorder is tier-3 valid, got {e:?}"));
        let (v, pad) = volume_enclosure(&out);
        let closed = 1.0 - verb.section() - kept;
        assert!(
            (v - closed).abs() <= pad + 1e-12,
            "{verb:?}: the reorder is `S − R − H`: {v} ± {pad} vs {closed}"
        );
    }
}

/// **A blind hole entering from a support face, wholly inside the
/// band's removed material, goes with it** (the rule's `S − R`): its
/// ring lies inside the strip the band takes off the support, so the
/// clearance screen stands down and the strip meter reads it inside,
/// and its walls and floor lie inside the band's prism
/// (`band_strip_mouth_cups`). No recourse is owed: the hole drilled
/// after the blend would lie in air, and the blend's body is that one,
/// `ΔV = −(2A − π·0.005²·0.03)` over the box's edge of length `2`.
#[test]
fn a_blind_hole_from_the_support_face_inside_the_region_goes_with_the_band() {
    use crate::band_planar_cut_off::{Verb, edge, the_box};
    use crate::band_strip_mouth_cups::post_faces;
    use crate::common::cavity::{cut, rod};
    let (a, h) = (0.005, 0.03);
    let body = cut(
        "blind hole",
        &the_box(),
        &rod(Point2::new(1.0, 0.015), a, 1.0 - h, 1.5),
    );
    let e = edge(&body, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    let axis = (Point3::new(1.0, 0.015, 1.0), Vec3::new(0.0, 0.0, -1.0));
    let cups = post_faces(&body, axis, a, (0.0, h));
    assert_eq!(cups.len(), 3, "the hole's two half-walls and floor");
    for verb in [Verb::Chamfer, Verb::Fillet] {
        let dv = -(2.0 * verb.section() - core::f64::consts::PI * a * a * h);
        crate::band_one_cycle_members::assert_taken(
            verb,
            &body,
            &[e],
            crate::band_planar_cut_off::D,
            (&cups, 1, 0),
            (dv, 1.0),
            "a blind hole from the support face",
        );
    }
}

/// **`FOOT_INSIDE_A_FACE_RECOURSE` names a request that builds at each
/// site it is read at.** The inset boss's root edge alone, a pair edge
/// of a corner whose edges round both ways, puts its foot inside the odd
/// edge's face at any size: adding every edge at the vertex where it
/// refused, step by step, builds the corner's mixed outline. On the leaning corner, where that would be
/// oblique, the pair edge alone refuses the same and the odd edge alone
/// builds. And a wedge's edge whose feet stand just past its end face's
/// rim builds at a smaller size.
#[test]
fn the_foot_inside_a_face_recourse_names_a_request_that_builds() {
    let foot_inside = |err: &BlendError, what: &str| {
        let BlendError::UnbuiltEnd(UnbuiltEnd::FootInsideAFace { vertex }) = *err else {
            panic!("{what}: a foot inside a face, got {err:?}");
        };
        carries(err, sweep::blend::FOOT_INSIDE_A_FACE_RECOURSE, what);
        vertex
    };
    let inset = crate::band_mixed_vertex::plate_boss(1.0);
    let root = crate::band_planar_cut_off::edge(&inset, [1.0, 0.5, 0.5], [1.5, 0.5, 0.5]);
    for size in [0.1, 0.02] {
        // Followed: each refusal's vertex, its every edge added, moves the
        // refusal on along the outline or builds.
        let mut request = vec![root];
        let mut steps = 0;
        loop {
            let got = fillet_edges(
                &sweep::test_support::at_rest(&inset, tol()),
                &request,
                size,
                tol(),
            )
            .map_err(|r| r.error);
            let Err(err) = got else { break };
            let vertex = foot_inside(&err, "the inset boss's root edge, followed");
            let before = request.len();
            for e in inset.edges_of_vertex(vertex).expect("the vertex's edges") {
                if !request.contains(&e) {
                    request.push(e);
                }
            }
            assert!(request.len() > before, "each step adds an edge, at {size}");
            steps += 1;
            assert!(
                steps <= 6,
                "the request builds within the corner's outline, at {size}"
            );
        }
        builds(
            &inset,
            &request,
            size,
            "every edge at each vertex where the band ended",
        );
    }

    let leaning = crate::band_mixed_corner::leaning();
    let [odd, up] = crate::band_mixed_corner::leaning_odd_and_one(&leaning);
    let err = refusal(
        &leaning,
        &[up],
        0.1,
        "the leaning corner's pair edge alone",
        false,
    );
    foot_inside(&err, "the leaning corner's pair edge alone");
    builds(
        &leaning,
        &[odd],
        0.1,
        "the edge rounding unlike the other two alone",
    );

    let wedge = prism(
        vec![v(0.0, 0.0, 0.0), v(2.0, 0.0, 0.0), v(1.9, 0.05, 0.0)],
        1.0,
        tol(),
    );
    let edge = crate::band_planar_cut_off::edge(&wedge, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    let err = refusal(&wedge, &[edge], 0.2, "the wedge's edge", false);
    foot_inside(&err, "the wedge's edge");
    builds(&wedge, &[edge], 0.02, "the wedge's edge at a smaller size");
}
