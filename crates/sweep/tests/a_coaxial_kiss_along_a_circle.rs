//! **Two coaxial operands kissing along a circle answer every op**
//! (`crates/topo/README.md` C7 and tier 3, read per piece): the pair's
//! section reading certifies the circle its carriers touch along
//! (`geom_brep::coaxial_tangent`), the glue door glues the pair tangent
//! along it, and each op leaves on the circle what the result's material
//! in the four sectors of its normal plane gives.
//!
//! The poses, each about the world `z` axis, at rest and turned, in every
//! op and both orders:
//!
//! - **touch-only** (void crescents): a unit ball in a unit bore through
//!   the block `[−2, 2]³`; a ball `r = 2` about `(0, 0, 1.5)` resting on
//!   the torus `R = 2, r = 0.5`; that torus at `z = 0.5` on the plate
//!   `[−3, 3]² × [−1, 0]`. The union is the two solids carrying the
//!   touch's records, each difference returns its operand, the common
//!   part is empty;
//! - **nested** (material crescents): the unit ball inside the unit rod
//!   `z ∈ [−2, 2]`; the torus at `z = −0.5` sunk in the slab
//!   `[−3, 3]² × [−2, 0]`. The union is the outer operand, the common part
//!   the inner, the inner less the outer empty, and the outer less the
//!   inner owes two coincident cusp edges along the circle, which no arm
//!   builds: its finish refuses them missing;
//! - **a face ending on the circle**: the unit rod `z ∈ [−2, 0]` with the
//!   unit ball centred on its end. The union is the capped tube, the rod
//!   less the ball the hollow with its knife rim, the others hemispheres.
//!
//! A cone against a ball and two tori kiss in the same three ways
//! ([`cone_and_ring_poses`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, Body, BooleanResult, BooleanResultKind, ContactKind, ValidationError};

use crate::common::differential::every_op_both_orders;
use crate::common::touch_union::only_the_census_frontier;

fn tol() -> Tol {
    Tol::witness()
}

/// The turn the turned rows apply to both operands: about an axis along
/// no frame direction, so neither the circle's axis nor any carrier stays
/// axis-aligned.
fn turn() -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7)
}

fn moved(body: Body<f64>, m: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(&body, &geom_core::test_support::rigid(m, tol())).expect("rigid")
}

/// `lp`, sketched on the `xy` plane, revolved a full turn about `y`, then
/// stood up so that axis is `z`, and raised to `z`.
fn revolved(lp: ProfileLoop<f64>, z: f64) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the fixture's profile validates");
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = revolve(&vp, axis, Revolution::Full, tol())
        .expect("the fixture revolves")
        .body
        .into_body();
    let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), FRAC_PI_2);
    moved(
        moved(body, &up),
        &Affine3::translation(Vec3::new(0.0, 0.0, z)),
    )
}

/// A ball of radius `r` about `(0, 0, z)`, its poles on `z`.
fn ball(r: f64, z: f64) -> Body<f64> {
    revolved(
        bulge_loop(vec![
            (Point2::new(0.0, -r), 1.0),
            (Point2::new(0.0, r), 0.0),
        ]),
        z,
    )
}

/// The torus of major radius `big` and minor `r` about `z`, its centre at
/// height `z`.
fn torus(big: f64, r: f64, z: f64) -> Body<f64> {
    revolved(
        bulge_loop(vec![
            (Point2::new(big - r, 0.0), 1.0),
            (Point2::new(big + r, 0.0), 1.0),
        ]),
        z,
    )
}

/// `loops` on the plane `z = z0`, extruded to `z1`.
fn extruded(loops: Vec<ProfileLoop<f64>>, z0: f64, z1: f64) -> Body<f64> {
    let p = Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, z0)), loops)
        .validate(tol())
        .expect("the fixture's profile validates");
    extrude(&p, Extrusion::straight(z1 - z0, ExtrudeSide::Along), tol())
        .expect("the fixture extrudes")
        .body
        .into_body()
}

/// The square `[−h, h]²`.
fn square(h: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-h, -h), 0.0),
        (Point2::new(h, -h), 0.0),
        (Point2::new(h, h), 0.0),
        (Point2::new(-h, h), 0.0),
    ])
}

/// The rectangle `[x0, x1] × [y0, y1]`.
fn rectangle((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(x0, y0), 0.0),
        (Point2::new(x1, y0), 0.0),
        (Point2::new(x1, y1), 0.0),
        (Point2::new(x0, y1), 0.0),
    ])
}

/// The circle of radius `r` about the origin.
fn circle(r: f64) -> ProfileLoop<f64> {
    profile::circle(Point2::new(0.0, 0.0), r, tol())
        .expect("the fixture's circle")
        .into()
}

/// What each op of a pose owes along its circle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kiss {
    /// Void crescents: the materials lie on opposite sides. The union
    /// carries one face–face record per face pair the circle runs
    /// through: this many.
    Touch(usize),
    /// Material crescents: `A` lies inside `B`.
    Nested,
    /// The circle is an end of `B`'s wall and runs through `A`'s face.
    Ends,
}

/// One pose: `A`, `B`, their volumes and their common part's, and what
/// the circle owes.
struct Pose {
    name: &'static str,
    a: Body<f64>,
    b: Body<f64>,
    volumes: (f64, f64, f64),
    kiss: Kiss,
}

fn poses() -> Vec<Pose> {
    let ball_1 = 4.0 * PI / 3.0;
    // `2π²·R·r²` of the torus `R = 2, r = 0.5`.
    let torus_v = PI * PI;
    vec![
        Pose {
            name: "a ball in an equal bore",
            a: ball(1.0, 0.0),
            b: extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0),
            volumes: (ball_1, 64.0 - 4.0 * PI, 0.0),
            // The bore's wall is two faces, one per arc of its profile.
            kiss: Kiss::Touch(2),
        },
        Pose {
            name: "a ball inside an equal rod",
            a: ball(1.0, 0.0),
            b: extruded(vec![circle(1.0)], -2.0, 2.0),
            volumes: (ball_1, 4.0 * PI, ball_1),
            kiss: Kiss::Nested,
        },
        Pose {
            name: "a rod with a ball centred on its end",
            a: ball(1.0, 0.0),
            b: extruded(vec![circle(1.0)], -2.0, 0.0),
            volumes: (ball_1, 2.0 * PI, ball_1 / 2.0),
            kiss: Kiss::Ends,
        },
        Pose {
            name: "a ball resting on a torus",
            a: ball(2.0, 1.5),
            b: torus(2.0, 0.5, 0.0),
            volumes: (32.0 * PI / 3.0, torus_v, 0.0),
            kiss: Kiss::Touch(1),
        },
        Pose {
            name: "a torus on a plate",
            a: torus(2.0, 0.5, 0.5),
            b: extruded(vec![square(3.0)], -1.0, 0.0),
            volumes: (torus_v, 36.0, 0.0),
            kiss: Kiss::Touch(1),
        },
        Pose {
            name: "a torus sunk in a slab",
            a: torus(2.0, 0.5, -0.5),
            b: extruded(vec![square(3.0)], -2.0, 0.0),
            volumes: (torus_v, 72.0, torus_v),
            kiss: Kiss::Nested,
        },
    ]
}

/// The solid turned from the straight-sided `(radius, height)` outline.
fn turned_outline(points: &[(f64, f64)]) -> Body<f64> {
    let corners = points.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    revolved(bulge_loop(corners.collect()), 0.0)
}

/// `(4/3)πr³`.
fn ball_volume(r: f64) -> f64 {
    4.0 * PI * r.powi(3) / 3.0
}

/// `2π²·R·r²`.
fn ring_volume(big: f64, r: f64) -> f64 {
    2.0 * PI * PI * big * r * r
}

/// A frustum's volume, of end radii `r0` and `r1` and height `h`.
fn frustum_volume(r0: f64, r1: f64, h: f64) -> f64 {
    PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
}

