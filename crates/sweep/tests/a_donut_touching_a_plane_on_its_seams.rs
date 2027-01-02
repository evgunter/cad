//! **A torus touching a plane along an edge of its own face answers every
//! op at its closed form**, as one whose touch is inside a face does
//! (`a_coaxial_kiss_along_a_circle`): the parallel the two touch along is a
//! seam, between two faces of the tube or one face and itself. The glue
//! door decides the touch, and the slit lane reads which side of the plane
//! each wall is on off it (`boolean::TangentSides`).
//!
//! The union is the two solids with the touch recorded, the parallel on the
//! plane's face, which the census confirms along the whole parallel
//! (`census::point::lies_in_face`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::a_coaxial_kiss_along_a_circle::{
    at_rest, ball, circle, extruded, moved, revolved, square,
};
use crate::common::differential::every_op_both_orders;
use crate::common::touch_union::only_the_census_frontier;
use crate::germ_plane_torus_frame::one_face_torus;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use topo::{
    Body, BooleanError, BooleanResult, BooleanResultKind, Cell, ContactKind, EdgeKey, EntityId,
    FaceKey, ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// A ring of tube radius `r` at `big` about the z axis, `z` up, its
/// section's vertices at the angles `at`: each puts a parallel on the
/// face, and one alone leaves the ring a single face that closes on it.
fn ring(big: f64, r: f64, z: f64, at: &[f64]) -> Body<f64> {
    if let &[at] = at {
        // About `y`, stood up as [`revolved`] stands its own.
        let body = one_face_torus(big, r, at).into_body();
        let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
        return moved(
            moved(body, &up),
            &Affine3::translation(Vec3::new(0.0, 0.0, z)),
        );
    }
    let n = at.len();
    let turn = |i: usize| {
        let on = at[(i + 1) % n] - at[i];
        if on > 0.0 { on } else { on + 2.0 * PI }
    };
    let verts = (0..n)
        .map(|i| {
            let p = Point2::new(big + r * at[i].cos(), r * at[i].sin());
            (p, (turn(i) / 4.0).tan())
        })
        .collect();
    revolved(bulge_loop(verts), z)
}

/// The sections: the donut's own, a parallel at the bottom of the tube and
/// at the top; and one of three faces, one parallel at the bottom.
const TWO: [f64; 2] = [-FRAC_PI_2, FRAC_PI_2];
const THREE: [f64; 3] = [-FRAC_PI_2, 0.4, 2.5];

/// `body`'s edge on the circle of radius `r` about the z axis at `z`.
fn parallel(body: &Body<f64>, r: f64, z: f64) -> EdgeKey {
    let near = |x: f64, y: f64| (x - y).abs() < 1e-3;
    let on: Vec<EdgeKey> = (body.edges().map(|(e, _)| e))
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            let p = *body.get_point(body.get_vertex(a).unwrap().point).unwrap();
            a == b && near(p.z, z) && near(p.x.hypot(p.y), r)
        })
        .collect();
    let [edge] = on[..] else {
        panic!("one parallel: {on:?}")
    };
    edge
}

/// The one planar face of `body` at height `z` across the z axis.
fn level(body: &Body<f64>, z: f64) -> FaceKey {
    let on: Vec<FaceKey> = (body.faces().map(|(f, _)| f))
        .filter(|&f| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => {
                frame.axis().z.abs() > 0.9 && (frame.origin().z - z).abs() < 1e-3
            }
            _ => false,
        })
        .collect();
    let [face] = on[..] else {
        panic!("one level face: {on:?}")
    };
    face
}

/// What a built op's body owes: its volume, tier 3, and tier 3′ on its own
/// records.
fn sound(
    label: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
) -> Option<topo::BooleanBody<f64>> {
    let r = at_tier_3(label, got, want)?;
    let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
    assert!(verdict.is_ok(), "{label}: 3′ on its records: {verdict:?}");
    Some(r)
}

