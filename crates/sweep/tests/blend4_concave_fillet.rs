//! **BLEND-4 — the convexity-parametric fillet corner** (the concave
//! rolling ball, issue 644).
//!
//! The measurement rows came first, committed before anything moved:
//! the plan's precondition was that `corner_ball`'s unexercised
//! concave arm be verified — measured, not assumed — before anything
//! built on it, and that the convex-hardcoded consumers (the feet's
//! sign, the stored chart) be pinned as found. The arm measured
//! correct; the consumers measured convex-hardcoded; the carve rows
//! below are the widening built on that record.
//!
//! The fixture is `common::cavity`'s vented cavity — the cube's
//! mirror: a block whose rectangular cavity has twelve concave edges
//! meeting at eight all-concave trihedra, vented by a round chimney so
//! the body stays one shell. The concave-chamfer suite and both review
//! probe suites carve THE SAME body, from that one home.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cavity::{cavity_edges, vented_cavity};
use crate::common::oracles::rounded_box_volume;
use geom::Surface;
use geom_brep::OutwardNormal;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::ExtrudeSide;
use sweep::blend::arms::corner_ball;
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, Convexity, FILLET3_MIXED_CORNER_RECOURSE, UnbuiltEnd};
use sweep::test_support::cube;
use sweep::{Extrusion, extrude};
use topo::readback::euler_counts;
use topo::{Body, EdgeKey, validate, validate_closed};

/// The fillet radius, meters.
const R: f64 = 0.25;

