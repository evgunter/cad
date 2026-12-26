//! **Two parts of a torus cut by a plane, assembled again**
//! ([`topo::finish_assembled`], [`topo::validate_pseudomanifold`]). The cut's
//! rims are splines between a torus wall and a plane, and the parts mate
//! along them. Each rim's two wedges of material are read about the
//! direction its faces give (`topo`'s `curved_edge_at`), and the two parts
//! rest there. The overlap that such a reading must find is
//! `topo`'s `two_solids_that_meet_along_a_spline_edge_are_read_there`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::germ_plane_torus_frame::{donut, half_space};
use geom::Curve3;
use geom_core::{Point3, Tol, Vec3};
use topo::{
    AtRestBody, BooleanResult, Cell, CensusContact, ContactRecords, EntityId, ValidationError,
    validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The donut's part on each side of a plane tilted off its axis.
fn parts() -> [AtRestBody<f64>; 2] {
    let (t, p) = (
        donut(),
        half_space(Point3::new(0.0, 0.1, 0.0), Vec3::new(1.0, 0.3, 0.2)),
    );
    [
        topo::intersect(&t, &p, tol()),
        topo::subtract(&t, &p, tol()),
    ]
    .map(|cut| match cut.expect("the plane cuts the donut") {
        BooleanResult::Body(part) => part.body,
        BooleanResult::Empty => panic!("a part on each side"),
    })
}

/// `arrivals` in one body, read by the census with every touch it names
/// between vertices and edges stated: the spline edges it names running
/// together, and what it still finds past the pairs that it leaves open: a
/// face of each part, one of them curved, or the two parts.
fn assembled(arrivals: [&AtRestBody<f64>; 2]) -> (usize, Vec<ValidationError>) {
    let mut joined = topo::Assembled::<f64>::new();
    for arrival in arrivals {
        joined.graft_finished(arrival, None, tol()).unwrap();
    }
    let read = topo::finish_assembled(joined, tol()).expect("tier 3");
    eprintln!("FIRST {:#?}", read.findings);
    let on_spline = |e| {
        let edge = read.body.edge(e).unwrap().certified().unwrap();
        matches!(edge.carrier(), Curve3::Nurbs(_) | Curve3::Periodic(_))
    };
    let mut rims = 0;
    let mut pairs = Vec::new();
    for found in &read.findings {
        let ValidationError::UnrecordedContact { contact, .. } = found else {
            continue;
        };
        match *contact {
            CensusContact::EdgeEdgeOverlap { a, b } => {
                rims += usize::from(on_spline(a) && on_spline(b));
                pairs.push((Cell::Edge(a), Cell::Edge(b)));
            }
            CensusContact::VertexVertex { a, b } => pairs.push((Cell::Vertex(a), Cell::Vertex(b))),
            _ => {}
        }
    }
    let stated: ContactRecords = topo::test_support::records(&read.body, pairs);
    let mut found = validate_pseudomanifold(&read.body, &stated, tol())
        .err()
        .unwrap_or_default();
    let curved = |f| {
        let surface = read.body.face(f).unwrap().surface();
        !matches!(surface, Ok(geom::Surface::Plane { .. }))
    };
    let part = |f| read.body.solid_of_face(f).unwrap();
    found.retain(|f| {
        let ValidationError::CensusUndecidable { a, b, reason, .. } = *f else {
            return true;
        };
        let left_open = match (a, b) {
            (EntityId::Face(a), EntityId::Face(b)) => {
                part(a) != part(b) && (curved(a) || curved(b))
            }
            (EntityId::Solid(a), EntityId::Solid(b)) => a != b,
            _ => false,
        };
        !(left_open && reason == topo::Undecidable::MayOverlap)
    });
    (rims, found)
}

/// The two parts, their touches stated, are found to do nothing but touch.
#[test]
fn the_two_parts_rest_along_their_spline_rims() {
    let [here, there] = parts();
    assert_eq!(assembled([&here, &there]), (4, vec![]));
}