/// [`sound`] but for tier 3′.
fn at_tier_3(
    label: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
) -> Option<topo::BooleanBody<f64>> {
    let r = match got {
        Ok(BooleanResult::Empty) if want == 0.0 => return None,
        Ok(BooleanResult::Body(r)) if want > 0.0 => r,
        other => panic!("{label}: want {want}, got {other:?}"),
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
    Some(r)
}

/// Whether tier 3′ finds one thing alone: a solid whose every corner lies
/// on the other, which its corners do not place.
fn only_unplaced<T>(found: &Result<T, Vec<ValidationError>>) -> bool {
    matches!(
        found.as_ref().map_err(|e| &e[..]),
        Err([ValidationError::CensusUndecidable {
            a: EntityId::Solid(_),
            b: EntityId::Solid(_),
            what,
            ..
        }]) if what.starts_with("every corner of one lies on")
    )
}

fn turned_or_not() -> impl Iterator<Item = (bool, f64)> {
    [(false, 1.0), (true, 1.0), (false, 0.1), (true, 4.0)].into_iter()
}

/// The ring `R = 2 s`, `r = 0.5 s` standing on a plate, square or round or
/// with a hole that the ring goes round, at rest and turned and at three
/// sizes.
///
/// The ring of one face has one vertex, on the touch. Tier 3′ places a
/// solid by its corners, and leaves that one unplaced
/// (`work/censusread/a-solid-with-every-corner-on-another-is-not-placed-by-its-edges.md`).
/// That is all it finds, so it confirms the touch and every other reading,
/// and the body is right: the same two operands' common part is decided
/// empty here, and the same ring with its vertex off the touch passes.
#[test]
fn a_donut_on_a_table_unions_with_its_touch_on_record() {
    for (turned, s) in turned_or_not() {
        for section in [&TWO[..], &THREE, &[-FRAC_PI_2]] {
            for (name, loops, area) in [
                ("a square plate", vec![square(3.0 * s)], 36.0),
                ("a round one", vec![circle(4.0 * s)], 16.0 * PI),
                ("a washer", vec![circle(4.0 * s), circle(s)], 15.0 * PI),
            ] {
                let a = at_rest("the ring", ring(2.0 * s, 0.5 * s, 0.5 * s, section), turned);
                let b = at_rest("the plate", extruded(loops, -s, 0.0), turned);
                let volumes = (PI * PI * s.powi(3), area * s.powi(3), 0.0);
                for (op, got, want) in every_op_both_orders(&a, &b, volumes, tol()) {
                    let label = format!("{section:?} on {name}, turned {turned}, size {s}, {op}");
                    let unplaced = section.len() == 1 && op.contains('∪');
                    let read = if unplaced { at_tier_3 } else { sound };
                    let Some(r) = read(&label, got, want) else {
                        continue;
                    };
                    if unplaced {
                        let found = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
                        assert!(only_unplaced(&found), "{label}: 3′: {found:?}");
                    }
                    if !op.contains('∪') {
                        assert_eq!(r.kind, BooleanResultKind::OperandA, "{label}");
                        assert!(r.contacts().is_empty(), "{label}: no record");
                        continue;
                    }
                    assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
                    assert_eq!(r.body.solids().count(), 2, "{label}: two solids");
                    let edges: Vec<_> = (r.contacts().kinds())
                        .filter_map(|kind| match kind {
                            ContactKind::EdgeFace(e, f) => Some((e, f)),
                            _ => None,
                        })
                        .collect();
                    let [(edge, face)] = edges[..] else {
                        panic!("{label}: one edge on record: {:?}", r.contacts())
                    };
                    let (v, w) = r.body.edge_vertices(edge).unwrap();
                    assert_eq!(v, w, "{label}: the whole parallel");
                    let sides = topo::readback::edge_sides(&r.body, edge).unwrap().faces();
                    assert_ne!(
                        r.body.solid_of_face(sides.0),
                        r.body.solid_of_face(face),
                        "{label}: across the two solids"
                    );
                }
            }
        }
    }
}

/// A slab that holds the ring, touched along its top alone, and along both
/// its sides: the ring is the common part, the slab the union, and nothing
/// is left of the ring. The slab less the ring owes two coincident cusp
/// edges along each parallel (C7's material wedges), which no arm builds,
/// and it refuses at the parallel, where a ring whose face holds the circle
/// refuses the same crescent at the finish
/// (`a_coaxial_kiss_along_a_circle_answers_every_op_in_both_orders`).
#[test]
fn a_slab_that_holds_the_donut_answers_all_but_its_crescent() {
    for (turned, s) in turned_or_not() {
        for section in [&TWO[..], &THREE] {
            for (name, top, deep) in [("the slab", 0.5, 3.0), ("the sheet", 0.5, 1.0)] {
                let a = at_rest("the ring", ring(2.0 * s, 0.5 * s, 0.0, section), turned);
                let slab = extruded(vec![square(3.0 * s)], (top - deep) * s, top * s);
                let b = at_rest("the slab", slab, turned);
                let ring_v = PI * PI * s.powi(3);
                let volumes = (ring_v, 36.0 * deep * s.powi(3), ring_v);
                for (op, got, want) in every_op_both_orders(&a, &b, volumes, tol()) {
                    let label = format!("{section:?} in {name}, turned {turned}, size {s}, {op}");
                    // The three-faced ring has no parallel at the top.
                    if op == "B ∖ A" {
                        let at_the_edge = section.len() == 2 || deep == 1.0;
                        assert!(
                            match &got {
                                Err(BooleanError::EdgeInFace {
                                    gap: topo::EdgeInFaceGap::Tangent,
                                    ..
                                }) => at_the_edge,
                                Err(BooleanError::ResultInvalid { findings }) =>
                                    !at_the_edge
                                        && findings.as_slice().iter().all(|f| matches!(
                                            f,
                                            ValidationError::CuspEdgesMissing { .. }
                                        )),
                                _ => false,
                            },
                            "{label}: the crescent refuses, got {got:?}"
                        );
                        continue;
                    }
                    let want = if op == "A ∖ B" { 0.0 } else { want };
                    if let Some(r) = sound(&label, got, want) {
                        assert!(r.contacts().is_empty(), "{label}: no record");
                    }
                }
            }
        }
    }
}

/// **A touch a hair off the plane is one answer or a typed refusal.** The
/// donut's bottom `k` zero bands over the plate's top or under it: glued
/// within the band, its union carries the record; clear past it above,
/// with nothing on record; and in the band's gap, or sunk, a refusal or a
/// body of the right volume.
#[test]
fn a_donut_a_hair_off_the_table_answers_or_refuses_typed() {
    let band = geom_core::Band::linear(tol()).unwrap();
    for turned in [false, true] {
        for k in [-1000.0, -30.0, -3.0, -0.1, 0.1, 3.0, 30.0, 1000.0] {
            let up = k * band.zero();
            let a = at_rest("the donut", ring(2.0, 0.5, 0.5 + up, &TWO), turned);
            let b = at_rest("the plate", extruded(vec![square(3.0)], -1.0, 0.0), turned);
            for (op, got, want) in every_op_both_orders(&a, &b, (PI * PI, 36.0, 0.0), tol()) {
                let label = format!("{k} zero bands up, turned {turned}, {op}");
                match got {
                    Ok(BooleanResult::Empty) => {
                        assert!(op.contains('∩'), "{label}: empty");
                    }
                    Ok(BooleanResult::Body(r)) => {
                        let v = topo::test_support::pinned_volume("the result", &r.body, tol());
                        assert!((v.volume - want).abs() < 1e-3, "{label}: {}", v.volume);
                        assert_eq!(topo::validate_geometric(&r.body, tol()), Ok(()), "{label}");
                        let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
                        // Two bodies nearer than the census can part are left
                        // undecided, and it says so.
                        let near = |errs: &Vec<_>| {
                            k.abs() < 100.0 && only_the_census_frontier(&r.body, errs)
                        };
                        assert!(
                            verdict.as_ref().err().is_none_or(near),
                            "{label}: 3′: {verdict:?}"
                        );
                        let touches = op.contains('∪') && k.abs() < 1.0;
                        assert_eq!(r.contacts().is_empty(), !touches, "{label}");
                    }
                    Err(e) => assert!(
                        k.abs() > 1.0 && k < 1000.0,
                        "{label}: refused where the band decides: {e:?}"
                    ),
                }
            }
        }
    }
}

/// **The census confirms a parallel's record on a plane by its walls'
/// sides.** The donut and a body grafted beside it with the record written
/// by hand: resting on a plate it is confirmed; in a slab whose top it
/// touches from inside, the two materials overlap (`TouchInterference`);
/// on a ledge the parallel is not over, the record is stale; and off the
/// plane it is stale.
#[test]
fn a_parallels_record_is_confirmed_by_the_sides_of_its_walls() {
    let read = |other: Body<f64>, at: f64, up: f64| {
        let donut = ring(2.0, 0.5, 0.5 + up, &TWO);
        let mut body = other;
        topo::graft_disjoint(&mut body, &donut).unwrap();
        let (edge, face) = (parallel(&body, 2.0, at + up), level(&body, at));
        let corner = body.edge_vertices(edge).unwrap().0;
        let records = topo::test_support::records(
            &body,
            [
                (Cell::Edge(edge), Cell::Face(face)),
                (Cell::Vertex(corner), Cell::Face(face)),
            ],
        );
        topo::validate_pseudomanifold(&body, &records, tol())
            .err()
            .unwrap_or_default()
    };
    let plate = |r: f64| extruded(vec![circle(r)], -1.0, 0.0);
    assert_eq!(read(plate(4.0), 0.0, 0.0), [], "resting");
    let sunk = read(extruded(vec![square(3.0)], -1.0, 1.0), 1.0, 0.0);
    assert!(
        sunk.iter().any(|e| matches!(
            e,
            ValidationError::TouchInterference {
                a: Cell::Edge(_),
                b: Cell::Face(_),
                ..
            }
        )),
        "sunk: {sunk:?}"
    );
    let stale = |found: &[ValidationError]| {
        (found.iter()).any(|e| {
            matches!(
                e,
                ValidationError::StaleContactDeclaration {
                    declaration: topo::StaleDeclaration::EdgeFace { .. }
                }
            )
        })
    };
    for (name, found) in [
        ("round a post", read(plate(1.0), 0.0, 0.0)),
        ("over a plate", read(plate(4.0), 0.0, 0.1)),
    ] {
        assert!(stale(&found), "{name}: {found:?}");
    }
}

/// **The n-ary fold unions the touch in every order**, a member apart from
/// both beside it.
#[test]
fn a_donut_on_a_table_unions_through_the_nary_fold() {
    let cube = || at_rest("the cube", extruded(vec![square(0.5)], 10.0, 11.0), false);
    let a = at_rest("the donut", ring(2.0, 0.5, 0.5, &TWO), false);
    let b = at_rest("the plate", extruded(vec![square(3.0)], -1.0, 0.0), false);
    for (order, bodies) in [
        ("donut, plate, cube", vec![a.clone(), b.clone(), cube()]),
        ("donut, cube, plate", vec![a.clone(), cube(), b.clone()]),
        ("plate, cube, donut", vec![b.clone(), cube(), a.clone()]),
        ("cube, donut, plate", vec![cube(), a.clone(), b.clone()]),
    ] {
        let run = crate::a_coaxial_kiss_along_a_circle::nary_union(&bodies);
        let r = (run.result()).unwrap_or_else(|| panic!("{order}: builds, got {:?}", run.end));
        let want = PI * PI + 37.0;
        let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
        assert!((v - want).abs() < 1e-9 * want, "{order}: {v}, want {want}");
        assert_eq!(
            r.contacts().kinds().count(),
            2,
            "{order}: the touch's records"
        );
        let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
        assert!(verdict.is_ok(), "{order}: 3′: {verdict:?}");
    }
}

/// **Part of a ring stands on the parallel at its rim**: its tube wall is
/// tangent to the plate there and its other wall, a cylinder or a cone,
/// leaves it. The union has the rim on record, which the census confirms
/// with the wall's side; and a ring on a post through the plate, whose
/// other wall goes down into it, merges with the plate.
#[test]
fn a_part_of_a_ring_stands_on_its_rim() {
    let p = |x: f64, z: f64, b: f64| (Point2::new(x, z), b);
    let (low, high) = (p(2.0, 0.0, 1.0), p(2.0, 1.0, 0.0));
    // About the axis (Pappus): the half disc's centre of area is `4r/3π`
    // off its flat side.
    let area = PI / 8.0;
    let half = 2.0 * PI * area * (2.0 + 2.0 / (3.0 * PI));
    let inner = 2.0 * PI * area * (2.0 - 2.0 / (3.0 * PI));
    // The triangle `(2, 0), (2, 1), (1, 0.7)`: area 1/2, centre 5/3 out.
    let wedge = 2.0 * PI * 0.5 * (5.0 / 3.0);
    for turned in [false, true] {
        for (name, outline, volume) in [
            ("the outer half", vec![low, high], half),
            (
                "the inner half",
                vec![p(2.0, 1.0, 1.0), p(2.0, 0.0, 0.0)],
                inner,
            ),
            (
                "an outer half on a cone",
                vec![low, high, p(1.0, 0.7, 0.0)],
                half + wedge,
            ),
        ] {
            let a = at_rest(name, revolved(bulge_loop(outline), 0.0), turned);
            let b = at_rest("the plate", extruded(vec![square(4.0)], -1.5, 0.0), turned);
            for (op, got, want) in every_op_both_orders(&a, &b, (volume, 96.0, 0.0), tol()) {
                let label = format!("{name}, turned {turned}, {op}");
                let Some(r) = sound(&label, got, want) else {
                    continue;
                };
                let edges = (r.contacts().kinds())
                    .filter(|kind| matches!(kind, ContactKind::EdgeFace(..)))
                    .count();
                assert_eq!(
                    edges,
                    usize::from(op.contains('∪')),
                    "{label}: the rim's record"
                );
            }
        }
        let on_a_post = vec![
            p(0.0, -1.0, 0.0),
            p(2.0, -1.0, 0.0),
            low,
            high,
            p(0.0, 1.0, 0.0),
        ];
        let a = at_rest(
            "the ring on a post",
            revolved(bulge_loop(on_a_post), 0.0),
            turned,
        );
        let b = at_rest("the plate", extruded(vec![square(4.0)], -1.5, 0.0), turned);
        let post = 4.0 * PI;
        for (op, got, want) in every_op_both_orders(&a, &b, (half + 2.0 * post, 96.0, post), tol())
        {
            let label = format!("the ring on a post, turned {turned}, {op}");
            let r = sound(&label, got, want).unwrap();
            assert_eq!(r.body.solids().count(), 1, "{label}: one solid");
            assert!(r.contacts().is_empty(), "{label}: nothing touches");
        }
    }
}

/// **On a curved face, a touch along an edge refuses, or answers as one
/// beside it**: a ball with an edge on its equator in a bore and in a rod,
/// and a ball resting in the hole of a ring whose parallel is on the
/// circle. The glue door leaves such a circle unglued, since no edge in a
/// curved face is recorded whole
/// (`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`):
/// so no union is built here that tier 3′ leaves undecided.
#[test]
fn a_touch_along_an_edge_on_a_curved_face_refuses_typed() {
    type Read = Option<(BooleanResultKind, f64, bool)>;
    let read =
        |label: &str, got: Result<BooleanResult<f64>, BooleanError>| -> Result<Read, String> {
            let r = match got {
                Ok(BooleanResult::Empty) => return Ok(None),
                Ok(BooleanResult::Body(r)) => r,
                Err(why) => return Err(format!("{why:?}")),
            };
            assert_eq!(
                topo::validate_geometric(&r.body, tol()),
                Ok(()),
                "{label}: tier 3"
            );
            let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
            let found = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
            let confirmed = found.is_ok();
            Ok(Some((r.kind, v, confirmed)))
        };
    let belted = || {
        let quarter = (PI / 8.0).tan();
        revolved(
            bulge_loop(vec![
                (Point2::new(0.0, -1.0), quarter),
                (Point2::new(1.0, 0.0), quarter),
                (Point2::new(0.0, 1.0), 0.0),
            ]),
            0.0,
        )
    };
    let bore = || extruded(vec![square(2.0), circle(1.0)], -2.0, 2.0);
    let rod = || extruded(vec![circle(1.0)], -2.0, 2.0);
    let on = PI - 1.5f64.atan2(2.0);
    let ringed = |at: &[f64]| ring(2.0, 0.5, 0.0, at);
    for turned in [false, true] {
        for (name, [edged, beside], other) in [
            ("in a bore", [belted(), ball(1.0, 0.0)], bore()),
            ("in a rod", [belted(), ball(1.0, 0.0)], rod()),
            (
                "resting on a ring of two bands",
                [ringed(&[on, on + PI]), ringed(&[on - 1.0, on + 2.0])],
                ball(2.0, 1.5),
            ),
            (
                "resting on a ring of one face",
                [ringed(&[on]), ringed(&[on - 1.0])],
                ball(2.0, 1.5),
            ),
        ] {
            let other = at_rest("the other", other, turned);
            let [edged, beside] = [edged, beside].map(|b| {
                every_op_both_orders(&at_rest(name, b, turned), &other, (0.0, 0.0, 0.0), tol())
            });
            for ((op, got, _), (_, want, _)) in edged.into_iter().zip(beside) {
                let label = format!("a ball {name}, turned {turned}, {op}");
                let got = match got {
                    Err(why) => {
                        let typed = match &why {
                            BooleanError::CurvedPierceUnsupported { .. }
                            | BooleanError::CurvedPierceEscalated { .. }
                            | BooleanError::CurvedBooleanUnsupported { .. } => true,
                            // The crescent, which the pose beside refuses too.
                            BooleanError::ResultInvalid { findings } => {
                                want.is_err()
                                    && (findings.as_slice().iter()).all(|f| {
                                        matches!(f, ValidationError::CuspEdgesMissing { .. })
                                    })
                            }
                            _ => false,
                        };
                        assert!(typed, "{label}: {why:?}");
                        continue;
                    }
                    got => read(&label, got),
                };
                match (got, read(&label, want)) {
                    (Ok(None), Ok(None)) => {}
                    (Ok(Some((kind, v, true))), Ok(Some((kind_b, v_b, _)))) => {
                        assert_eq!(kind, kind_b, "{label}: the kind");
                        assert!((v - v_b).abs() < 1e-9 * v_b, "{label}: {v}, want {v_b}");
                    }
                    (got, want) => panic!("{label}: {got:?}, but beside the edge {want:?}"),
                }
            }
        }
    }
}
