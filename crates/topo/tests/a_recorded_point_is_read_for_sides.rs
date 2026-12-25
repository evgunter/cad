//! probe
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use geom_core::{Point3, Tol};
use topo::test_support::meeting::{Pose, posed_box, posed_pyramid};
use topo::{AtRestBody, Body, Cell, CensusContact, ContactRecords, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

type V = [f64; 3];

fn tet(mut v: [V; 4], pose: &Pose) -> AtRestBody<f64> {
    let d = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let [a, b, c] = [d(v[1], v[0]), d(v[2], v[0]), d(v[3], v[0])];
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    if det < 0.0 {
        v.swap(0, 1);
    }
    posed_pyramid(&v[..3], v[3], pose, tol())
}

fn block(half: f64, pose: &Pose) -> AtRestBody<f64> {
    posed_box("block", [(-half, half); 3], pose, tol())
}

fn two(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    let mut j = topo::Assembled::<f64>::new();
    j.graft_finished(a, None, tol()).unwrap();
    j.graft_finished(b, None, tol()).unwrap();
    Body::clone(j.body())
}

fn voids(host: &AtRestBody<f64>, parts: &[&AtRestBody<f64>]) -> Body<f64> {
    let mut body = Body::clone(host);
    let s = body.solids().next().unwrap().0;
    for p in parts {
        body = topo::test_support::grafted_reverted_unrefused(&body, s, p);
    }
    body
}

fn records_of(body: &Body<f64>, found: &[ValidationError]) -> ContactRecords {
    topo::test_support::records(
        body,
        found.iter().filter_map(|e| {
            let ValidationError::UnrecordedContact { contact, .. } = e else {
                return None;
            };
            Some(match *contact {
                CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                CensusContact::VertexOnFace { vertex, face } => {
                    (Cell::Vertex(vertex), Cell::Face(face))
                }
                CensusContact::VertexOnEdge { vertex, edge } => {
                    (Cell::Vertex(vertex), Cell::Edge(edge))
                }
                CensusContact::EdgeFaceOverlap { edge, face } => {
                    (Cell::Edge(edge), Cell::Face(face))
                }
                CensusContact::EdgeEdgeOverlap { a, b }
                | CensusContact::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                _ => return None,
            })
        }),
    )
}

fn show(what: &str, body: &Body<f64>) {
    let first = topo::validate_pseudomanifold(body, &ContactRecords::default(), tol())
        .err()
        .unwrap_or_default();
    let records = records_of(body, &first);
    let kinds: Vec<String> = records
        .rows()
        .iter()
        .map(|r| format!("{:?}", r.record.cells()))
        .collect();
    let census = topo::validate_pseudomanifold(body, &records, tol());
    let gate =
        topo::finish(topo::Built::of(Body::clone(body)).recording(records), tol()).map(|d| d.bar());
    println!(
        "== {what}\n  found {} recorded {kinds:?}\n  census {census:?}\n  gate {gate:?}",
        first.len()
    );
}

const S1: [V; 4] = [
    [1.0, 1.0, 1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
];
const S2: [V; 4] = [
    [-1.0, -1.0, -1.0],
    [-1.0, 1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, -1.0],
];
const P: [V; 4] = [
    [0.0, 0.0, 0.0],
    [4.0, 1.0, 1.0],
    [4.0, -1.0, -1.0],
    [-10.0, 5.0, -1.0],
];
const Q: [V; 4] = [
    [2.0, 0.0, 0.0],
    [-2.0, 2.0, 0.0],
    [-2.0, -2.0, 0.0],
    [8.0, 1.0, 2.0],
];

/// A corner at the origin's tetrahedron.
fn corner(o: V, a: V, b: V, c: V) -> [V; 4] {
    let at = |d: V| [o[0] + d[0], o[1] + d[1], o[2] + d[2]];
    [o, at(a), at(b), at(c)]
}

#[test]
fn probe() {
    let pose = Pose::rest();
    let oct = corner([0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]);
    let vin = corner([0.0; 3], [3.0, 0.4, 0.4], [0.4, 3.0, 0.4], [0.4, 0.4, 3.0]);
    let vout = corner(
        [0.0; 3],
        [-3.0, -0.4, -0.4],
        [-0.4, -3.0, -0.4],
        [-0.4, -0.4, -3.0],
    );
    let e_in = corner(
        [1.0, 0.0, 0.0],
        [0.3, 3.0, 0.4],
        [-0.3, 0.4, 3.0],
        [0.1, 3.0, 3.0],
    );
    let e_out = corner(
        [1.0, 0.0, 0.0],
        [0.3, -3.0, -0.4],
        [-0.3, -0.4, -3.0],
        [0.1, -3.0, -3.0],
    );
    let f_in = corner(
        [0.4, 0.4, 0.0],
        [0.3, 0.0, 3.0],
        [-0.3, 0.3, 3.0],
        [-0.1, -0.3, 3.0],
    );
    let f_out = corner(
        [0.4, 0.4, 0.0],
        [0.3, 0.0, -3.0],
        [-0.3, 0.3, -3.0],
        [-0.1, -0.3, -3.0],
    );
    // Two edges crossing at one point: over the octant tet's edge along x at y=z=0.
    let x_out: [V; 4] = [
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
        [0.8, -2.0, -2.0],
        [1.2, -2.0, -2.0],
    ];
    let rows: Vec<(&str, [V; 4], [V; 4])> = vec![
        ("stella", S1, S2),
        ("vf crossing tets", P, Q),
        ("vv in", oct, vin),
        ("vv out", oct, vout),
        ("ve in", oct, e_in),
        ("ve out", oct, e_out),
        ("vf in", oct, f_in),
        ("vf out", oct, f_out),
        ("ee out", oct, x_out),
    ];
    for (what, a, b) in rows {
        let (a, b) = (tet(a, &pose), tet(b, &pose));
        show(&format!("{what}, two solids"), &two(&a, &b));
        show(
            &format!("{what}, one solid's voids"),
            &voids(&block(20.0, &pose), &[&a, &b]),
        );
    }
    panic!("probe output above");
}