/// A cone of half angle 30° with its apex at the origin and the ball
/// `r = 0.5` about `(0, 0, 1)` touch along the circle at `z = 0.75`; two
/// rings touch where their tubes' circles do.
fn cone_and_ring_poses() -> Vec<Pose> {
    let slope = (PI / 6.0).tan();
    vec![
        Pose {
            name: "a ball in a countersink",
            a: ball(0.5, 1.0),
            b: turned_outline(&[
                (0.0, -1.0),
                (2.0, -1.0),
                (2.0, 1.4),
                (1.4 * slope, 1.4),
                (0.0, 0.0),
            ]),
            volumes: (
                ball_volume(0.5),
                4.0 * PI * 2.4 - frustum_volume(0.0, 1.4 * slope, 1.4),
                0.0,
            ),
            kiss: Kiss::Touch(1),
        },
        Pose {
            name: "a ball inside a cone",
            a: ball(0.5, 1.0),
            b: turned_outline(&[(0.0, 0.0), (2.0 * slope, 2.0), (0.0, 2.0)]),
            volumes: (
                ball_volume(0.5),
                frustum_volume(0.0, 2.0 * slope, 2.0),
                ball_volume(0.5),
            ),
            kiss: Kiss::Nested,
        },
        Pose {
            name: "a cone with a ball set in its end",
            a: ball(0.5, 1.0),
            b: turned_outline(&[(0.0, 0.0), (0.75 * slope, 0.75), (0.0, 0.75)]),
            // The common part is the ball's cap of height 0.25.
            volumes: (
                ball_volume(0.5),
                frustum_volume(0.0, 0.75 * slope, 0.75),
                PI * 0.0625 * (1.5 - 0.25) / 3.0,
            ),
            kiss: Kiss::Ends,
        },
        Pose {
            name: "a ring resting on a ring",
            a: torus(2.0, 0.5, 0.0),
            b: torus(2.3, 0.5, 0.91_f64.sqrt()),
            volumes: (ring_volume(2.0, 0.5), ring_volume(2.3, 0.5), 0.0),
            kiss: Kiss::Touch(1),
        },
        Pose {
            name: "a ring inside a ring",
            a: torus(2.0, 0.1, 0.4),
            b: torus(2.0, 0.5, 0.0),
            volumes: (
                ring_volume(2.0, 0.1),
                ring_volume(2.0, 0.5),
                ring_volume(2.0, 0.1),
            ),
            kiss: Kiss::Nested,
        },
        Pose {
            name: "a ball resting on a ring of its own radius",
            a: ball(0.5, 0.6),
            b: torus(0.8, 0.5, 0.0),
            volumes: (ball_volume(0.5), ring_volume(0.8, 0.5), 0.0),
            kiss: Kiss::Touch(1),
        },
    ]
}

/// **Two turned walls that run on smoothly from one ring to another join
/// along their rim**: a neck hollowed by the ring `R = 1.5, r = 0.5` and a
/// crown rounded by the ring `R = 0.6, r = 0.4`, cut at `z = 0`, where the
/// two tubes touch and both walls stand upright. The rim is a junction and
/// the whole of where the two carriers meet, so every op answers at its
/// closed form with no record, at rest and turned.
#[test]
fn a_neck_and_a_crown_join_along_the_circle_their_rings_touch_on() {
    let quarter = (PI / 8.0).tan();
    let neck = || {
        revolved(
            bulge_loop(vec![
                (Point2::new(0.0, -0.5), 0.0),
                (Point2::new(1.5, -0.5), -quarter),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(0.0, 0.0), 0.0),
            ]),
            0.0,
        )
    };
    let crown = || {
        revolved(
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.0, 0.0), quarter),
                (Point2::new(0.6, 0.4), 0.0),
                (Point2::new(0.0, 0.4), 0.0),
            ]),
            0.0,
        )
    };
    // `π∫(R ∓ √(r² − y²))² dy` over the height `r`.
    let volume = |big: f64, r: f64, side: f64| {
        PI * (big * big * r + side * PI * big * r * r / 2.0 + 2.0 * r.powi(3) / 3.0)
    };
    for turned in [false, true] {
        let a = at_rest("the neck", neck(), turned);
        let b = at_rest("the crown", crown(), turned);
        let volumes = (volume(1.5, 0.5, -1.0), volume(0.6, 0.4, 1.0), 0.0);
        for (op, got, want) in every_op_both_orders(&a, &b, volumes, tol()) {
            let label = format!("turned {turned}, {op}");
            if let Ok(BooleanResult::Body(r)) = &got {
                assert!(r.contacts().is_empty(), "{label}: no record");
            }
            answers_apart(&label, got, want);
        }
    }
}

/// **A countersink that starts above the ball's circle refuses typed**:
/// a ball clear of a bore that opens into a countersink above the circle
/// the two carriers touch along, so no face of the block holds the circle
/// and the two are apart. The countersink's rims stand within the
/// carriers' parting radius of the circle, so the glue door glues no
/// circle there, and the crossing layer refuses the pair. Every op, both
/// orders, at rest and turned.
#[test]
fn a_countersink_that_starts_above_the_balls_circle_refuses_typed() {
    let slope = (PI / 6.0).tan();
    let (low, bore, top) = (1.25, 0.6, 1.8);
    for turned in [false, true] {
        let a = at_rest("the ball", ball(0.5, 1.0), turned);
        let block = turned_outline(&[
            (bore, -1.0),
            (3.0, -1.0),
            (3.0, top),
            (top * slope, top),
            (low * slope, low),
            (bore, low),
        ]);
        let b = at_rest("the block", block, turned);
        for (op, got, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
            assert!(
                matches!(
                    got,
                    Err(topo::BooleanError::CurvedPierceEscalated { .. }
                        | topo::BooleanError::CurvedPierceUnsupported { .. })
                ),
                "turned {turned}, {op}: refuses typed, got {got:?}"
            );
        }
    }
}

/// The kind of result `op` owes where it builds a body other than a
/// touch's union.
fn kind_of(kiss: Kiss, op: &str) -> BooleanResultKind {
    use BooleanResultKind::{OperandA, OperandB, Seamed};
    match (kiss, op) {
        (Kiss::Ends, _) => Seamed,
        // Each difference returns its operand.
        (Kiss::Touch(_), _) => OperandA,
        // The outer operand, B, for the union; the inner, A, for the
        // common part.
        (Kiss::Nested, "A ∪ B" | "B ∩ A") => OperandB,
        (Kiss::Nested, _) => OperandA,
    }
}

fn at_rest(what: &str, body: Body<f64>, turned: bool) -> AtRestBody<f64> {
    let body = if turned { moved(body, &turn()) } else { body };
    finished(what, body, tol())
}

/// **Every coaxial kiss answers every op at its closed form, in both
/// orders, at rest and turned.** Each body is tier 3 valid and 3′ valid
/// on its own records. A touch's union is the two solids carrying one
/// face–face record per face pair the circle runs through, each bounded
/// by the edge–face or edge–edge records where a chart seam crosses the
/// circle; nothing else carries a record. A nested pair's outer less
/// inner refuses `CuspEdgesMissing` where its finish confirms the
/// walls' record: its crescents are material, so the circle owes two
/// coincident cusp edges, which no arm builds. A rod with the ball on its end leaves
/// a seam or a knife rim on its end circle and no record.
#[test]
fn a_coaxial_kiss_along_a_circle_answers_every_op_in_both_orders() {
    answer_every_op(poses);
}

/// **A cone and a ball, and two tori, kiss as the other pairs do**: the
/// same claims over [`cone_and_ring_poses`]. Each carrier lies on one side
/// of the other: a ball touching one nappe clears the other, its centre
/// being as far from both and on the near one's side of the apex.
#[test]
fn a_cone_and_a_ball_or_two_rings_kiss_and_answer_every_op_in_both_orders() {
    answer_every_op(cone_and_ring_poses);
}

