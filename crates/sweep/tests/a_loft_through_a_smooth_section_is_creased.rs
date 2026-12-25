//! **A loft through a section whose joint is smooth, between sections with
//! corners there, is creased along that seam** (`crates/geom-brep/README.md`,
//! C7): its walls lie flat to each other at the one point where the seam
//! meets the smooth section, and part to one side on both sides of it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::stacked_at;
use sweep::{LoftMatch, loft_body};

/// The square of side 2 about the origin, from its lower-left corner.
fn square() -> Vec<ProfileLoop<f64>> {
    vec![ProfileLoop::polygon(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| Point2::new(x, y)),
    )]
}

/// The circle of radius `r` about the origin, as four quarter turns whose
/// joints lie on the square's diagonals.
fn circle(r: f64) -> Vec<ProfileLoop<f64>> {
    let c = r / 2.0_f64.sqrt();
    let quarter = 2.0_f64.sqrt() - 1.0;
    vec![bulge_loop(
        [(-c, -c), (c, -c), (c, c), (-c, c)]
            .map(|(x, y)| (Point2::new(x, y), quarter))
            .to_vec(),
    )]
}

/// **A square lofted to a circle and back to a square is at rest.** Along
/// each of its four seams the sine of the dihedral falls from 0.97 to zero at
/// the circle and rises again, on the same side: a crease, whose faces are not
/// folded where they lie flat, so tier 3 passes it. Red where a point at
/// which the faces lie flat refutes the crease beside it.
#[test]
fn a_square_lofted_to_a_circle_and_back_is_at_rest() {
    let tol = Tol::witness();
    for r in [0.5, 1.0, 1.3] {
        let lofted = loft_body::<f64>(
            &[square(), circle(r), square()],
            &stacked_at(&[0.0, 1.0, 2.0]),
            &LoftMatch::InOrder,
            2,
            tol,
        )
        .unwrap_or_else(|e| panic!("radius {r}: {e:?}"));
        assert_eq!(
            topo::validate_geometric(&lofted.body, tol),
            Ok(()),
            "radius {r}: tier 3"
        );
    }
}
