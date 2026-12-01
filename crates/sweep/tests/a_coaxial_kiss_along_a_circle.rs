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
//!   builds: it refuses where the finish reads the face–face record on
//!   its material crescent;
//! - **a face ending on the circle**: the unit rod `z ∈ [−2, 0]` with the
//!   unit ball centred on its end. The union is the capped tube, the rod
//!   less the ball the hollow with its knife rim, the others hemispheres.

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
    extrude(
        &p,
        Extrusion::Distance {
            depth: z1 - z0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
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
/// inner refuses `ContactContradicted` on the tangent table's `Overlap`
/// row: its crescents are material, so the circle owes two coincident
/// cusp edges, which no arm builds. A rod with the ball on its end leaves
/// a seam or a knife rim on its end circle and no record.
#[test]
fn a_coaxial_kiss_along_a_circle_answers_every_op_in_both_orders() {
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
                                        ValidationError::ContactContradicted {
                                            verdict: topo::ContactVerdict::Tangent(
                                                topo::TangentRuling::Row {
                                                    row: topo::TangentRow::Overlap,
                                                    ..
                                                }
                                            ),
                                            ..
                                        }
                                    ))
                        ),
                        "{label}: the material crescent refuses on its record, got {:?}",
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
/// Inside the zero band (`s²/2` at `0.1` and `0.6` of it) every op in
/// both orders refuses at the crossing layer, its edge escalated; in the
/// band's gap (3 of it) every op escalates; past it (30 and 1000) every
/// op builds at its closed form: the two solids apart, each difference
/// its operand, the common part empty.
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
                        matches!(got, Err(topo::BooleanError::CurvedPierceEscalated { .. })),
                        "{label}: the rim's touch refuses at the crossing layer, got {got:?}"
                    ),
                    3.0 => assert!(
                        matches!(got, Err(topo::BooleanError::Escalated { .. })),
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
                            got,
                            Err(topo::BooleanError::Escalated {
                                decision: topo::BooleanDecision::Coincidence(
                                    topo::Coincide::TangentLocus,
                                    _
                                ),
                                ..
                            })
                        ),
                        "{label}: escalates on the coaxial pose, got {got:?}"
                    ),
                    _ => answers_apart(&label, got, want),
                }
            }
        }
    }
}

/// **A torus whose own parallel edge lies on the circle**: its profile's
/// vertices at the tube's top and bottom put an edge on the circle the
/// torus touches the plate along, or the slab it is sunk in. That edge
/// lies in the plate's face with its walls tangent to it, a parting the
/// Boolean does not build there: the touch's union, and the nested
/// pair's outer less inner (its material crescent), refuse typed
/// (`EdgeInFace`, `Tangent`). Every other op builds at its closed form.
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
                let label = format!("{name}, turned {turned}, {op}");
                if parted.contains(&op) {
                    assert!(
                        matches!(
                            got,
                            Err(topo::BooleanError::EdgeInFace {
                                gap: topo::EdgeInFaceGap::Tangent,
                                ..
                            })
                        ),
                        "{label}: the parting refuses typed, got {got:?}"
                    );
                    continue;
                }
                answers_apart(&label, got, want);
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
/// so the no-crossings pass keeps the pair's section refusal; with the
/// block first, the ruling's touch on the torus refuses at the crossing
/// layer, or escalates on the line × torus roots (turned, at 1e-12).
/// Every op refuses, at rest and turned.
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
                matches!(
                    got,
                    Err(topo::BooleanError::FallbackExtentUnsupported { .. }
                        | topo::BooleanError::CurvedPierceUnsupported { .. }
                        | topo::BooleanError::CurvedPierceEscalated { .. })
                ),
                "turned {turned}, {op}: refuses typed, got {got:?}"
            );
        }
    }
}

/// **A ball with its poles on the circle refuses typed**: the unit ball
/// poled along `y` puts both pole vertices on the circle it touches an
/// equal bore or rod along, or on a rod's end rim. In a bore or a rod,
/// every witness of the ball's shell lies on the other operand's wall
/// and the fallback cannot place it (`CoincidentShell`); on the rod's
/// end the pole's touch on the rim refuses at the crossing layer
/// (`CurvedPierceUnsupported`). Every op, both orders, at rest and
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
                let refused = if name == "a rod's end" {
                    matches!(got, Err(topo::BooleanError::CurvedPierceUnsupported { .. }))
                } else {
                    matches!(got, Err(topo::BooleanError::CoincidentShell { .. }))
                };
                assert!(refused, "{label}: refuses typed, got {got:?}");
            }
        }
    }
}

