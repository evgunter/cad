//! `demo_tour::torusvessel`'s tests.

mod the_quarter_vessel {
    use demo_tour::torusvessel::*;
    use pncad::geom_core::Tol;

    /// **The quarter vessel meshes to its closed form.** Its cavity's
    /// torus wall is bounded by spirics and meshes on the chart lane's
    /// torus row; the mesh passes `check_mesh` and encloses the volume
    /// written out by hand ([`quarter_volume`]) to within its chordal
    /// deficit, `δ` times its area (`mesh::validate::check_volume`), which
    /// a cavity wall meshed as its complement or wound inward misses by
    /// the wall's worth. The tour prints the mesh's volume and holds it to
    /// nothing. The stop holds the exact body's volume and corners.
    #[test]
    fn the_quarter_vessel_meshes_to_its_closed_form() {
        let tol = Tol::witness();
        let stop = quarter_stop(tol);
        let [only] = &stop.bodies[..] else {
            panic!("the stop is one body");
        };
        let body = demo_tour::booleans::at_rest(only.body(), tol);
        let mesh = pncad::mesh::tessellate(&body, SCENE_DELTA, tol)
            .unwrap_or_else(|e| panic!("the quarter vessel meshes: {e:?}"));
        pncad::mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("the quarter vessel's mesh: {e:?}"));
        let area = pncad::topo::mass_properties(&body, tol, demo_tour::printed())
            .expect("the quarter vessel's props")
            .enclosure
            .surface_area;
        pncad::mesh::validate::check_volume(&mesh, quarter_volume(), area, SCENE_DELTA)
            .unwrap_or_else(|e| panic!("the mesh encloses the quarter vessel: {e:?}"));
    }
}
