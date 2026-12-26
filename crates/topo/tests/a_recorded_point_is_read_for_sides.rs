//! **A recorded touch at a point is read for its sides.** A record of two
//! vertices, of a vertex on an edge or a face, and of two edges crossing says
//! that two cells meet there, and nothing of their materials. Each row holds
//! two tetrahedra meeting at points alone, as two solids and as two voids of
//! one block, with every touch the census names recorded.
//!
//! The census reads both. The gate reads one solid's points, and of two solids
//! only that they meet: a point tie between two solids is placed by a far
//! point of each (`crates/topo/README.md`, *Two solids are each outside the
//! other*), which it does not do yet
//! (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
#![allow(clippy::panic, clippy::unwrap_used)]

use geom_core::{CertifiedBounds, Interval, Tol};
use topo::test_support::meeting::{Pose, posed_pyramid_at, poses};
use topo::{
    AtRestBody, AtRestPolicy, Body, Cell, CensusContact, CertifiedPolicy, ContactRecords,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// A scalar both doors take.
trait Doors: CertifiedPolicy + CertifiedBounds + AtRestPolicy<Finished = AtRestBody<Self>> {}
impl<T: CertifiedPolicy + CertifiedBounds + AtRestPolicy<Finished = AtRestBody<T>>> Doors for T {}

type V = [f64; 3];

fn tet<T: Doors>(mut v: [V; 4], pose: &Pose) -> AtRestBody<T> {
    let d = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let [a, b, c] = [d(v[1], v[0]), d(v[2], v[0]), d(v[3], v[0])];
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    if det < 0.0 {
        v.swap(0, 1);
    }
    posed_pyramid_at::<T>(&v[..3], v[3], pose, tol())
}

fn two<T: Doors>(a: &AtRestBody<T>, b: &AtRestBody<T>) -> Body<T> {
    let mut j = topo::Assembled::<T>::new();
    j.graft_finished(a, None, tol()).unwrap();
    j.graft_finished(b, None, tol()).unwrap();
    Body::clone(j.body())
}

/// One solid: a tetrahedron about both, with the two as its voids.
fn voids<T: Doors>(pose: &Pose, parts: [&AtRestBody<T>; 2]) -> Body<T> {
    let r = 60.0;
    let host = [[r, r, r], [r, -r, -r], [-r, r, -r], [-r, -r, r]];
    let mut body = Body::clone(&tet::<T>(host, pose));
    let s = body.solids().next().unwrap().0;
    for p in parts {
        body = topo::test_support::grafted_reverted_unrefused(&body, s, p);
    }
    body
}

/// A record of each touch among `found`.
fn records_of<T: Doors>(body: &Body<T>, found: &[ValidationError]) -> ContactRecords {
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

/// What the census and the gate say of `body` with every touch recorded, and
/// how many records that is.
struct Read {
    census: Vec<ValidationError>,
    gate: Vec<ValidationError>,
    records: usize,
}

fn read<T: Doors>(body: &Body<T>) -> Read {
    let none = ContactRecords::default();
    let found = topo::validate_pseudomanifold(body, &none, tol()).err();
    let records = records_of(body, &found.unwrap_or_default());
    let n = records.rows().len();
    let census = topo::validate_pseudomanifold(body, &records, tol());
    let gate = topo::finish(topo::Built::of(Body::clone(body)).recording(records), tol());
    Read {
        census: census.err().unwrap_or_default(),
        gate: gate.err().map_or_else(Vec::new, |e| e.as_slice().to_vec()),
        records: n,
    }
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

/// The tetrahedron with a corner at `o` and its others at these from it.
fn corner(o: V, a: V, b: V, c: V) -> [V; 4] {
    let at = |d: V| [o[0] + d[0], o[1] + d[1], o[2] + d[2]];
    [o, at(a), at(b), at(c)]
}

/// How a row's two tetrahedra lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// Touching from outside.
    Rest,
    /// Overlapping, and nothing but the touches at points shows it.
    Hidden,
    /// Overlapping, with an edge through a face beside the touch, which the
    /// census finds unrecorded.
    Pierced,
}

/// What a pose is called, how it lies, its records, and its two tetrahedra.
type Row = (&'static str, Lie, usize, [V; 4], [V; 4]);

fn rows() -> Vec<Row> {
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
    vec![
        ("six crossing edges", Lie::Hidden, 6, S1, S2),
        ("four corners in faces", Lie::Hidden, 4, P, Q),
        ("a corner in a corner", Lie::Pierced, 1, oct, vin),
        ("a corner at a corner", Lie::Rest, 1, oct, vout),
        ("a corner through an edge", Lie::Pierced, 1, oct, e_in),
        ("a corner on an edge", Lie::Rest, 1, oct, e_out),
        ("a corner through a face", Lie::Pierced, 1, oct, f_in),
        ("a corner on a face", Lie::Rest, 1, oct, f_out),
        ("an edge across an edge", Lie::Rest, 1, oct, x_out),
    ]
}

fn every_row<T: Doors>(pose: &Pose) {
    let crosses = |found: &[ValidationError]| {
        let of = |e: &ValidationError| matches!(e, ValidationError::BoundaryCrossesItself { .. });
        found.iter().any(of)
    };
    let pierced = |e: &ValidationError| {
        let contact = match e {
            ValidationError::UnrecordedContact { contact, .. } => contact,
            _ => return false,
        };
        matches!(contact, CensusContact::EdgeFacePierce { .. })
    };
    for (what, lie, records, a, b) in rows() {
        let what = format!("{what}, {}", pose.label);
        let (a, b) = (tet::<T>(a, pose), tet::<T>(b, pose));

        let Read {
            census,
            gate,
            records: n,
        } = read(&two(&a, &b));
        assert_eq!(n, records, "{what}: the touches of two solids");
        match lie {
            Lie::Rest => assert!(census.is_empty(), "{what}: two solids at rest: {census:?}"),
            Lie::Hidden => assert!(
                matches!(census[..], [ValidationError::TouchInterference { .. }]),
                "{what}: two solids that overlap: {census:?}"
            ),
            Lie::Pierced => assert!(census.iter().any(pierced), "{what}: {census:?}"),
        }
        assert!(gate.is_empty(), "{what}: two solids at the gate: {gate:?}");

        let Read {
            census,
            gate,
            records: n,
        } = read(&voids(pose, [&a, &b]));
        assert_eq!(n, records, "{what}: the touches of one solid");
        if lie == Lie::Rest {
            assert!(census.is_empty(), "{what}: one solid at rest: {census:?}");
            assert!(gate.is_empty(), "{what}: one solid at the gate: {gate:?}");
        } else {
            assert!(crosses(&census), "{what}: one solid: {census:?}");
            assert!(crosses(&gate), "{what}: one solid at the gate: {gate:?}");
        }
    }
}

#[test]
fn touches_at_points_are_read_at_a_point_scalar() {
    for pose in poses() {
        every_row::<f64>(&pose);
    }
}

#[test]
fn touches_at_points_are_read_over_boxes() {
    every_row::<Interval>(&Pose::rest());
}