/// **MEASUREMENT 1 — the concave arm rests the ball in the void.**
///
/// A concave trihedron's outward normals point away from the material,
/// into the wedge of void the three walls enclose. The rolling ball at
/// rest there is at distance `r` from every wall ON THE VOID SIDE:
/// `(c − p_i)·n_i = +r`, where the convex rest has `−r`. The concave
/// arm (`signed = +radius`) is written and, until this unit, called by
/// nobody; this row is the verification the plan demands before any
/// consumer is built over it.
///
/// Orthonormal case, exact: walls through the origin with outward
/// normals `+x`, `+y`, `+z` (the mirror of the box corner whose convex
/// rest is pinned in the M5 blend rows) put the centre at `(r, r, r)` —
/// in the void — with the same independence `|det| = 1` the convex arm
/// reports, since the determinant never reads the side.
#[test]
fn the_concave_arm_rests_the_ball_in_the_void_at_depth_r() {
    let r = 0.15;
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    let ball = corner_ball(
        [Point3::new(0.0, 0.0, 0.0); 3],
        normals,
        geom_core::Size::fixture(r),
        Convexity::Concave,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    assert!(
        (ball.center - Point3::new(r, r, r)).norm() < 1e-15,
        "the concave rest is at (r, r, r), got {:?}",
        ball.center
    );
    assert!((ball.independence - 1.0).abs() < 1e-15);
    for n in normals {
        let depth = (ball.center - Point3::new(0.0, 0.0, 0.0)).dot(n);
        assert!(
            (depth - r).abs() < 1e-15,
            "distance r on the VOID side of every wall, got {depth}"
        );
    }
}

/// **MEASUREMENT 1b — the concave rest holds at an oblique trihedron.**
///
/// The Cramer solve is one expression for both sides, so the property
/// worth measuring is the defining tangency itself, off the orthonormal
/// special case: for independent but non-orthogonal walls the centre
/// still satisfies `(c − p_i)·n_i = +r` for all three, and the reported
/// independence is the same `|det|` the convex solve reports.
#[test]
fn the_concave_rest_holds_at_an_oblique_trihedron() {
    let r = 0.2;
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.6, 0.0, 0.8),
    ];
    let verts = [Point3::new(0.0, 0.0, 0.0); 3];
    let concave = corner_ball(
        verts,
        normals,
        geom_core::Size::fixture(r),
        Convexity::Concave,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    for (i, n) in normals.iter().enumerate() {
        let depth = (concave.center - verts[i]).dot(*n);
        assert!(
            (depth - r).abs() < 1e-15,
            "wall {i}: the ball rests at +r in the void, got {depth}"
        );
    }
    assert!((concave.independence - 0.8).abs() < 1e-15);
    let convex = corner_ball(
        verts,
        normals,
        geom_core::Size::fixture(r),
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    assert!(
        (convex.independence - concave.independence).abs() < 1e-15,
        "independence is side-blind"
    );
}

/// **MEASUREMENT 2 — the convex feet formula does not survive the
/// concave centre.** The surgery's corner plan derives each foot as
/// `centre + n·r`, which lands ON the support exactly when the centre
/// is at depth `r` INSIDE it (`(c − p)·n = −r`). Under the concave
/// rest the same expression lands `2r` off the wall — on the far side
/// of the void — while `centre − n·r` is the tangency point. This is
/// the measured statement of issue 644's one-change shape: the ball's
/// side and the feet's sign are the same decision, and deriving one
/// without the other builds a corner less coherent than either side
/// alone.
#[test]
fn the_convex_feet_formula_is_two_r_off_the_wall_under_the_concave_rest() {
    let r = 0.15;
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    let ball = corner_ball(
        [Point3::new(0.0, 0.0, 0.0); 3],
        normals,
        geom_core::Size::fixture(r),
        Convexity::Concave,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    for n in normals {
        let convex_formula = ball.center + n * r;
        let off = (convex_formula - Point3::new(0.0, 0.0, 0.0)).dot(n);
        assert!(
            (off - 2.0 * r).abs() < 1e-15,
            "the convex-signed foot floats 2r into the void, got {off}"
        );
        let concave_foot = ball.center - n * r;
        let on = (concave_foot - Point3::new(0.0, 0.0, 0.0)).dot(n);
        assert!(
            on.abs() < 1e-15,
            "the mirrored sign is the tangency point, got {on}"
        );
    }
}

/// **MEASUREMENT 3, closed — the stored chart follows the side.** The
/// surface `corner_ball` carries is `corner_chart` over its own side's
/// feet (`+n_i` convex, `−n_i` concave), so its seam and quarter-turn
/// pass through that side's first two feet and its pole is the third
/// foot up to sign — the pole alone cannot tell the sides apart, the
/// equator does. A chart that read the other side's feet would put
/// both off by a half-turn.
#[test]
fn the_stored_chart_equator_runs_through_each_sides_own_feet() {
    let r = 0.15;
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    for (convex, sign) in [(Convexity::Convex, 1.0), (Convexity::Concave, -1.0)] {
        let ball = corner_ball(
            [Point3::new(0.0, 0.0, 0.0); 3],
            normals,
            geom_core::Size::fixture(r),
            convex,
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
        )
        .expect("the sphere's frame mints");
        let frame = ball.frame;
        let (axis, u_ref) = (frame.axis(), frame.u_ref());
        let feet = normals.map(|n| n * sign);
        assert!(
            (u_ref - feet[0]).norm() < 1e-15,
            "the seam is this side's first foot (convex {convex}, u_ref {u_ref:?})"
        );
        assert!(
            (axis.cross(u_ref) - feet[1]).norm() < 1e-15,
            "the quarter-turn is this side's second foot (convex {convex}, axis {axis:?})"
        );
        assert!(
            axis.cross(feet[2]).norm() < 1e-15,
            "the pole is the third foot up to sign (convex {convex}, axis {axis:?})"
        );
    }
}

/// **The volume THIS FIXTURE's filleted void encloses at radius
/// [`R`]** — deliberately argument-free, because every other number
/// in it (block `4³`, cavity side `2`, the vent's radius and reach)
/// is the fixture's own; a half-parametric form with the block
/// hardcoded would read as more general than it is. A concave fillet
/// on every edge and corner of the cavity leaves exactly the void the
/// ball can sweep: the Minkowski sum of the shrunk box (side
/// `2 − 2R`) with the ball, whose Steiner decomposition is exact —
/// `L³ + 6L²R + 3πLR² + (4/3)πR³`. The material volume is the block,
/// less that rounded void, less the vent's cylinder above the cavity
/// ceiling.
///
/// The Steiner form itself is [`rounded_box_volume`], where its
/// derivation lives; what stays here is the fixture's own arithmetic.
fn filleted_cavity_volume() -> f64 {
    let block = 4.0_f64.powi(3);
    let vent = core::f64::consts::PI * 0.5 * 0.5 * (4.0 - 3.0);
    let rounded_void = rounded_box_volume(2.0 - 2.0 * R, R);
    block - rounded_void - vent
}

/// **THE FILLETED CAVITY** — all twelve concave edges at one radius:
/// twelve quarter-cylinder cove bands, eight concave sphere-octant
/// corners, tiers 1–3, the census, the Euler relation, the certified
/// volume against the Steiner closed form, and a watertight mesh.
///
/// This row is NOT a chart pin, and saying so is the point (an
/// earlier draft claimed the volume would redden on a convex-aimed
/// concave chart; execution shows it stays green — with axis-aligned
/// walls the patch is an iso-parameter rectangle wherever the chart
/// aims, so the downstream machinery is chart-placement-tolerant).
/// The chart fold's guards are the plan-level mirror pin
/// (`blend::open::planar::tests::a_corner_plan_takes_its_links_convexity`)
/// and the carved-body seam/quarter-turn pin
/// (`review_blend4_r2_probes::r2_the_octant_charts_seam_and_quarter_turn_are_feet_on_both_sides`).
#[test]
fn the_filleted_cavity() {
    let body = vented_cavity();
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &cavity_edges(&body),
        R,
        Tol::witness(),
    )
    .expect("the cavity's twelve concave edges fillet");
    let out_body = topo::test_support::finished("out_body", out.body, Tol::witness());

    assert_eq!(validate(&out_body), Ok(()), "tier 1");
    assert_eq!(validate_closed(&out_body), Ok(()), "tier 2");
    assert_eq!(
        topo::validate_geometric(&out_body, Tol::witness()),
        Ok(()),
        "tier 3"
    );

    assert_eq!(out.blend_faces.len(), 12, "one cove band per concave edge");
    assert_eq!(out.corner_faces.len(), 8, "one octant per concave corner");
    assert_eq!(out.band_faces.len(), 0, "no chain of this request closes");
    for fk in &out.corner_faces {
        let f = out_body.get_face(*fk).expect("a minted corner face");
        assert!(
            matches!(out_body.face_surface(*fk), Ok(Surface::Sphere { .. })),
            "a fillet corner patch is a sphere octant"
        );
        assert!(
            f.sense == geom_brep::FaceSense::AGAINST,
            "a concave octant's material lies outside its ball, so the chart \
             normal (outward radial) is folded"
        );
    }

    let counts = euler_counts(&out_body);
    assert_eq!(
        (counts.v, counts.e, counts.f),
        (36, 66, 34),
        "census — the same carve topology as the chamfered cavity"
    );
    assert_eq!(counts.r, 2, "the vent mouth's two ringed faces");
    assert_eq!(
        (counts.s, counts.h()),
        (1, Ok(0)),
        "Euler–Poincaré, corrected for the vent mouth's two ringed faces"
    );

    let want = filleted_cavity_volume();
    let props = topo::mass_properties(
        &out_body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("closed-form props");
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12 * want,
        "volume {} vs closed form {want}",
        props.enclosure.volume
    );

    let mesh = mesh::tessellate(&out_body, 5e-3, Tol::witness()).expect("tessellates");
    mesh::validate::check_mesh(&mesh).expect("watertight");
}

/// A minted blend face's outward normal at each of its own boundary
/// vertices — points that are ON the patch by construction (the
/// feet). The chart normal of both minted kinds is the outward
/// radial, so the outward normal is that radial folded through the
/// stored sense bit — read off stored data, never sampled from a
/// mesh.
fn outward_at_boundary(body: &Body<f64>, face: topo::FaceKey) -> Vec<(Point3<f64>, Vec3<f64>)> {
    let f = body.get_face(face).expect("a minted face");
    let radial = |q: Point3<f64>| match body.face_surface(face).expect("its surface") {
        Surface::Cylinder { frame, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let d = q - origin;
            (d - axis * d.dot(axis)).normalize()
        }
        Surface::Sphere { frame, .. } => {
            let center = frame.origin();
            (q - center).normalize()
        }
        other => panic!("a fillet carve mints cylinders and spheres, got {other:?}"),
    };
    let first = match body.get_loop(f.outer).expect("an outer loop").boundary {
        topo::LoopBoundary::Cycle { first } => first,
        ref other => panic!("a minted face's boundary is a cycle, got {other:?}"),
    };
    body.loop_cycle(first)
        .expect("the cycle walks")
        .into_iter()
        .map(|he| {
            let vk = body.get_half_edge(he).expect("a cycle half-edge").start;
            let q = *body
                .get_vertex(vk)
                .and_then(|x| body.get_point(x.point))
                .expect("a boundary vertex's point");
            (q, OutwardNormal::from_chart(radial(q), f.sense).vec())
        })
        .collect()
}

/// **THE ORIENTATION ROW: every minted fillet face faces the VOID it
/// fills — and the convex carve's face away from its material.** The
/// concave cavity's void is at the CENTRE, so a face minted outward
/// from the material has the cavity centre on its outward side; on
/// the filleted CUBE the material is at the centre and the same
/// reading must point away. One row, both material sides: a sense
/// convention that ignores the stored convexity verdict — or a feet
/// or ball fold that puts the surface on the wrong side — satisfies
/// at most one half.
#[test]
fn every_minted_fillet_face_faces_its_own_void() {
    let body = vented_cavity();
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, Tol::witness()),
        &cavity_edges(&body),
        R,
        Tol::witness(),
    )
    .expect("the cavity fillets");
    let centre = Point3::new(2.0, 2.0, 2.0);
    for face in out.blend_faces.iter().chain(out.corner_faces.iter()) {
        for (at, n) in outward_at_boundary(&out.body, *face) {
            let reach = (centre - at).dot(n);
            assert!(
                reach > 0.5 * R,
                "a concave fillet face {face:?} must face the void it fills: \
                 the cavity centre is {reach} m along its outward normal at {at:?}"
            );
        }
    }

    let cube_body = cube::<f64>(2.0, Tol::witness());
    let cube_edges: Vec<EdgeKey> = cube_body.edges().map(|(k, _)| k).collect();
    let cut = fillet_edges(
        &sweep::test_support::at_rest(&cube_body, Tol::witness()),
        &cube_edges,
        R,
        Tol::witness(),
    )
    .expect("a cube's twelve edges fillet");
    let cube_centre = Point3::new(1.0, 1.0, 1.0);
    for face in cut.blend_faces.iter().chain(cut.corner_faces.iter()) {
        for (at, n) in outward_at_boundary(&cut.body, *face) {
            let reach = (cube_centre - at).dot(n);
            assert!(
                reach < -0.5 * R,
                "a convex fillet face {face:?} must face away from its material: \
                 the cube centre is {reach} m along its outward normal at {at:?}"
            );
        }
    }
}

