//! **A loft whose seams turn from convex to concave meshes**: each seam is
//! two edges with a vertex where its walls lie flat, which the walls'
//! patches share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use mesh::validate::{check_mesh, signed_volume};

#[test]
fn a_loft_with_turned_seams_tessellates_watertight() {
    let tol = Tol::witness();
    let (sections, places) = sweep::test_support::rectangle_to_split_circle(-30.0);
    let built = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol)
        .expect("the walls lie flat where they turn");
    let turns: Vec<_> = built.seam_edges[0]
        .iter()
        .flatten()
        .filter_map(sweep::Seam::own)
        .flat_map(topo::EdgeRun::turns)
        .collect();
    assert_eq!(turns.len(), 4, "each seam turns once");
    let body = topo::test_support::finished("turned", built.body.into_body(), tol);
    let volume = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume;
    for delta in [0.5, 0.1, 0.02] {
        let mesh =
            mesh::tessellate(&body, delta, tol).unwrap_or_else(|e| panic!("δ = {delta}: {e:?}"));
        check_mesh(&mesh).expect("watertight, manifold, outward");
        let meshed = signed_volume(&mesh);
        assert!(
            ((meshed - volume) / volume).abs() < 0.1 * delta,
            "δ = {delta}: {meshed} against {volume}"
        );
        for turn in &turns {
            let (_, at) = body
                .vertex_points()
                .find(|&(k, _)| k == turn.vertex)
                .unwrap();
            assert!(
                mesh.positions.iter().any(|p| (*p - at).norm() < 1e-12),
                "δ = {delta}: the turn at {at:?} is a corner of the mesh"
            );
        }
    }
}
