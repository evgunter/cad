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
        bulge_loop(vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)]),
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
                    r.body.face_of_half_edge(edge.he_plus).and_then(solid_of_face)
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

#[test]
fn probe_strip_and_hair() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    let show = |label: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, v: (f64, f64, f64)| {
        for (op, got, want) in every_op_both_orders(a, b, v, tol()) {
            let s = match &got {
                Ok(BooleanResult::Body(r)) => format!(
                    "OK {:?} vol={:.12} want={want:.12} recs={}",
                    r.kind,
                    topo::test_support::pinned_volume("r", &r.body, tol()).volume,
                    r.contacts().kinds().count()
                ),
                Ok(other) => format!("OK {other:?}"),
                Err(e) => format!("ERR {e:?}").chars().take(160).collect(),
            };
            eprintln!("STRIP {label} {op}: {s}");
        }
    };
    for turned in [false, true] {
        // The block's bore starts `s` above the ball's equator.
        for k in [0.0, 0.1, 0.6, 3.0, 30.0, 1000.0] {
            let s = (2.0 * k * zero).sqrt();
            let a = at_rest("ball", ball(1.0, 0.0), turned);
            let b = at_rest("block", extruded(vec![square(2.0), circle(1.0)], s, 2.0), turned);
            show(&format!("t={turned} s²/2={k}·zero"), &a, &b, (4.0 * PI / 3.0, 16.0 * (2.0 - s) - PI * (2.0 - s), 0.0));
        }
        // The bore a hair wider than the ball.
        for k in [0.1, 3.0, 30.0, 1000.0] {
            let d = k * zero;
            let a = at_rest("ball", ball(1.0, 0.0), turned);
            let b = at_rest("block", extruded(vec![square(2.0), circle(1.0 + d)], -2.0, 2.0), turned);
            show(&format!("t={turned} hair={k}·zero"), &a, &b, (4.0 * PI / 3.0, 64.0 - 4.0 * PI * (1.0 + d) * (1.0 + d), 0.0));
        }
    }
}

#[test]
fn probe_edge_on_circle() {
    let edged = |z: f64| {
        revolved(
            bulge_loop(vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)]),
            z,
        )
    };
    for turned in [false, true] {
        for (label, a, b, v) in [
            ("edged torus on plate", edged(0.5), extruded(vec![square(3.0)], -1.0, 0.0), (PI * PI, 36.0, 0.0)),
            ("edged torus sunk", edged(-0.5), extruded(vec![square(3.0)], -2.0, 0.0), (PI * PI, 72.0, PI * PI)),
        ] {
            let a = at_rest("A", a, turned);
            let b = at_rest("B", b, turned);
            for (op, got, want) in every_op_both_orders(&a, &b, v, tol()) {
                let s = match &got {
                    Ok(BooleanResult::Body(r)) => format!(
                        "OK {:?} vol={:.12} want={want:.12} recs={:?} t3={:?} t3p={}",
                        r.kind,
                        topo::test_support::pinned_volume("r", &r.body, tol()).volume,
                        r.contacts().kinds().map(|k| format!("{k:?}").chars().take(9).collect::<String>()).collect::<Vec<_>>(),
                        topo::validate_geometric(&r.body, tol()).is_ok(),
                        format!("{:?}", topo::validate_pseudomanifold(&r.body, r.contacts(), tol())).chars().take(200).collect::<String>()
                    ),
                    Ok(other) => format!("OK {other:?}"),
                    Err(e) => format!("ERR {e:?}").chars().take(200).collect(),
                };
                eprintln!("EDGED t={turned} {label} {op}: {s}");
            }
        }
    }
}