/// The claims of
/// [`a_coaxial_kiss_along_a_circle_answers_every_op_in_both_orders`] over
/// `poses`.
fn answer_every_op(poses: fn() -> Vec<Pose>) {
    for turned in [false, true] {
        for pose in poses() {
            let label = format!("{}{}", pose.name, if turned { ", turned" } else { "" });
            let a = at_rest("A", pose.a, turned);
            let b = at_rest("B", pose.b, turned);
            for (op, got, want) in every_op_both_orders(&a, &b, pose.volumes, tol()) {
                let label = format!("{label}, {op}");
                let crescent = pose.kiss == Kiss::Nested && op == "B ∖ A";
                if crescent {
                    assert!(
                        matches!(
                            &got,
                            Err(topo::BooleanError::ResultInvalid { findings })
                                if !findings.as_slice().is_empty()
                                    && findings.as_slice().iter().all(|f| matches!(
                                        f,
                                        ValidationError::CuspEdgesMissing { .. }
                                    ))
                        ),
                        "{label}: the material crescent refuses its missing cusp edges, got {:?}",
                        got.map(|_| ())
                    );
                    continue;
                }
                if want == 0.0 {
                    assert!(
                        matches!(got, Ok(BooleanResult::Empty)),
                        "{label}: empty, got {got:?}"
                    );
                    continue;
                }
                let r = match got {
                    Ok(BooleanResult::Body(r)) => r,
                    other => panic!("{label}: a body, got {other:?}"),
                };
                let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
                assert!(
                    (v - want).abs() < 1e-9 * want,
                    "{label}: volume {v}, want {want}"
                );
                assert_eq!(
                    topo::validate_geometric(&r.body, tol()),
                    Ok(()),
                    "{label}: tier 3"
                );
                let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
                assert!(
                    verdict
                        .as_ref()
                        .err()
                        .is_none_or(|errs| only_the_census_frontier(&r.body, errs)),
                    "{label}: 3′ on its records: {verdict:?}"
                );
                let touch = match pose.kiss {
                    Kiss::Touch(faces) if op.contains('∪') => Some(faces),
                    _ => None,
                };
                let Some(touch) = touch else {
                    assert!(
                        r.contacts().is_empty(),
                        "{label}: no record, got {:?}",
                        r.contacts()
                    );
                    assert_eq!(r.kind, kind_of(pose.kiss, op), "{label}");
                    continue;
                };
                assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
                assert_eq!(r.body.solids().count(), 2, "{label}: two solids");
                let solid_of_face = |f| r.body.solid_of_face(f);
                let solid_of_edge = |e| {
                    let edge = r.body.get_edge(e).expect("a recorded edge is live");
                    r.body
                        .face_of_half_edge(edge.he_plus)
                        .and_then(solid_of_face)
                };
                let mut faces = 0;
                for kind in r.contacts().kinds() {
                    let (x, y) = match kind {
                        ContactKind::FaceFace(x, y) => {
                            faces += 1;
                            (solid_of_face(x), solid_of_face(y))
                        }
                        ContactKind::EdgeFace(x, y) => (solid_of_edge(x), solid_of_face(y)),
                        ContactKind::EdgeEdge(x, y) => (solid_of_edge(x), solid_of_edge(y)),
                        other => panic!("{label}: an unexpected record {other:?}"),
                    };
                    assert_ne!(x, y, "{label}: a record across the two solids, {kind:?}");
                }
                assert_eq!(faces, touch, "{label}: the walls' face–face records");
            }
        }
    }
}

/// One op's label, its outcome and its closed-form volume.
type Run = (
    &'static str,
    Result<BooleanResult<f64>, topo::BooleanError>,
    f64,
);

/// The ball `r = 1` about the origin against the block `[−2, 2]² × [z0,
/// 2]` bored by `r = 1 + δ` about `z`, at rest or turned, every op in
/// both orders: the block's volume and the common part's are `0` and its
/// own.
fn ball_and_bore(z0: f64, delta: f64, turned: bool) -> Vec<Run> {
    let a = at_rest("the ball", ball(1.0, 0.0), turned);
    let b = at_rest(
        "the block",
        extruded(vec![square(2.0), circle(1.0 + delta)], z0, 2.0),
        turned,
    );
    let vb = (2.0 - z0) * (16.0 - PI * (1.0 + delta) * (1.0 + delta));
    every_op_both_orders(&a, &b, (4.0 * PI / 3.0, vb, 0.0), tol())
}

/// `got` is a tier 3 valid body at `want`, or `Empty` where `want` is
/// zero.
fn answers_apart(label: &str, got: Result<BooleanResult<f64>, topo::BooleanError>, want: f64) {
    match got {
        Ok(BooleanResult::Empty) if want == 0.0 => {}
        Ok(BooleanResult::Body(r)) => {
            let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
            assert!(
                (v - want).abs() < 1e-9 * want,
                "{label}: volume {v}, want {want}"
            );
            assert_eq!(
                topo::validate_geometric(&r.body, tol()),
                Ok(()),
                "{label}: tier 3"
            );
        }
        other => panic!("{label}: builds at {want}, got {other:?}"),
    }
}

/// **A bore rim beside the circle refuses within the band's strip**
/// (the strip `s²/2` below the zero band about a tangent circle, where
/// the carriers part to second order): the block's bore starts `s`
/// above the ball's equator, so its bottom rim runs beside the circle the
/// carriers touch along, at a gap `s²/2`, and no face holds the circle.
/// Inside the zero band (`s²/2` at `0.1` and `0.6` of it) the rim stands
/// within the glue door's strip, so the circle is not glued and every op
/// refuses at the crossing layer as on main: the ball first escalates
/// the rim's crossing count, the block first leaves its touch unsettled
/// (`CurvedPierceUnsupported`); in the
/// band's gap (3 of it) every op escalates; at 30 and 1000 the two are
/// apart, though the rim stands within the glue door's reach (one parting
/// radius, the ball's radius here) and the circle is not glued: the
/// circle is not on the bore's face, the two faces clear the pair, and
/// every op builds at its closed form.
#[test]
fn a_bore_rim_beside_the_circle_refuses_within_the_strip() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    for turned in [false, true] {
        for k in [0.1, 0.6, 3.0, 30.0, 1000.0] {
            let s = (2.0 * k * zero).sqrt();
            for (op, got, want) in ball_and_bore(s, 0.0, turned) {
                let label = format!("s²/2 = {k}·zero, turned {turned}, {op}");
                match k {
                    0.1 | 0.6 => assert!(
                        matches!(
                            (op.starts_with('A'), &got),
                            (true, Err(topo::BooleanError::CurvedPierceEscalated { .. }))
                                | (
                                    false,
                                    Err(topo::BooleanError::CurvedPierceUnsupported { .. })
                                )
                        ),
                        "{label}: the rim's touch refuses at the crossing layer, got {got:?}"
                    ),
                    3.0 => assert!(
                        matches!(got, Err(topo::BooleanError::Escalated(..))),
                        "{label}: escalates in the band's gap, got {got:?}"
                    ),
                    _ => answers_apart(&label, got, want),
                }
            }
        }
    }
}

/// **A bore a hair wider than the ball answers one kind in both
/// orders**: inside the zero band (`δ = 0.1` of it) it is the kiss, the
/// union carrying the touch's four records; in the band's gap (3) every
/// op refuses on the coaxial pose's wall reach, escalated; past it (30
/// and 1000) the two are apart and every op builds at its closed form.
#[test]
fn a_hair_off_the_circle_answers_one_kind_in_both_orders() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    for turned in [false, true] {
        for k in [0.1, 3.0, 30.0, 1000.0] {
            for (op, got, want) in ball_and_bore(-2.0, k * zero, turned) {
                let label = format!("δ = {k}·zero, turned {turned}, {op}");
                match (k, &got) {
                    (0.1, Ok(BooleanResult::Body(r))) if op.contains('∪') => {
                        assert_eq!(
                            r.contacts().kinds().count(),
                            4,
                            "{label}: the touch's records"
                        );
                    }
                    (3.0, _) => assert!(
                        matches!(
                            got.as_ref().err().and_then(topo::BooleanError::escalated),
                            Some((
                                topo::BooleanDecision::Coincidence(topo::Coincide::TangentLocus, _),
                                _
                            ))
                        ),
                        "{label}: escalates on the coaxial pose, got {got:?}"
                    ),
                    _ => answers_apart(&label, got, want),
                }
            }
        }
    }
}

