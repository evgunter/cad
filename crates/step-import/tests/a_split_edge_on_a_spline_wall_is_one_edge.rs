//! **A straight edge between a plane and a B-spline wall, stated in the
//! file as two collinear edges, imports as one.**
//!
//! The solid is the tetrahedron of
//! `an_off_iso_line_on_a_spline_wall_imports_its_general_row`, the wall's
//! diagonal cut at a point nothing else meets. The import joins at its
//! finish, and reads the plane and the wall at that point on the wall's
//! own chart: the edge runs off-iso, so the point is placed there by the
//! edge's stored image.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

use crate::an_off_iso_line_on_a_spline_wall_imports_its_general_row::tetra_step_with;

/// The import's cells and certified volume.
fn imported(m: Option<f64>) -> ((usize, usize, usize), f64) {
    let tol = Tol::witness();
    let StepImport::Solid { body, .. } =
        import_step(&tetra_step_with(m), &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("cut at {m:?}, it imports: {e_at}", e_at = e.render()))
    else {
        panic!("the tetrahedron is a solid")
    };
    let cells = (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    );
    let measured =
        topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    (cells, measured.enclosure.volume)
}

#[test]
fn a_diagonal_cut_in_two_imports_as_one_edge() {
    let (cells, whole) = imported(None);
    assert_eq!(cells, (4, 6, 4));
    for m in [0.5, 0.3] {
        let (cut, volume) = imported(Some(m));
        assert_eq!(cut, cells, "cut at {m}");
        assert!((volume - whole).abs() <= 1e-9, "{volume} is {whole}");
    }
}