/// **The mixed corner's recourse is followable as written.** A fillet
/// refused at a MIXED corner, its odd edge requested with another of
/// its edges, ships a sentence naming the two requests there that
/// carve: one edge alone, and the two that round alike. This row takes
/// the refusal (the L-bracket's reflex edge with a convex rim edge of
/// its top corner), asserts the sentence, then EXECUTES both clauses at
/// the refused size: the reflex edge alone, and the corner's two rim
/// edges.
#[test]
fn the_mixed_corner_recourse_is_followable_as_written() {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 2.0),
        Point2::new(0.0, 2.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the L is a valid profile");
    let bracket = extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the bracket extrudes")
    .body;
    let between = |on: &dyn Fn(Point3<f64>) -> bool| -> EdgeKey {
        let found: Vec<EdgeKey> = bracket
            .edges()
            .map(|(k, _)| k)
            .filter(|&k| {
                let (start, end) = bracket.edge_vertices(k).expect("an edge's ends");
                let pt = |vk| {
                    *bracket
                        .get_point(bracket.get_vertex(vk).expect("a vertex").point)
                        .expect("a point")
                };
                on(pt(start)) && on(pt(end))
            })
            .collect();
        let [k] = found[..] else {
            panic!("one edge, got {}", found.len());
        };
        k
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    let reflex = between(&|q| near(q.x, 1.0) && near(q.y, 1.0));
    let rim_x = between(&|q| near(q.y, 1.0) && near(q.z, 1.0) && q.x > 1.0 - 1e-12);
    let rim_y = between(&|q| near(q.x, 1.0) && near(q.z, 1.0) && q.y > 1.0 - 1e-12);
    let run = |edges: &[EdgeKey]| {
        fillet_edges(
            &sweep::test_support::at_rest(&bracket, Tol::witness()),
            edges,
            0.1,
            Tol::witness(),
        )
    };
    let refused = run(&[reflex, rim_x]).expect_err("the odd edge with a rim edge refuses");
    let text = refused.error.render(geom_brep::recourse::Reading::Build);
    assert!(
        matches!(
            refused.error,
            BlendError::UnbuiltEnd(UnbuiltEnd::RunOut { odd: Some(_), .. })
        ),
        "the reflex edge's ends are mixed corners, got {text}"
    );
    assert!(
        text.contains(FILLET3_MIXED_CORNER_RECOURSE),
        "the refusal ships the mixed corner's recourse, got {text}"
    );
    run(&[reflex]).expect("one edge alone carves");
    run(&[rim_x, rim_y]).expect("the two edges that round alike carve");
}
