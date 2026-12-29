//! **An embedding question reads a spline edge's chart image off what its
//! row holds** ([`geom_brep::HeldRow`]): counted, not timed.
#![allow(clippy::expect_used)]

use geom_core::spline::restrictions;
use geom_core::{Band, Tol};

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, Side, Which, embedded};
use crate::injective::kept::rows::uncompared;
use crate::test_support_fixtures::two_cubes_on_one_spline_edge;

/// A unit cube with one vertical edge carried as a spline, asked the
/// question: embedded, at 4,800 restrictions. Both faces on the edge are
/// planes. Each derives its image of the edge once
/// ([`crate::injective::PlaneImage`]), and the image keeps every range read of
/// it ([`geom_brep::HeldRow`]). With the image derived for each presentation
/// it takes 26,288, and with only the 64 pieces of its span kept 11,696; the
/// bound stands under each. A cell presented again for each pair
/// ([`crate::injective::kept::KeptCells`]) reads ranges the image holds, so it
/// adds none here: `a_question_presents_a_cell_once_for_the_pairs_that_read_it_again`
/// counts those. The edge's cover taken again for each point is too little for
/// this bound to see: `cell_region`'s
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
    };
    let (taken, report) =
        restrictions::taken_by(|| uncompared(|| embedded(&of, faces, band, budgets)));
    assert_eq!(report.verdict, Embedding::Embedded);
    assert!(taken <= 6_000, "{taken} restrictions");
}

/// **Two faces that share an edge read it by one lift**, each by its boundary
/// and by its stops: a unit cube with one edge a spline. Red where a window or
/// its stops lift an edge anew.
#[test]
fn faces_that_share_an_edge_read_it_by_one_lift() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let (body, _) = two_cubes_on_one_spline_edge(tol);
    let (solid, _) = body.solids().next().expect("a solid");
    let faces = body.faces_of_solid(solid).expect("its faces");
    let windows = Side { body: &body, faces }.windows(Which::First);
    let lifts = windows.expect("the cube's windows").lifts(band);
    assert_eq!(lifts.len(), 12, "a cube's edges");
    for (edge, of) in lifts {
        assert_eq!(
            of.len(),
            4,
            "{edge:?}: two faces, each its boundary's and its stop's"
        );
        assert!(of.iter().all(|lift| lift.is(&of[0])), "{edge:?}: one lift");
    }
}
