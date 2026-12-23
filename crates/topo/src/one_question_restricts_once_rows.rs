//! **An embedding question takes a spline edge's cover once for each lift
//! of a face it bounds, not once a cell** ([`geom::Curve3::with_span_memo`]): counted, not timed.
#![allow(clippy::expect_used)]

use geom_core::spline::restrictions;
use geom_core::{Band, Tol};

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::two_cubes_on_one_spline_edge;

/// A unit cube with one vertical edge carried as a spline, asked the
/// question: embedded, at 32,600 restrictions, where taking the edge's
/// cover again for each point asked of it takes 53,040. The rest are a
/// plane face's image of the edge, derived again for each presentation
/// (`work/embed/a-plane-faces-image-of-a-curved-edge-is-derived-again-at-every-presentation.md`),
/// so a fix there lowers the bound.
#[test]
fn a_cube_with_a_spline_edge_is_asked_off_one_reading_of_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let (body, _) = two_cubes_on_one_spline_edge(tol);
    let (solid, _) = body.solids().next().expect("a solid");
    let faces = body.faces_of_solid(solid).expect("its faces");
    let of = crate::geometric(&body, tol).expect("tier 3 passes the cubes");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let (taken, report) = restrictions::taken_by(|| embedded(&of, faces, band, budgets));
    println!("RW cube {taken}");
    assert_eq!(report.verdict, Embedding::Embedded);
    assert!(taken <= 34_000, "{taken} restrictions");
}