/// **A ball a hair smaller than its cone, and a ring a hair thinner than
/// its neighbour, answer as the ball in the bore does**
/// ([`a_hair_off_the_circle_answers_one_kind_in_both_orders`]), the ball
/// on a ring with them: inside the zero band the kiss, with its walls'
/// record; in the band's gap every op refuses on the pair's pose; past it
/// every op builds at its closed form.
#[test]
fn a_hair_off_a_cone_or_a_ring_answers_one_kind_in_both_orders() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    type Thinner = fn(f64) -> (Body<f64>, f64);
    let thinner: [(&str, Thinner); 3] = [
        ("a ball in a countersink", |d| {
            (ball(0.5 - d, 1.0), ball_volume(0.5 - d))
        }),
        ("a ring resting on a ring", |d| {
            (torus(2.0, 0.5 - d, 0.0), ring_volume(2.0, 0.5 - d))
        }),
        ("a ball resting on a ring of its own radius", |d| {
            (ball(0.5 - d, 0.6), ball_volume(0.5 - d))
        }),
    ];
    for turned in [false, true] {
        for (name, thinner) in thinner {
            let still = || {
                cone_and_ring_poses()
                    .into_iter()
                    .find(|pose| pose.name == name)
                    .expect("the kiss is among the poses")
            };
            for k in [0.1, 3.0, 30.0, 1000.0] {
                let (a, va) = thinner(k * zero);
                let a = at_rest("A", a, turned);
                let b = at_rest("B", still().b, turned);
                let vb = still().volumes.1;
                for (op, got, want) in every_op_both_orders(&a, &b, (va, vb, 0.0), tol()) {
                    let label = format!("{name}, δ = {k}·zero, turned {turned}, {op}");
                    match (k, &got) {
                        (0.1, Ok(BooleanResult::Body(r))) if op.contains('∪') => {
                            let walls =
                                |kind: &ContactKind| matches!(kind, ContactKind::FaceFace(..));
                            assert_eq!(
                                r.contacts().kinds().filter(walls).count(),
                                1,
                                "{label}: the walls' record"
                            );
                        }
                        (3.0, _) => assert!(
                            matches!(
                                got.as_ref().err().and_then(topo::BooleanError::escalated),
                                Some((
                                    topo::BooleanDecision::Coincidence(
                                        topo::Coincide::TangentLocus,
                                        _
                                    ),
                                    _
                                ))
                            ),
                            "{label}: escalates on the coaxial pose, got {got:?}"
                        ),
                        _ => answers_apart(&label, got, want),
                    }
                }
            }
        }
    }
}

/// **Faces that stop short of where their carriers all but touch answer
/// at their closed forms**: each pair's carriers stand `k` of the zero
/// band off a touch along a circle, or a kiss with its axes `k` apart, so
/// no reading of the whole carriers decides it, and neither face comes to
/// that circle. The two solids are apart, and every op builds, both orders.
/// Turned off the axes, where the faces' boxes overlap and the glue door
/// reads each pair.
#[test]
fn faces_short_of_the_circle_answer_whatever_their_carriers_do() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    let lower_half = |big: f64, r: f64, z: f64| {
        let ends = vec![
            (Point2::new(big - r, z), 1.0),
            (Point2::new(big + r, z), 0.0),
        ];
        (revolved(bulge_loop(ends), 0.0), 0.5 * ring_volume(big, r))
    };
    let upper_half = |big: f64, r: f64, z: f64| {
        let ends = vec![
            (Point2::new(big + r, z), 1.0),
            (Point2::new(big - r, z), 0.0),
        ];
        (revolved(bulge_loop(ends), 0.0), 0.5 * ring_volume(big, r))
    };
    // The ball's part below `cut`.
    let ball_below = |r: f64, z: f64, cut: f64| {
        let wide = (r * r - (cut - z).powi(2)).sqrt();
        let bulge = (((cut - z).atan2(wide) + FRAC_PI_2) / 4.0).tan();
        let ends = vec![
            (Point2::new(0.0, z - r), bulge),
            (Point2::new(wide, cut), 0.0),
            (Point2::new(0.0, cut), 0.0),
        ];
        let deep = cut - (z - r);
        let volume = PI * deep * deep * (3.0 * r - deep) / 3.0;
        (revolved(bulge_loop(ends), 0.0), volume)
    };
    // The cone of half angle 30° with its apex at the origin, from `lo` to
    // `hi`: the ball about `(0, 0, 1)` of radius 0.5 touches it at 0.75.
    let slope = (PI / 6.0).tan();
    let frustum = |lo: f64, hi: f64| {
        let outline = [(0.0, lo), (lo * slope, lo), (hi * slope, hi), (0.0, hi)];
        (
            turned_outline(&outline),
            frustum_volume(lo * slope, hi * slope, hi - lo),
        )
    };
    let (out, up) = 0.8_f64.sin_cos();
    let off = [
        (3.0, 0.0),
        (-3.0, 0.0),
        (9.0, 0.0),
        (-9.0, 0.0),
        (0.0, 3.0),
        (0.0, 9.0),
    ];
    for (gap, aside) in off.map(|(gap, aside)| (gap * zero, aside * zero)) {
        let apart = 0.7 + gap;
        for (name, (a, va), (b, vb)) in [
            (
                "a ball's lower part under a frustum",
                ball_below(0.5 - gap, 1.0, 0.675),
                frustum(0.9, 1.4),
            ),
            (
                "half a ring under half a ring",
                lower_half(2.0, 0.4, 0.0),
                upper_half(2.0 + apart * up, 0.3, apart * out),
            ),
            (
                "half a ring under a ball",
                lower_half(1.5, 0.3, 0.0),
                (
                    ball(1.5 - gap, (3.24_f64 - 2.25).sqrt()),
                    ball_volume(1.5 - gap),
                ),
            ),
        ] {
            let a = moved(a, &Affine3::translation(Vec3::new(aside, 0.0, 0.0)));
            let a = at_rest("A", a, true);
            let b = at_rest("B", b, true);
            for (op, got, want) in every_op_both_orders(&a, &b, (va, vb, 0.0), tol()) {
                let label = format!("{name}, {gap:e} off and {aside:e} aside, {op}");
                answers_apart(&label, got, want);
            }
        }
    }
}

/// **A torus whose own parallel edge lies on the circle**: its profile's
/// vertices at the tube's top and bottom put an edge on the circle the
/// torus touches the plate along, or the slab it is sunk in. That edge is
/// a seam of the glued carrier lying on the circle: it would part the
/// torus's face along the circle itself, a parting the Boolean does not
/// build, so the glue door glues no circle there (`glue::decided_glue`)
/// and every op refuses as on main (`CurvedBooleanUnsupported`, the
/// torus).
#[test]
fn a_torus_edge_on_the_circle_refuses_its_parting_typed() {
    let edged = |z: f64| {
        revolved(
            bulge_loop(vec![
                (Point2::new(2.0, -0.5), 1.0),
                (Point2::new(2.0, 0.5), 1.0),
            ]),
            z,
        )
    };
    let torus_v = PI * PI;
    for turned in [false, true] {
        for (name, a, b, volumes, parted) in [
            (
                "on a plate",
                edged(0.5),
                extruded(vec![square(3.0)], -1.0, 0.0),
                (torus_v, 36.0, 0.0),
                ["A ∪ B", "B ∪ A"],
            ),
            (
                "sunk in a slab",
                edged(-0.5),
                extruded(vec![square(3.0)], -2.0, 0.0),
                (torus_v, 72.0, torus_v),
                ["B ∖ A", "B ∖ A"],
            ),
        ] {
            let a = at_rest("the torus", a, turned);
            let b = at_rest("the plate", b, turned);
            for (op, got, want) in every_op_both_orders(&a, &b, volumes, tol()) {
                let _ = (want, parted);
                assert!(
                    matches!(
                        got,
                        Err(topo::BooleanError::CurvedBooleanUnsupported { .. })
                    ),
                    "{name}, turned {turned}, {op}: refuses as on main, got {got:?}"
                );
            }
        }
    }
}

