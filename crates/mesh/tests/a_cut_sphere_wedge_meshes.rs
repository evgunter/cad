//! **A sphere wedge cut off-iso meshes on the chart lane, and its
//! lattice takes the least column count that clears #678's shape.**
//!
//! `sphere_wedge(θ)` cut by the plane `x = 0.8` (a brick through
//! `boolean_op_with(Intersect, …)`) keeps both poles on a sphere face
//! whose cut is no iso line, so the face goes to the chart lane with a
//! pole side across its whole `u` box. At the three cells marked below
//! the step bound asks for two columns, which leaves one column on the
//! pole side; three clear it, and the sphere face's triangle count is
//! the one three columns give. A lattice that doubled to four columns
//! there lays 36, 24 and 26 triangles. Every cell passes the acceptance
//! battery.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use common::*;
use geom::Surface;
use geom_core::Tol;
use topo::{BooleanOp, boolean_op_with};

fn cut_wedge(theta: f64) -> topo::AtRestBody<f64> {
    let wedge = topo::test_support::finished("the wedge", sphere_wedge(theta), Tol::witness());
    let brick =
        sweep::test_support::brick::<f64>((-2.0, 0.8), (-2.0, 2.0), (-2.0, 2.0), Tol::witness());
    let brick = topo::test_support::finished("the brick", brick, Tol::witness());
    boolean_op_with(
        BooleanOp::Intersect,
        &wedge,
        &brick,
        topo::SweepStrategy::Realized,
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("θ {theta}: the cut wedge builds: {e:?}"))
    .body()
    .unwrap_or_else(|| panic!("θ {theta}: the cut wedge is not empty"))
    .body
    .clone()
}

#[test]
fn a_cut_sphere_wedge_meshes_at_the_least_column_count() {
    // θ, and (δ, the sphere face's triangles, whether the guard raised the
    // count there).
    let cells = [
        (0.6, [(0.2, 8, false), (0.05, 28, true)]),
        (1.0, [(0.2, 20, true), (0.05, 40, false)]),
        (1.5, [(0.2, 20, true), (0.05, 54, false)]),
    ];
    for (theta, cells) in cells {
        let body = cut_wedge(theta);
        for (delta, want, raised) in cells {
            let mesh = check_mesh_acceptance(&body, delta, None);
            let got: usize = mesh
                .patches
                .iter()
                .filter(|p| matches!(body.face_surface(p.face), Ok(Surface::Sphere { .. })))
                .map(|p| p.triangles.len())
                .sum();
            assert_eq!(
                got, want,
                "θ {theta}, δ {delta}: the sphere face's triangles (guard raised the count: {raised})"
            );
        }
    }
}
