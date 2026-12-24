//! **A tangent profile typed to nine decimals sweeps to a body whose
//! edges are stored as tier 3 reads them**, and joins a block. A line
//! runs into an arc it is drawn tangent to, the sketch is turned by an
//! odd angle, and every corner is then rounded to `1e-9`. Over a short
//! line the rounding turns the joint by several `1e-8`, more than the
//! arc's radius resolves and less than the line's own width does. So the
//! two walls part inside the band, and the edge between them is a
//! tangency.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{EdgeDescription, WedgeVerdict};
use geom_core::{Arc2, Band, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, validate_geometric};

/// The line `l` long, the arc of radius `r` through `s` radians, and two
/// lines home, turned by `turn` and typed to `decimals`. The arc keeps
/// its radius and runs through its typed ends.
fn typed(l: f64, r: f64, s: f64, turn: f64, decimals: i32) -> Profile<f64> {
    let corners = [
        (0.0, 0.0),
        (0.0, l),
        (r * s.cos() - r, l + r * s.sin()),
        (r * s.cos() - r - 0.3, 0.0),
    ]
    .map(|(x, y): (f64, f64)| {
        let (sin, cos) = turn.sin_cos();
        let places = 10_f64.powi(decimals);
        let to = |v: f64| (v * places).round() / places;
        Point2::new(to(x * cos - y * sin), to(x * sin + y * cos))
    });
    let [a, p, q, z] = corners;
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let chord = dx.hypot(dy);
    let off = (r * r - chord * chord / 4.0).sqrt();
    let arc = Arc2 {
        centre: Point2::new(
            f64::midpoint(p.x, q.x) - dy / chord * off,
            f64::midpoint(p.y, q.y) + dx / chord * off,
        ),
        radius: r,
        sweep: 2.0 * (chord / 2.0 / r).asin(),
    };
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (a, Segment::Line),
            (p, Segment::Arc(arc)),
            (q, Segment::Line),
            (z, Segment::Line),
        ])],
    )
}

fn swept(profile: &Profile<f64>, what: &str, tol: Tol) -> AtRestBody<f64> {
    let valid = profile
        .validate(tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let along = Extrusion::Distance {
        depth: 0.5,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&valid, along, tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .body;
    topo::test_support::finished(what, (*body).clone(), tol)
}

/// Line lengths, radii, sweeps and turns of an ordinary sketch in metres,
/// each a joint the rounding turns past what its radius resolves.
const SKETCHES: [[f64; 4]; 4] = [
    [0.02, 0.2, 0.3, 0.3],
    [0.02, 1.0, 1.2, 1.1],
    [0.05, 1.0, 0.3, 1.1],
    [0.05, 5.0, 1.2, 0.3],
];

fn at_the_witness_band(tol: Tol) -> bool {
    // Nine decimals are typed against a band of 1e-9: at a finer one the
    // sketch is not tangent, and at a coarser one nothing is asked.
    tol.eps() == 1e-9
}

/// Red if a door stores an edge under a class that tier 3 does not read
/// there.
#[test]
fn every_edge_is_stored_as_tier_3_reads_it() {
    let tol = Tol::witness();
    if !at_the_witness_band(tol) {
        return test_utils::vacuity::stood_down("nine decimals", "typed against a band of 1e-9");
    }
    let band = Band::linear(tol).unwrap();
    for [l, r, s, turn] in SKETCHES {
        let what = format!("line {l}, radius {r}, sweep {s}, turned {turn}");
        let body = swept(&typed(l, r, s, turn, 9), &what, tol);
        let mut touches = 0;
        for (edge, _) in body.edges() {
            let stored = body.edge(edge).unwrap().certified().unwrap();
            let corner = matches!(stored.description(), EdgeDescription::Intersection { .. });
            let read = topo::edge_wedge(&body, edge, band);
            assert_eq!(
                corner,
                matches!(read, Some(WedgeVerdict::Crease { .. })),
                "{what}: {:?} against {read:?}",
                stored.description()
            );
            touches += usize::from(!corner);
        }
        assert!(touches >= 1, "{what}: the joint is a tangency");
        validate_geometric(&body, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    }
}

/// A block under the profile's foot joins it in both orders.
#[test]
#[ignore = "red: block ∪ profile refuses GraftRecertify (work/lever/two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face.md)"]
fn a_block_joins_it_in_either_order() {
    let tol = Tol::witness();
    if !at_the_witness_band(tol) {
        return test_utils::vacuity::stood_down("nine decimals", "typed against a band of 1e-9");
    }
    let block = topo::test_support::finished(
        "the block",
        topo::test_support::brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (-1.0, 0.0), tol),
        tol,
    );
    for [l, r, s, turn] in SKETCHES {
        let what = format!("line {l}, radius {r}, sweep {s}, turned {turn}");
        let body = swept(&typed(l, r, s, turn, 9), &what, tol);
        for (order, union) in [
            ("profile ∪ block", topo::union(&body, &block, tol)),
            ("block ∪ profile", topo::union(&block, &body, tol)),
        ] {
            let union = union.unwrap_or_else(|e| panic!("{what}, {order}: {e:?}"));
            let joined = union.body().expect("a union of two bodies is a body");
            validate_geometric(&joined.body, tol)
                .unwrap_or_else(|e| panic!("{what}, {order}: {e:?}"));
        }
    }
}

/// **An ordinary sketch typed to six decimals sweeps to a body.** Its
/// joint is off tangent by about 1e-6: far past the band over either
/// face, though the two carriers cross again inside it.
#[test]
#[ignore = "red: the extrude refuses SliverJoin, where the tree without the parting meter builds a valid body"]
fn a_sketch_typed_to_six_decimals_sweeps() {
    let tol = Tol::witness();
    if !at_the_witness_band(tol) {
        return test_utils::vacuity::stood_down("six decimals", "typed against a band of 1e-9");
    }
    for [l, r, s, turn] in [[1.0, 1.0, 1.2, 0.3], [0.2, 0.2, 1.2, 0.7]] {
        let what = format!("line {l}, radius {r}, sweep {s}, turned {turn}");
        let body = swept(&typed(l, r, s, turn, 6), &what, tol);
        validate_geometric(&body, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    }
}