/// **A torus in a bore of its outer radius refuses typed**: the torus
/// `R = 2, r = 0.5` in a block `[−3, 3]² × [−1, 1]` bored by `r = 2.5`,
/// tangent along its outer equator. The bore's seam rulings cross the
/// circle, straight edges within reach of the torus, where the line ×
/// torus door can miss within the band
/// (`work/germ/the-line-torus-door-misses-silently-within-the-band.md`),
/// so the glue door glues no circle there and the pair is met unglued
/// ([`refuses_by_its_order`]). Every op refuses, at rest and turned.
///
/// The pin is confounded: this torus's profile puts its outer equator,
/// the circle, on an edge, which lies in the bore's wall, so the slit
/// lane's `EdgeInFace` would meet it too. The guard's isolating pin is
/// `torus_touch_off_faces::a_parallel_touch_off_its_exact_pose_refuses`.
#[test]
fn a_torus_in_a_bore_refuses_typed() {
    for turned in [false, true] {
        let a = at_rest("the torus", torus(2.0, 0.5, 0.0), turned);
        let b = at_rest(
            "the block",
            extruded(vec![square(3.0), circle(2.5)], -1.0, 1.0),
            turned,
        );
        let volumes = (PI * PI, 2.0 * (36.0 - 6.25 * PI), 0.0);
        for (op, got, _) in every_op_both_orders(&a, &b, volumes, tol()) {
            assert!(
                refuses_by_its_order(op, &got, turned),
                "turned {turned}, {op}: refuses typed, got {got:?}"
            );
        }
    }
}

/// How a coaxial torus and a body whose straight edge reaches the circle
/// refuse, the glue door having glued no circle there: with the torus
/// first, the curved lane escalates the edge's crossing count
/// (`CurvedPierceEscalated`); with the other first, the ruling's touch
/// on the torus is unsettled at the crossing layer
/// (`CurvedPierceUnsupported`), or, turned and at ε 1e-12, escalates.
fn refuses_by_its_order(
    op: &str,
    got: &Result<BooleanResult<f64>, topo::BooleanError>,
    turned: bool,
) -> bool {
    use topo::BooleanError::{CurvedPierceEscalated, CurvedPierceUnsupported};
    let fine = tol().eps() <= test_utils::least_eps();
    match (op.starts_with('A'), got) {
        (true, Err(CurvedPierceEscalated { .. }))
        | (false, Err(CurvedPierceUnsupported { .. })) => true,
        (false, Err(CurvedPierceEscalated { .. })) => turned && fine,
        _ => false,
    }
}

/// **A ball with its poles on the circle refuses typed**: the unit ball
/// poled along `y` puts both pole vertices on the circle it touches an
/// equal bore or rod along, or on a rod's end rim. The ball's seam
/// meridian ends on the circle at each pole, and whether it rides the
/// circle there is no reading the glue door's guard takes as the
/// faces' own. The ball's axis is square to the circle's, so its meridian
/// is not the circle's and its run off the circle reads no window: the
/// glue door's table refuses the pair as not certifiable
/// (`TangencyUnsupported`, `crates/topo/README.md` tier 3′, the faces'
/// shared run) against the equal bore and the equal rod, where on main
/// every op refused at the crossing layer (`CurvedPierceUnsupported`).
/// On the rod's end rim, where the ball touches no wall, every op still
/// refuses at the crossing layer. Every op, both orders, at rest and
/// turned
/// (`work/tang/a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses.md`).
#[test]
fn a_ball_with_its_poles_on_the_circle_refuses_typed() {
    let poled = || sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol());
    for turned in [false, true] {
        for (name, b) in [
            (
                "an equal bore",
                extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0),
            ),
            ("an equal rod", extruded(vec![circle(1.0)], -2.0, 2.0)),
            ("a rod's end", extruded(vec![circle(1.0)], -2.0, 0.0)),
        ] {
            let a = at_rest("the ball", poled(), turned);
            let b = at_rest("B", b, turned);
            for (op, got, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
                let label = format!("{name}, turned {turned}, {op}");
                assert!(
                    if name == "a rod's end" {
                        matches!(got, Err(topo::BooleanError::CurvedPierceUnsupported { .. }))
                    } else {
                        matches!(got, Err(topo::BooleanError::TangencyUnsupported))
                    },
                    "{label}: refuses typed, got {got:?}"
                );
            }
        }
    }
}

/// The n-ary union of `bodies`, each its own rank in list order.
fn nary_union(bodies: &[AtRestBody<f64>]) -> topo::NaryRun<f64> {
    nary(topo::NaryOp::Union, bodies)
}

/// The n-ary `op` of `bodies`, each its own rank in list order.
fn nary(op: topo::NaryOp, bodies: &[AtRestBody<f64>]) -> topo::NaryRun<f64> {
    let members: Vec<topo::NaryMember<'_, f64>> = bodies
        .iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    topo::nary_boolean(op, &members, topo::SweepStrategy::Realized, tol())
}

/// **A touch along the circle unions through the n-ary fold**, a far
/// unit cube the third member, in all six member orders: the fold step
/// is handed the pairwise judgement's tangency and builds the three
/// solids at the summed volume, carrying the touch's records. Of a ball
/// resting on a torus the judgement keeps the row only of the torus face
/// that the circle lies in, so the step meets the other pair unglued
/// (`work/tang/a-circle-tangency-whose-faces-do-not-meet-is-not-handed-to-an-n-ary-fold-step.md`),
/// and the two faces clear it.
#[test]
fn a_touch_along_the_circle_unions_through_the_nary_fold() {
    let cube = || at_rest("the cube", extruded(vec![square(0.5)], 10.0, 11.0), false);
    for (name, a, b, (va, vb), records) in [
        (
            "a ball in an equal bore",
            ball(1.0, 0.0),
            extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0),
            (4.0 * PI / 3.0, 64.0 - 4.0 * PI),
            4,
        ),
        (
            "a torus on a plate",
            torus(2.0, 0.5, 0.5),
            extruded(vec![square(3.0)], -1.0, 0.0),
            (PI * PI, 36.0),
            2,
        ),
        (
            "a ball resting on a torus",
            ball(2.0, 1.5),
            torus(2.0, 0.5, 0.0),
            (32.0 * PI / 3.0, PI * PI),
            2,
        ),
    ] {
        let (a, b) = (at_rest("A", a, false), at_rest("B", b, false));
        for (order, bodies) in [
            ("A, B, cube", vec![a.clone(), b.clone(), cube()]),
            ("A, cube, B", vec![a.clone(), cube(), b.clone()]),
            ("B, A, cube", vec![b.clone(), a.clone(), cube()]),
            ("B, cube, A", vec![b.clone(), cube(), a.clone()]),
            ("cube, A, B", vec![cube(), a.clone(), b.clone()]),
            ("cube, B, A", vec![cube(), b.clone(), a.clone()]),
        ] {
            let label = format!("{name}, {order}");
            let run = nary_union(&bodies);
            let r = run
                .result()
                .unwrap_or_else(|| panic!("{label}: builds, got {:?}", run.end));
            let want = va + vb + 1.0;
            let body = r.body.finished().expect("the last step's");
            let v = topo::test_support::pinned_volume("the result", body, tol()).volume;
            assert!(
                (v - want).abs() < 1e-9 * want,
                "{label}: volume {v}, want {want}"
            );
            assert_eq!(r.body.solids().count(), 3, "{label}: three solids");
            assert_eq!(
                r.contacts().kinds().count(),
                records,
                "{label}: the touch's records"
            );
        }
    }
}

