//! **A recorded curved pinch is read by its sides at the finish gate.**
//! A cylinder of radius 1 under an annulus of radius 1 to 2, touching
//! only along the circle `r = 1`, the annulus turned about the axis so
//! the two circle edges' seams stand apart and the two tie at no vertex.
//! Their contact record backs the overlap along the circle and never its
//! sides (D1), so the gate reads the two material wedges wherever it
//! confirms the record: disjoint on the union, which finishes; overlapping
//! on the pinch grafted reversed as a cavity, which refuses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{
    Body, BooleanResult, Cell, CensusContact, ContactRecords, ValidationError, transform_rigid,
    validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The seams' turns apart, in degrees.
const TURNS: [f64; 2] = [50.0, 170.0];

/// The cylinder and the annulus touching along `r = 1, y = 1`, the
/// annulus turned `turn` about `y`, as their union: the finished body,
/// its records, and the body alone.
fn pinch(turn: f64) -> (topo::AtRestBody<f64>, Body<f64>) {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let cyl = revolved_about_y(
        loop_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    let ann = revolved_about_y(
        loop_of(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]),
        Revolution::Full,
        tol(),
    );
    let r = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn.to_radians());
    let ann = transform_rigid(&ann, &geom_core::test_support::rigid(&r, tol())).unwrap();
    match topo::union(
        &finished("the cylinder", cyl, tol()),
        &finished("the annulus", ann, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(u)) => {
            let body = u.body.clone().into_body();
            (u.body, body)
        }
        other => panic!("turned {turn}°: the union {:?}", other.map(drop)),
    }
}

/// Whether `edge` of `body` lies on the pinch's circle `r = 1, y = 1`.
fn on_the_circle(body: &Body<f64>, edge: topo::EdgeKey) -> bool {
    let (v0, v1) = body.edge_vertices(edge).unwrap();
    [v0, v1].iter().all(|&v| {
        let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (p.y - 1.0).abs() < 1e-9 && (p.x.hypot(p.z) - 1.0).abs() < 1e-9
    })
}

/// `held` with every contact tier 3′ names unrecorded on `body` under
/// it added: an edge–edge overlap or a vertex on an edge. Its other
/// findings are not records' (on the union, arm 2's refusal to place two
/// curved solids within reach).
fn completed(what: &str, body: &Body<f64>, held: &ContactRecords) -> ContactRecords {
    let Err(found) = validate_pseudomanifold(body, held, tol()) else {
        return held.clone();
    };
    let named = found.iter().filter_map(|e| match e {
        ValidationError::UnrecordedContact { contact, .. } => Some(match *contact {
            CensusContact::EdgeEdgeOverlap { a, b } => (Cell::Edge(a), Cell::Edge(b)),
            CensusContact::VertexOnEdge { vertex, edge } => {
                (Cell::Vertex(vertex), Cell::Edge(edge))
            }
            ref other => panic!("{what}: only the touch stands unrecorded, got {other:?}"),
        }),
        _ => None,
    });
    let mut all = held.clone();
    all.extend(
        topo::test_support::records(body, named.collect::<Vec<_>>())
            .rows()
            .iter()
            .cloned(),
    );
    all
}

/// Whether `records` holds a record of two edges on the pinch's circle.
fn records_the_circle(body: &Body<f64>, records: &ContactRecords) -> bool {
    records.rows().iter().any(|row| {
        matches!(row.record.cells(), [Cell::Edge(a), Cell::Edge(b)]
            if on_the_circle(body, a) && on_the_circle(body, b))
    })
}

/// **The union finishes with its circle's sides read.** Each solid's
/// material lies on its own side of the circle. With the union's records
/// completed by what tier 3′ names (the union records the vertices on
/// the circle and not the circle's two edges), the gate confirms the
/// record of the two circle edges and reads their wedges disjoint. Red
/// if the gate reads a right-side curved overlap as overlapping.
#[test]
fn the_curved_pinch_finishes_with_its_sides_read_disjoint() {
    for turn in TURNS {
        let what = format!("turned {turn}°");
        let (u, body) = pinch(turn);
        let records = completed(&what, &body, u.records());
        assert!(
            records_the_circle(&body, &records),
            "{what}: the circle's overlap is recorded: {records:?}"
        );
        let again = topo::finish(topo::Built::of(body).recording(records), tol());
        assert!(
            again.is_ok(),
            "{what}: the union finishes with the circle recorded: {:?}",
            again.map(drop)
        );
    }
}

/// **The pinch grafted reversed as a cavity, recorded, refuses at the
/// gate.** The void door reverts the pinch by structure alone, so each
/// circle edge bounds the turn less its own wedge and the two wedges
/// overlap. With every contact tier 3′ names recorded, the gate confirms
/// the circle's record and refuses its wedges,
/// `CoincidentWedgesOverlap` naming the two circle edges. Red if the
/// gate's edge–edge confirm reads no sides of a curved pair.
#[test]
fn the_curved_pinch_grafted_reversed_and_recorded_refuses_at_the_gate() {
    for turn in TURNS {
        let what = format!("turned {turn}°");
        let (_, pinch) = pinch(turn);
        let mut dst =
            sweep::test_support::brick::<f64>((-3.0, 3.0), (-1.0, 3.0), (-3.0, 3.0), tol());
        let (solid, _) = dst.solids().next().unwrap();
        let evidence = topo::VoidEvidence {
            shells: pinch
                .shells()
                .map(|(s, _)| (s, topo::VoidContainment::Probed(topo::SolidContainment::In)))
                .collect(),
        };
        let solids = vec![solid; pinch.solids().count()];
        topo::insert_voids(&mut dst, &solids, pinch, &evidence)
            .unwrap_or_else(|e| panic!("{what}: the void door: {e:?}"));
        let records = completed(&what, &dst, &ContactRecords::default());
        assert!(
            records_the_circle(&dst, &records),
            "{what}: the circle's overlap is recorded: {records:?}"
        );
        let refusal = topo::finish(topo::Built::of(dst.clone()).recording(records), tol())
            .map(|done| done.bar())
            .expect_err(&format!("{what}: the gate refuses the circle's wedges"));
        let [ValidationError::CoincidentWedgesOverlap { edges: [a, b], .. }] = refusal.as_slice()
        else {
            panic!("{what}: only the circle's wedges refuse at the gate, got {refusal:?}");
        };
        assert!(
            a != b && on_the_circle(&dst, *a) && on_the_circle(&dst, *b),
            "{what}: two edges on the circle, {a:?} and {b:?}"
        );
    }
}
