//! **An embedding question restricts a spline edge's net a bounded number
//! of times, however many cells it reads.** The edge's cover and its chart
//! image's pieces do not move with the cell, so each is read once a
//! question ([`geom::Curve3::with_span_memo`], [`geom_brep::HeldRow`]).
#![allow(clippy::expect_used)]

use geom_core::spline::blossom::restrictions;
use geom_core::{Band, Tol};

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::two_cubes_on_one_spline_edge;

/// A unit cube with one vertical edge carried as a spline, asked the
/// question: embedded, and the count of restrictions it takes under a
/// bound that one restriction a cell for any of the held readings
/// passes. Red with the stops' carriers lifted with no memo, with the
/// cover taken again for each point, and with the rows holding nothing.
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
    println!("{taken} restrictions, {:?}", report.receipt);
    assert_eq!(report.verdict, Embedding::Embedded);
    assert!(taken < 10, "{taken} restrictions");
}