/// **A coaxial cylinder and torus refuse typed**: the torus `R = 2,
/// r = 0.5` round a rod of radius `R − r`, touching its inner equator,
/// and inside a rod of radius `R + r`, touching its outer one, each rod
/// `z ∈ [−1, 1]`. The rod's seam ruling crosses the circle, a straight
/// edge within reach of the torus, so the glue door glues no circle there
/// and the pair is met unglued, by its order ([`refuses_by_its_order`];
/// turned at 1e-12, the rod of radius `R + r` first escalates). Every op,
/// both orders, at rest and turned
/// (`work/tang/the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses.md`).
#[test]
fn a_coaxial_cylinder_and_torus_refuse_typed() {
    for turned in [false, true] {
        for (name, rod) in [("round a rod", 1.5), ("inside a rod", 2.5)] {
            let a = at_rest("the torus", torus(2.0, 0.5, 0.0), turned);
            let b = at_rest("the rod", extruded(vec![circle(rod)], -1.0, 1.0), turned);
            for (op, got, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
                let label = format!("{name}, turned {turned}, {op}");
                assert!(
                    refuses_by_its_order(op, &got, turned && rod > 2.0),
                    "{label}: refuses typed, got {got:?}"
                );
            }
        }
    }
}

/// **A coaxial cone and torus refuse typed, whichever nappe touches**: a
/// ring on a frustum's wall and inside it, and a ring under a dish
/// standing on its wall, with the dish's cone's other nappe passing
/// through the ring's tube. A cone's seam ruling crosses the circle, a straight edge
/// within reach of the torus, so the glue door glues no circle on any of
/// them. On the third the pose reading certifies none either, the carriers
/// crossing besides (`geom_brep::coaxial_tangent`): that is held at the
/// reading, where the seam does not stand in the way
/// (`crates/geom-brep/tests/a_coaxial_pair_touches_along_its_meridians_tangent_points.rs`).
/// Each pair is met unglued, by its order ([`refuses_by_its_order`]).
/// Every op, both orders, at rest and turned
/// (`work/tang/the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses.md`).
#[test]
fn a_coaxial_cone_and_torus_refuse_typed() {
    // Along a wall of half angle 20° whose apex is the origin, opening
    // down: the ring of tube `r` touching it 2 from the apex, outside for
    // `r > 0` and inside for `r < 0`.
    let (sin, cos) = (PI / 9.0).sin_cos();
    let slope = sin / cos;
    let ring = |r: f64| torus(2.0 * sin + r * cos, r.abs(), -2.0 * cos + r * sin);
    let frustum =
        || turned_outline(&[(0.0, -3.0), (3.0 * slope, -3.0), (slope, -1.0), (0.0, -1.0)]);
    // A dish of half angle 80°, its wall from 0.2 to 2 of the apex.
    let (wide, high) = (80.0_f64.to_radians()).sin_cos();
    let dish = || {
        turned_outline(&[
            (0.2 * wide, 0.2 * high),
            (2.0 * wide, 2.0 * high),
            (2.0 * wide, 1.0),
            (0.2 * wide, 1.0),
        ])
    };
    let under_the_dish = || torus(1.0, 0.3, (high - 0.3) / wide);
    for turned in [false, true] {
        for (name, a, b) in [
            ("a ring on a frustum", ring(0.2), frustum()),
            ("a ring inside a frustum", ring(-0.1), frustum()),
            ("a ring under a dish", under_the_dish(), dish()),
        ] {
            let a = at_rest("the torus", a, turned);
            let b = at_rest("the cone", b, turned);
            for (op, got, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
                assert!(
                    refuses_by_its_order(op, &got, turned),
                    "{name}, turned {turned}, {op}: refuses typed, got {got:?}"
                );
            }
        }
    }
}

/// `minuend` less `cutter`, both finished, as a plain body.
fn less(minuend: Body<f64>, cutter: Body<f64>) -> Body<f64> {
    let (m, c) = (
        finished("minuend", minuend, tol()),
        finished("cutter", cutter, tol()),
    );
    match topo::subtract(&m, &c, tol()) {
        Ok(BooleanResult::Body(r)) => r.body.into_body(),
        other => panic!("the fixture's cut builds, got {other:?}"),
    }
}

/// The torus's plate `[−3, 3]² × [−1, 0]`, holed by a rod of radius 0.5
/// tilted 30° about `y`, its `z = 0` section an ellipse centred at
/// `(cx, cy, 0)` with its major axis along `x`.
fn plate_holed_at(cx: f64, cy: f64) -> Body<f64> {
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), PI / 6.0);
    let rod = moved(
        moved(extruded(vec![circle(0.5)], -3.0, 3.0), &tilt),
        &Affine3::translation(Vec3::new(cx, cy, 0.0)),
    );
    less(extruded(vec![square(3.0)], -1.0, 0.0), rod)
}

/// The two elliptic-rim poses beside the torus's touch circle (radius 2,
/// `z = 0`), each `d` inside it: the ellipse's major vertex at
/// `(2 − d, 0, 0)`, its major axis radial; and its minor vertex at
/// `(0, 2 − d, 0)`, its major axis along the circle's tangent there.
fn elliptic_rims(d: f64) -> [(&'static str, Body<f64>); 2] {
    let major = 0.5 / (PI / 6.0).cos();
    [
        ("its major vertex", plate_holed_at(2.0 - d - major, 0.0)),
        ("its minor vertex", plate_holed_at(0.0, 2.0 - d - 0.5)),
    ]
}

/// The unit ball's equal bore (radius 1, axis `z`) through the block
/// `[−2, 2]²`, from `z = −2` up to a top tilted 15° about `y`, so the
/// bore's rim in the top is an ellipse whose lowest point stands `d`
/// above the ball's equator, at `(−1, 0, d)`.
fn bore_under_a_tilted_top(d: f64) -> Body<f64> {
    let slope = (PI / 12.0).tan();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), -PI / 12.0);
    let above = moved(
        moved(extruded(vec![square(10.0)], 0.0, 10.0), &tilt),
        &Affine3::translation(Vec3::new(0.0, 0.0, d + slope)),
    );
    let block = less(extruded(vec![square(2.0)], -2.0, 4.0), above);
    less(block, extruded(vec![circle(1.0)], -3.0, 12.0))
}

/// The offsets a cut stands off a glued circle at: `s = √(2k·zero)` for
/// `k` from inside the band's second-order strip to past it, and `s` at a
/// half, one and two of the pair's parting radius `rho`, the glue door's
/// reach.
fn offsets(rho: f64) -> Vec<(String, f64)> {
    let zero = geom_core::Band::linear(tol()).expect("the band").zero();
    [0.1, 0.6, 3.0, 30.0, 50.0, 80.0, 120.0, 300.0, 1000.0]
        .into_iter()
        .map(|k| (format!("k {k}"), (2.0 * k * zero).sqrt()))
        .chain([0.5, 1.0, 2.0].map(|f| (format!("s {f}ρ"), f * rho)))
        .collect()
}

/// The ball's equal bore through the block `[−2, 2]² × [−2, 4]`, notched
/// `[−3, −0.95] × [−0.3, 0.3]` from `s` above the ball's equator up.
fn notched_bore(s: f64) -> Body<f64> {
    less(block_with_a_bore(), notch(s))
}

/// The block `[−2, 2]² × [−2, 4]` bored by the unit ball's equal bore.
fn block_with_a_bore() -> Body<f64> {
    extruded(vec![square(2.0), circle(1.0)], -2.0, 4.0)
}

/// The notch `[−3, −0.95] × [−0.3, 0.3]` from `s` up to 5.
fn notch(s: f64) -> Body<f64> {
    extruded(vec![rectangle((-3.0, -0.95), (-0.3, 0.3))], s, 5.0)
}