/// The n-ary union of `bodies`, each its own rank in list order.
fn nary_union(bodies: &[AtRestBody<f64>]) -> topo::NaryRun<f64> {
    let inputs: Vec<topo::MemberInputs> = (0..bodies.len())
        .map(|rank| topo::MemberInputs {
            rank: u32::try_from(rank).expect("a small rank"),
            ..topo::MemberInputs::default()
        })
        .collect();
    let members: Vec<topo::NaryMember<'_, f64>> = bodies
        .iter()
        .zip(&inputs)
        .map(|(body, inputs)| topo::NaryMember { body, inputs })
        .collect();
    topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    )
}

/// **A touch along the circle unions through the n-ary fold**, a far
/// unit cube the third member, in three member orders: the fold step
/// is handed the pairwise judgement's tangency and builds the three
/// solids at the summed volume, carrying the touch's records. A ball
/// resting on a torus refuses at its fold step in every order
/// (`FallbackExtentUnsupported` on the torus's lower face): the
/// judgement glues the ball tangent to both torus faces, but keeps the
/// row only of the face the circle lies in, so the step meets the other
/// pair unglued
/// (`work/tang/a-circle-tangency-whose-faces-do-not-meet-is-not-handed-to-an-n-ary-fold-step.md`).
#[test]
fn a_touch_along_the_circle_unions_through_the_nary_fold() {
    let cube = || at_rest("the cube", extruded(vec![square(0.5)], 10.0, 11.0), false);
    for (name, a, b, (va, vb), records) in [
        (
            "a ball in an equal bore",
            ball(1.0, 0.0),
            extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0),
            (4.0 * PI / 3.0, 64.0 - 4.0 * PI),
            Some(4),
        ),
        (
            "a torus on a plate",
            torus(2.0, 0.5, 0.5),
            extruded(vec![square(3.0)], -1.0, 0.0),
            (PI * PI, 36.0),
            Some(2),
        ),
        (
            "a ball resting on a torus",
            ball(2.0, 1.5),
            torus(2.0, 0.5, 0.0),
            (32.0 * PI / 3.0, PI * PI),
            None,
        ),
    ] {
        let (a, b) = (at_rest("A", a, false), at_rest("B", b, false));
        for (order, bodies) in [
            ("A, B, cube", vec![a.clone(), b.clone(), cube()]),
            ("cube, A, B", vec![cube(), a.clone(), b.clone()]),
            ("A, cube, B", vec![a.clone(), cube(), b.clone()]),
        ] {
            let label = format!("{name}, {order}");
            let run = nary_union(&bodies);
            match records {
                Some(records) => {
                    let r = run
                        .result()
                        .unwrap_or_else(|| panic!("{label}: builds, got {:?}", run.end));
                    let want = va + vb + 1.0;
                    let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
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
                None => assert!(
                    matches!(
                        &run.end,
                        topo::NaryEnd::Refused(topo::NaryRefusal::Step { error, .. })
                            if matches!(**error, topo::BooleanError::FallbackExtentUnsupported { .. })
                    ),
                    "{label}: refuses at its fold step, got {:?}",
                    run.end
                ),
            }
        }
    }
}

/// **A coaxial cylinder and torus refuse typed**: the torus `R = 2,
/// r = 0.5` round a rod of radius `R − r`, touching its inner equator,
/// and inside a rod of radius `R + r`, touching its outer one, each rod
/// `z ∈ [−1, 1]`. The rod's seam ruling crosses the circle, a straight
/// edge within reach of the torus, so the no-crossings pass keeps the
/// pair's section refusal (`FallbackExtentUnsupported`, the torus first);
/// with the rod first the ruling's touch refuses at the crossing layer.
/// Every op, both orders, at rest and turned
/// (`work/tang/the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses.md`).
#[test]
fn a_coaxial_cylinder_and_torus_refuse_typed() {
    for turned in [false, true] {
        for (name, rod) in [("round a rod", 1.5), ("inside a rod", 2.5)] {
            let a = at_rest("the torus", torus(2.0, 0.5, 0.0), turned);
            let b = at_rest("the rod", extruded(vec![circle(rod)], -1.0, 1.0), turned);
            for (op, got, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
                assert!(
                    matches!(
                        got,
                        Err(topo::BooleanError::FallbackExtentUnsupported { .. }
                            | topo::BooleanError::CurvedPierceUnsupported { .. }
                            | topo::BooleanError::CurvedPierceEscalated { .. })
                    ),
                    "{name}, turned {turned}, {op}: refuses typed, got {got:?}"
                );
            }
        }
    }
}
