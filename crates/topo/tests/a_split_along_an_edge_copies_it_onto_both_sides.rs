//! **A split along an edge whose faces leave to opposite sides copies it
//! onto both, and a record citing it lands on each.**
//!
//! The unit cube cut along the diagonal plane `x = y`, through its two
//! vertical edges there: each edge's two faces leave to opposite sides,
//! so one side keeps it and the join mints a copy of it on the other
//! (`SplitNaming::edge_copies`). The lineage holds each edge by itself
//! and its copy, one on each side.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::{Cell, Cited, Cites, Contact, ContactRecords, SplitPart, split};

/// **A record citing both vertical edges in the plane lands on each
/// side**, on the edge one side keeps and the copy the other holds,
/// unread. Red where the lineage names no edge copy: the record lands on
/// the side that keeps the edges alone.
#[test]
fn a_record_citing_an_edge_in_the_plane_lands_on_each_side() {
    let tol = Tol::witness();
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let mut body = topo::Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| Point3::new(x, y, z),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let cube = finished("the unit cube", body, tol);
    let at = |x: f64, y: f64| {
        let p = Point3::new(x, y, 0.0);
        let q = Point3::new(x, y, 1.0);
        cube.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (a, b) = cube.edge_vertices(e).unwrap();
                let [a, b] =
                    [a, b].map(|v| cube.get_point(cube.get_vertex(v).unwrap().point).unwrap());
                (a.distance(p) < 1e-12 && b.distance(q) < 1e-12)
                    || (a.distance(q) < 1e-12 && b.distance(p) < 1e-12)
            })
            .unwrap_or_else(|| panic!("the vertical edge at ({x}, {y})"))
    };
    let (near, far) = (at(0.0, 0.0), at(1.0, 1.0));
    let record: ContactRecords = [Cited::new(
        Contact::new(&cube, Cell::Edge(near), Cell::Edge(far)).unwrap(),
        Cites::decided(0),
    )]
    .into_iter()
    .collect();
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, -1.0, 0.0), tol);
    let r = split(&cube, &plane, tol).unwrap();
    let lineage = r.lineage();
    let band = geom_core::Band::linear(tol).unwrap();
    for (what, side) in [("above", &r.above), ("below", &r.below)] {
        let SplitPart::Body(body) = side else {
            panic!("{what}: a side is empty");
        };
        for edge in [near, far] {
            let held: Vec<Cell> = lineage
                .images(Cell::Edge(edge))
                .into_iter()
                .filter(|&c| matches!(c, Cell::Edge(e) if body.get_edge(e).is_some()))
                .collect();
            assert_eq!(held.len(), 1, "{what}: one image of {edge:?}, {held:?}");
        }
        let carried = record
            .carried_through(0, &lineage, body, band, Some(topo::RegionLane::certified()))
            .unwrap_or_else(|e| panic!("{what}: the carry refuses {e:?}"));
        assert_eq!(carried.len(), 1, "{what}: the record lands once");
    }
}