/// **An edge beside or across the circle answers typed or at its closed
/// form, and never faults**: an edge that is not the glued faces' own
/// standing off a glued circle, or crossing it, every op, both orders,
/// at rest and turned ([`answers`]). The poses:
///
/// 0. and 1. the torus `R = 2, r = 0.5` at `z = 0.5` on its plate holed
///    by a rod tilted 30°, the hole's rim an ellipse `d` inside the touch
///    circle (across it where `d < 0`), at its major vertex and at its
///    minor vertex;
/// 2. the unit ball in its equal bore through a block whose top is
///    tilted 15°, the bore's rim an ellipse `d` above the equator (below
///    it where `d < 0`);
/// 3. the ball in its bore, the block notched `[−3, −0.95] × [−w, w]`
///    through, `w` 0.2 and 0.5;
/// 4. the torus on its plate holed upright, radius 0.3, the hole's
///    centre 0.15 inside and outside the touch circle;
/// 5. to 7., a cut standing `s = √(2k·zero)` off the circle, `k` ∈
///    {0.1, 0.6, 3, 30, 1000}, inside the second-order strip and out of
///    it: the ball's bore notched `[−3, −0.95] × [−0.3, 0.3]` from `s`
///    above the equator; the torus under the ball `r = 2` notched from
///    `s` above their circle; the torus's plate pocketed from `s` outside
///    its circle.
///
/// `d` ∈ {0, ±1e−6, 1e−5, ±1e−4, −1e−3, ±1e−2, −0.3}. The glue door
/// glues no circle such an edge reaches (`glue::decided_glue`), so the
/// pair is met as on main and refuses typed. Each pose's answer is
/// pinned per ε ([`beside_the_circle`]), so a later decline of a cell
/// that builds is red. The glue door's reach is one parting radius `ρ`
/// (`glue::decided_glue`), so every cell whose cut stands within `ρ` of
/// the circle refuses, at every ε, and the cells that build are the cuts
/// past it: `2ρ` on the bore and the plate, and from `ρ/2` on the torus
/// under the ball, where the notch clears the tube.
fn variants(pose: usize) -> Vec<(String, Body<f64>, Body<f64>)> {
    let ds = [
        0.0, 1e-6, -1e-6, 1e-5, 1e-4, -1e-4, -1e-3, 1e-2, -1e-2, -0.3,
    ];
    match pose {
        0 | 1 => ds
            .iter()
            .map(|&d| {
                let (name, plate) = elliptic_rims(d).into_iter().nth(pose).expect("two poses");
                (format!("{name}, d {d:e}"), torus(2.0, 0.5, 0.5), plate)
            })
            .collect(),
        2 => ds
            .iter()
            .map(|&d| {
                (
                    format!("the ball under a tilted top, d {d:e}"),
                    ball(1.0, 0.0),
                    bore_under_a_tilted_top(d),
                )
            })
            .collect(),
        3 => [0.2, 0.5]
            .into_iter()
            .map(|w| {
                (
                    format!("the ball in a notched bore, w {w}"),
                    ball(1.0, 0.0),
                    less(
                        extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0),
                        extruded(vec![rectangle((-3.0, -0.95), (-w, w))], -3.0, 3.0),
                    ),
                )
            })
            .collect(),
        4 => [-0.15, 0.15]
            .into_iter()
            .map(|off| {
                let rod = moved(
                    extruded(vec![circle(0.3)], -2.0, 1.0),
                    &Affine3::translation(Vec3::new(2.0 + off, 0.0, 0.0)),
                );
                (
                    format!(
                        "the torus on a plate holed upright, the hole's centre {off} off the circle"
                    ),
                    torus(2.0, 0.5, 0.5),
                    less(extruded(vec![square(3.0)], -1.0, 0.0), rod),
                )
            })
            .collect(),
        5 => offsets(1.0)
            .into_iter()
            .map(|(what, s)| {
                (
                    format!("the ball in a bore notched from s above its equator, {what}"),
                    ball(1.0, 0.0),
                    notched_bore(s),
                )
            })
            .collect(),
        6 => offsets(2.0 / 3.0)
            .into_iter()
            .map(|(what, s)| {
                // The ball `r = 2` about `(0, 0, 1.5)` meets the torus
                // `R = 2, r = 0.5` along the circle of radius 1.6 at
                // `z = 0.3`; the notch's floor stands `s` above it, and
                // clears the tube past `s = 0.2`.
                (
                    format!("the ball on a torus notched from s above the circle, {what}"),
                    ball(2.0, 1.5),
                    less(
                        torus(2.0, 0.5, 0.0),
                        extruded(vec![rectangle((1.0, 3.0), (-0.3, 0.3))], 0.3 + s, 3.0),
                    ),
                )
            })
            .collect(),
        _ => offsets(0.5)
            .into_iter()
            .map(|(what, s)| {
                (
                    format!("the torus on a plate pocketed from s outside the circle, {what}"),
                    torus(2.0, 0.5, 0.5),
                    less(
                        extruded(vec![square(4.0)], -1.0, 0.0),
                        extruded(vec![rectangle((2.0 + s, 2.5 + s), (-0.3, 0.3))], -0.5, 1.0),
                    ),
                )
            })
            .collect(),
    }
}

/// What every op on `a` and `b` answers, in both orders: `None` where
/// each refuses, every refusal a refusal and never a kernel fault
/// ([`topo::BooleanError::refusal`] is not `Aborts`); `Some(n)` where
/// each builds at its closed form (`every_op_both_orders`' oracle,
/// against the operands' volumes), tier 3 and 3′ valid on its records: a
/// union the two solids carrying `n` records, its every record across
/// them and one face–face record at least; a difference its operand, a
/// common part empty, with no record. A pose some of whose ops build and
/// some refuse is red.
fn answers(name: &str, a: &Body<f64>, b: &Body<f64>, turned: bool) -> Option<usize> {
    let name = format!("{name}{}", if turned { ", turned" } else { "" });
    let a = at_rest("A", a.clone(), turned);
    let b = at_rest("B", b.clone(), turned);
    let va = topo::test_support::pinned_volume("A", &a, tol()).volume;
    let vb = topo::test_support::pinned_volume("B", &b, tol()).volume;
    let mut built: Vec<(&str, Option<usize>)> = Vec::new();
    let mut refused: Vec<&str> = Vec::new();
    for (op, got, want) in every_op_both_orders(&a, &b, (va, vb, 0.0), tol()) {
        let label = format!("{name}, {op}");
        let r = match got {
            Err(e) => {
                assert!(
                    e.refusal().is_ok(),
                    "{label}: a refusal, not a kernel fault: {e:?}"
                );
                refused.push(op);
                continue;
            }
            Ok(BooleanResult::Empty) => {
                assert_eq!(want, 0.0, "{label}: empty");
                built.push((op, None));
                continue;
            }
            Ok(BooleanResult::Body(r)) => r,
        };
        let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
        assert!(
            (v - want).abs() < 1e-9 * want,
            "{label}: volume {v}, want {want}"
        );
        assert_eq!(
            topo::validate_geometric(&r.body, tol()),
            Ok(()),
            "{label}: tier 3"
        );
        let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
        assert!(
            verdict
                .as_ref()
                .err()
                .is_none_or(|errs| only_the_census_frontier(&r.body, errs)),
            "{label}: 3′ on its records: {verdict:?}"
        );
        if !op.contains('∪') {
            assert_eq!(r.kind, BooleanResultKind::OperandA, "{label}");
            assert!(r.contacts().is_empty(), "{label}: no record");
            built.push((op, None));
            continue;
        }
        assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
        assert_eq!(r.body.solids().count(), 2, "{label}: two solids");
        let solid_of_face = |f| r.body.solid_of_face(f);
        let solid_of_edge = |e| {
            let edge = r.body.get_edge(e).expect("a recorded edge is live");
            r.body
                .face_of_half_edge(edge.he_plus)
                .and_then(solid_of_face)
        };
        let solid_of_vertex = |v| {
            r.body
                .edges_of_vertex(v)
                .and_then(|edges| edges.first().copied())
                .and_then(solid_of_edge)
        };
        let mut faces = 0;
        for kind in r.contacts().kinds() {
            let (x, y) = match kind {
                ContactKind::FaceFace(x, y) => {
                    faces += 1;
                    (solid_of_face(x), solid_of_face(y))
                }
                ContactKind::EdgeFace(e, f) => (solid_of_edge(e), solid_of_face(f)),
                ContactKind::EdgeEdge(e, g) => (solid_of_edge(e), solid_of_edge(g)),
                ContactKind::VertexFace(v, f) => (solid_of_vertex(v), solid_of_face(f)),
                other => panic!("{label}: an unexpected record {other:?}"),
            };
            assert!(
                x.is_some() && y.is_some() && x != y,
                "{label}: {kind:?} across the two solids"
            );
        }
        assert!(faces > 0, "{label}: the circle's face–face record");
        built.push((op, Some(r.contacts().kinds().count())));
    }
    assert!(
        built.is_empty() || refused.is_empty(),
        "{name}: some ops build ({built:?}) and some refuse ({refused:?})"
    );
    let records: Vec<usize> = built.iter().filter_map(|&(_, n)| n).collect();
    assert!(
        records.windows(2).all(|w| w[0] == w[1]),
        "{name}: the union's records differ by order: {records:?}"
    );
    records.first().copied()
}

