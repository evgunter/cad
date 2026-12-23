//! **An edge is a crease where its faces part past the band over the
//! narrower one's run** (`crates/topo/README.md`, tier 3), read on whole
//! bodies through `validate_geometric`.
//!
//! The parting is the greatest of `sin θ·s − ½|κ_rel|·s²` over the
//! narrower face's run `R`: `sin θ·R` where nothing bends, `sin²θ/2|κ_rel|`
//! where a bend turns the faces back inside it. Each row states its own.

use geom_brep::EdgeDescriptionSpec;
use geom_core::{Point2, Point3, Tol};
use topo::construction::Construct as _;
use topo::{Body, EdgeKey, ValidationError};

/// A unit-high prism over straight walls, each edge stored as its faces'
/// intersection.
fn block(outline: &[(f64, f64)], tol: Tol) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let _ = topo::test_support::prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        |x, y, z| Point3::new(x, y, z),
        topo::test_support::FaceGeometry::Certified,
        tol,
    );
    topo::test_support::describe_as_intersections(&mut body, tol);
    body
}

/// The upright edge over `(x, y)`.
fn upright(body: &Body<f64>, (x, y): (f64, f64)) -> EdgeKey {
    let over = |v| {
        let p: Point3<f64> = topo::readback::vertex_point(body, v).unwrap();
        (p.x - x).hypot(p.y - y) < 1e-12
    };
    body.edges()
        .map(|(edge, _)| edge)
        .find(|&edge| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            over(a) && over(b)
        })
        .expect("an upright edge over the point")
}

/// The edges a verdict's findings name.
fn named(verdict: Result<(), Vec<ValidationError>>, edge: EdgeKey) -> bool {
    verdict
        .expect_err("a finding")
        .iter()
        .any(|finding| format!("{finding:?}").contains(&format!("{edge:?}")))
}

/// **A strip inside the band is no crease.** A wall `1e-7` wide beside a
/// unit one, at `sin θ = 5e-5`: they part by `5e-12` over the strip.
/// Over the unit wall they would part by `5e-5`.
#[test]
fn a_strip_within_the_band_of_its_neighbours_plane_is_no_crease() {
    let tol = Tol::witness();
    let (width, slope) = (1e-7, 5e-5);
    let body = block(
        &[
            (-1.0, 0.0),
            (0.0, 0.0),
            (width, width * slope),
            (width, 1.0),
            (-1.0, 1.0),
        ],
        tol,
    );
    let edge = upright(&body, (0.0, 0.0));
    assert!(named(topo::validate_geometric(&body, tol), edge));
}

/// The strip at an angle its width shows, `sin θ = 0.5`, and one a
/// millimetre wide at `1e-4`, part past the band, `4.5e-8` and `1e-7`:
/// each is a crease of a valid body.
#[test]
fn a_strip_that_parts_past_the_band_is_a_crease() {
    let tol = Tol::witness();
    for (width, slope) in [(1e-7, 0.5), (1e-3, 1e-4)] {
        let body = block(
            &[
                (-1.0, 0.0),
                (0.0, 0.0),
                (width, width * slope),
                (width, 1.0),
                (-1.0, 1.0),
            ],
            tol,
        );
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    }
}
