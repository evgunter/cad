//! **A loft's seam that turns from convex to concave goes out as two
//! edges and comes back as two**: the vertex between them is one of the
//! body (DESIGN `[topology.conventions]`, "An edge ends where…"), so the
//! file states it and the import's join leaves it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
use topo::AtRestBody;

fn read(body: &AtRestBody<f64>) -> ([usize; 3], f64, f64) {
    let tol = Tol::witness();
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let measured =
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    let enclosure = measured.enclosure;
    (cells, enclosure.volume, enclosure.volume_pad)
}

#[test]
fn a_loft_with_turned_seams_comes_back_with_its_vertices() {
    let tol = Tol::witness();
    let (sections, places) = sweep::test_support::rectangle_to_split_circle(-30.0);
    let built = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol)
        .expect("the walls lie flat where they turn");
    let body = crate::common::at_rest(&built.body.into_body());
    let (cells, volume, pad) = read(&body);
    assert_eq!(cells, [6, 16, 12], "four seams of two edges");
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
        .expect("it exports");
    let StepImport::Solid { body, .. } = import_step(&text, &ImportOptions::default(), tol)
        .unwrap_or_else(|e| panic!("it imports: {}", e.render()))
    else {
        panic!("one solid")
    };
    let (back, measured, back_pad) = read(&body);
    assert_eq!(back, cells);
    assert!(
        (measured - volume).abs() <= pad + back_pad,
        "{measured} ± {back_pad} is {volume} ± {pad}"
    );
}