/// The entry of `[default, 1e-6, least]` for the run's ε row
/// ([`test_utils::eps_row`]); any other ε reads the default's.
fn per_eps([at_default, at_1e_6, at_least]: [&[usize]; 3]) -> &[usize] {
    match test_utils::eps_row(Tol::witness().eps()).as_str() {
        "1e-6" => at_1e_6,
        "least" => at_least,
        _ => at_default,
    }
}

/// [`answers`] for each of `pose`'s variants ([`variants`]), at rest and
/// turned: the variants `builds` names at the run's ε, read
/// `[default, 1e-6, 1e-12]` ([`per_eps`]), build with `records` records
/// on the union, and every other one refuses.
fn beside_the_circle(pose: usize, records: usize, builds: [&[usize]; 3]) {
    let builds = per_eps(builds);
    let print = std::env::var_os("CAD_PROBE_PRINT").is_some();
    for turned in [false, true] {
        for (i, (name, a, b)) in variants(pose).iter().enumerate() {
            let got = answers(name, a, b, turned);
            let want = builds.contains(&i).then_some(records);
            if print {
                eprintln!("PROBE pose {pose} [{i}] {name}, turned {turned}: {got:?}");
            } else {
                assert_eq!(got, want, "{name}, turned {turned}: what every op answers");
            }
        }
    }
}

/// [`beside_the_circle`] at the hole's major vertex.
#[test]
fn an_ellipse_at_its_major_vertex_beside_the_torus_circle_answers_typed_or_at_its_closed_form() {
    beside_the_circle(0, 2, [&[], &[], &[]]);
}

/// [`beside_the_circle`] at the hole's minor vertex.
#[test]
fn an_ellipse_at_its_minor_vertex_beside_the_torus_circle_answers_typed_or_at_its_closed_form() {
    beside_the_circle(1, 2, [&[], &[], &[]]);
}

/// [`beside_the_circle`] beside the ball's equator.
#[test]
fn an_ellipse_beside_the_balls_equator_answers_typed_or_at_its_closed_form() {
    beside_the_circle(2, 4, [&[], &[], &[]]);
}

/// [`beside_the_circle`] with the bore notched across the ball's equator.
#[test]
fn a_notch_across_the_balls_equator_answers_typed_or_at_its_closed_form() {
    beside_the_circle(3, 4, [&[], &[], &[]]);
}

/// [`beside_the_circle`] with an upright hole across the torus's circle.
#[test]
fn an_upright_hole_across_the_torus_circle_answers_typed_or_at_its_closed_form() {
    beside_the_circle(4, 2, [&[], &[], &[]]);
}

/// [`beside_the_circle`]: the ball's bore notched from `s` above the
/// equator, `s = √(2k·zero)`.
#[test]
fn a_notch_above_the_balls_equator_answers_typed_or_at_its_closed_form() {
    beside_the_circle(5, 4, [&[11], &[11], &[11]]);
}

/// [`beside_the_circle`]: the torus under the ball notched from `s` above
/// their circle.
#[test]
fn a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form() {
    beside_the_circle(6, 2, [&[9, 10, 11], &[9, 10, 11], &[9, 10, 11]]);
}

/// [`beside_the_circle`]: the torus's plate pocketed from `s` outside its
/// circle.
#[test]
fn a_pocket_beside_the_torus_on_a_plate_answers_typed_or_at_its_closed_form() {
    beside_the_circle(7, 2, [&[11], &[11], &[11]]);
}

/// **A notch above the ball's equator subtracts through the n-ary fold
/// typed or at its closed form**: the bored block less the notch less the
/// ball, `[block, notch, ball]` and `[block, notch, cube, ball]` (a far
/// unit cube), the notch's floor at each of [`offsets`]` (1)`, at rest and
/// turned. The ball sits in the bore's void, so where the fold builds it
/// is the block less the notch, at that body's volume, with no record.
/// Where a fold step meets the glued circle with the notch's edge in
/// reach, the guard drops the given circle there (`glue::decided_glue`),
/// and the step refuses typed, never a kernel fault. Which build is
/// pinned per ε, as [`beside_the_circle`].
fn notch_through_the_fold(builds: [&[usize]; 3]) {
    let builds = per_eps(builds);
    let print = std::env::var_os("CAD_PROBE_PRINT").is_some();
    let cube = || extruded(vec![square(0.5)], 10.0, 11.0);
    for turned in [false, true] {
        for (i, (what, s)) in offsets(1.0).into_iter().enumerate() {
            let body = |b: Body<f64>| at_rest("member", b, turned);
            let want_v = topo::test_support::pinned_volume(
                "the block less the notch",
                &body(notched_bore(s)),
                tol(),
            )
            .volume;
            for (order, members) in [
                (
                    "block, notch, ball",
                    vec![block_with_a_bore(), notch(s), ball(1.0, 0.0)],
                ),
                (
                    "block, notch, cube, ball",
                    vec![block_with_a_bore(), notch(s), cube(), ball(1.0, 0.0)],
                ),
            ] {
                let label = format!("{what}, {order}, turned {turned}");
                let bodies: Vec<AtRestBody<f64>> = members.into_iter().map(body).collect();
                let run = nary(topo::NaryOp::Subtract, &bodies);
                let got = match (&run.end, run.result()) {
                    (_, Some(r)) => {
                        let body = r.body.finished().expect("the last step's");
                        let v = topo::test_support::pinned_volume("the result", body, tol()).volume;
                        assert!(
                            (v - want_v).abs() < 1e-9 * want_v,
                            "{label}: volume {v}, want {want_v}"
                        );
                        assert!(r.contacts().is_empty(), "{label}: no record");
                        assert_eq!(
                            topo::validate_geometric(&r.body, tol()),
                            Ok(()),
                            "{label}: tier 3"
                        );
                        true
                    }
                    (topo::NaryEnd::Refused(refusal), None) => {
                        let error = match refusal {
                            topo::NaryRefusal::Step { error, .. }
                            | topo::NaryRefusal::Judgement { error, .. } => error,
                            other => panic!("{label}: refuses at a step, got {other:?}"),
                        };
                        assert!(
                            error.refusal().is_ok(),
                            "{label}: a refusal, not a kernel fault: {error:?}"
                        );
                        false
                    }
                    (other, None) => panic!("{label}: builds or refuses, got {other:?}"),
                };
                if print {
                    eprintln!("PROBE fold [{i}] {label}: builds {got}");
                } else {
                    assert_eq!(got, builds.contains(&i), "{label}: whether the fold builds");
                }
            }
        }
    }
}

#[test]
fn a_notch_above_the_balls_equator_subtracts_through_the_nary_fold() {
    notch_through_the_fold([&[11], &[11], &[11]]);
}
