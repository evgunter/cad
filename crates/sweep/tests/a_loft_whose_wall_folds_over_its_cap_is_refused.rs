//! **A loft whose wall is folded back over its cap along part of their edge is
//! refused.** Three square sections, at degree 2, with the middle one so low that
//! the walls leave the first section in its own plane: there each wall is flush
//! with the cap. One side of the middle section reaches inside the square at one of
//! its ends, so that wall starts out over the cap along the last part of the edge
//! and away from it along the rest.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::stacked_at;
use sweep::{LoftError, LoftMatch, Section, loft_body, loft_parameters};
use topo::ValidationError;

fn quad(corners: [(f64, f64); 4]) -> Section {
    vec![ProfileLoop::polygon(
        corners.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// The loft of height 1 whose middle section is a corner `inside` the square,
/// beside the others outside it by 0.2.
fn lofted(inside: f64) -> Result<(), LoftError> {
    let square = || quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    let middle = quad([(-1.2, -1.2), (1.2, -1.0 + inside), (1.2, 1.2), (-1.2, 1.2)]);
    let sections = [square(), middle, square()];
    let tol = Tol::witness();
    // The walls' heights are the parabola through 0, the middle's height and 1,
    // and level at the first section where that is the square of its parameter.
    let mut low = 0.25;
    for _ in 0..200 {
        let places = stacked_at(&[0.0, low, 1.0]);
        let params = loft_parameters(&sections, &places, &LoftMatch::InOrder, 2, tol).unwrap();
        low = params[1] * params[1];
    }
    let places = stacked_at(&[0.0, low, 1.0]);
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 2, tol).map(|_| ())
}

#[test]
fn a_loft_whose_wall_folds_over_its_cap_is_refused() {
    for inside in [0.001, 0.004, 0.006, 0.02] {
        let got = lofted(inside);
        let folds = |finding: &ValidationError| {
            matches!(
                finding,
                ValidationError::MixedDihedral {
                    stations: geom_brep::MixedStations::Fold { .. },
                    ..
                }
            )
        };
        assert!(
            matches!(&got, Err(LoftError::NotFinished { findings })
                if findings.as_slice().iter().all(folds)),
            "{inside} inside: {got:?}"
        );
    }
    let outside = lofted(-0.2);
    assert!(
        outside.is_ok(),
        "the middle section all outside: {outside:?}"
    );
}
