//! **A cap a fillet band carves is read, not kept.** A fillet of radius
//! 0.1 on a unit cube's edge along x at y = z = 0 ends on the faces
//! x = 0 and x = 1 and carves a corner off each. The blend keeps each
//! cap's key, but its boundary is other edges now, so a record on it
//! goes to the census's confirm rather than landing unread. A
//! bookkeeping record (the far corner (0, 1, 1) against the cap x = 1,
//! no touch) is read, and never lands. The fillet's lineage names the corner
//! that it cut off the cap, and this carry is handed no body to read that
//! corner in, so it refuses the record as unread. The blend's own carry has
//! the body. Red on the lineage that called a carved cap kept: the record then
//! landed. The record goes to the carry through the fillet's lineage, since a
//! finish handed a record with no touch behind it refuses it stale.
//!
//! A body touching a cap inside the carved corner, the record that
//! would land false, is refused before any carry: a tilted cube balanced
//! on its corner at (1, 0.01, 0.01) makes the battery refuse
//! `FaceClearance` on that cube's face.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cavity::edges_with_corners;
use geom_core::{Point3, Tol};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{brick, finished};
use topo::{Body, Cell, FaceKey, Surface};

fn tol() -> Tol {
    Tol::witness()
}

fn cap(body: &Body<f64>) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. })
                    if frame.axis().x.abs() == 1.0 && frame.origin().x == 1.0
            )
        })
        .map(|(k, _)| k)
        .unwrap()
}

#[test]
fn a_record_on_a_cap_a_band_carves_is_read() {
    let cube = finished(
        "cube",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-9;
    let found = edges_with_corners(&cube, |c| {
        near(c, Point3::new(0.0, 0.0, 0.0)) || near(c, Point3::new(1.0, 0.0, 0.0))
    });
    let [edge] = found[..] else {
        panic!("{found:?}")
    };
    let far = cube
        .vertex_points()
        .find(|(_, p)| near(*p, Point3::new(0.0, 1.0, 1.0)))
        .map(|(k, _)| k)
        .unwrap();
    let record: topo::ContactRecords = [topo::Cited::new(
        topo::Contact::new(&cube, Cell::Vertex(far), Cell::Face(cap(&cube))).unwrap(),
        topo::Cites::decided(0),
    )]
    .into_iter()
    .collect();
    let refused = topo::finish(
        topo::Built::of(topo::Body::clone(&cube)).recording(record.clone()),
        tol(),
    )
    .expect_err("a finish reads every record it is handed");
    assert!(
        matches!(
            refused.as_slice(),
            [topo::ValidationError::StaleContactDeclaration { .. }]
        ),
        "the record with no touch behind it is stale: {refused:?}"
    );
    let out = fillet_edges(&cube, &[edge], 0.1, tol()).expect("the fillet builds");
    let carried = record.carried_through(
        0,
        &out.lineage(),
        &out.body,
        geom_core::Band::linear(tol()).unwrap(),
        Some(topo::RegionLane::certified()),
    );
    assert!(
        matches!(
            carried,
            Err(topo::CarryRefusal::Unread {
                record: 0,
                cells: [Cell::Vertex(_), Cell::Face(_)] | [Cell::Face(_), Cell::Vertex(_)],
            })
        ),
        "the record on the carved cap is read, and does not land: {carried:?}"
    );
}
