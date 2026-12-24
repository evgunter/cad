//! **An embedding question reads a spline edge's chart image off what its
//! row holds** ([`geom_brep::HeldRow`]): counted, not timed.
#![allow(clippy::expect_used)]

use geom_core::spline::restrictions;
use geom_core::{Band, Tol};

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::injective::kept::rows::uncompared;
use crate::test_support_fixtures::two_cubes_on_one_spline_edge;

/// A unit cube with one vertical edge carried as a spline, asked the
/// question: embedded, at 10,848 restrictions. Both faces on the edge are
/// planes. Each derives its image of the edge once
/// ([`crate::injective::PlaneImage`]), and each cell is presented once while
/// its pairs read it ([`crate::injective::kept::KeptCells`]). With the image
/// derived for each presentation it takes 25,888, with each cell presented
/// for each pair 13,528, with both 32,728; the bound stands under each. The
/// edge's cover is 272 more of any of these when it is taken again for each
/// point, too few for this bound to see: `cell_region`'s
/// `a_lifted_boundary_reads_its_spline_edge_once` holds that. A
/// restriction is one channel cut to one range, those that a certified
/// composite cuts counted too ([`restrictions`]): the question takes none
/// of those.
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
        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
    };
    let (taken, report) =
        restrictions::taken_by(|| uncompared(|| embedded(&of, faces, band, budgets)));
    assert_eq!(report.verdict, Embedding::Embedded);
    assert!(taken <= 12_000, "{taken} restrictions");
}
