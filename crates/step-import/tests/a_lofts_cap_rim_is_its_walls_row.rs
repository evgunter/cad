//! **A loft's straight cap rim comes back as the row of its wall that it
//! is** (`build::cap_row`), stated in advance (`[edges]`) and not found as
//! a crossing of the cap with the wall. A crossing owes the proof that
//! nothing else of the pair runs beside it, and a wall that overshoots its
//! sections between two of them, so that it folds over itself, does not
//! give one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};

/// A loft of degree `degree` through centred `w × h` rectangles at height
/// `z`.
fn loft(sections: &[(f64, f64, f64)], degree: usize) -> topo::Body<f64> {
    let (loops, places): (Vec<_>, Vec<_>) = sections
        .iter()
        .map(|&(w, h, z)| {
            let (x, y) = (0.5 * w, 0.5 * h);
            let corners = [(-x, -y), (x, -y), (x, y), (-x, y)];
            (
                vec![bulge_loop(
                    corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
                )],
                profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z)),
            )
        })
        .unzip();
    sweep::loft_body::<f64>(
        &loops,
        &places,
        &sweep::LoftMatch::InOrder,
        degree,
        Tol::witness(),
    )
    .expect("the loft builds")
    .body
    .into_body()
}

/// `body` exported and read back.
fn there_and_back(what: &str, body: &topo::AtRestBody<f64>) -> topo::AtRestBody<f64> {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("{what} exports: {e}"));
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(StepImport::Wireframe { .. }) => panic!("{what} comes back as a solid"),
        Err(e) => panic!("{what} comes back: {e}"),
    }
}

fn volume(body: &topo::AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let measured =
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    (measured.enclosure.volume, measured.enclosure.volume_pad)
}

/// The edges between a plane and a spline wall: how many there are, and how
/// many are stated as the wall's own row.
fn cap_rims(body: &topo::Body<f64>) -> (usize, usize) {
    let spline = |face| matches!(body.face_surface(face), Ok(geom::Surface::Nurbs(_)));
    let plane = |face| matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. }));
    let (mut rims, mut rows) = (0, 0);
    for (_, edge) in body.edges() {
        let [a, b] = [edge.he_plus, edge.he_minus].map(|he| {
            body.face_of_half_edge(he)
                .expect("a solid's edge has faces")
        });
        if !((spline(a) && plane(b)) || (plane(a) && spline(b))) {
            continue;
        }
        rims += 1;
        let curve = body
            .get_curve_geom(edge.curve)
            .and_then(topo::CurveGeom::certified)
            .expect("an imported edge is certified");
        if let geom_brep::EdgeDescription::Chart(chart) = curve.description()
            && matches!(body.get_surface(chart.surface), Ok(geom::Surface::Nurbs(_)))
            && matches!(*chart.pcurve, geom_brep::Pcurve::IsoLine { .. })
        {
            rows += 1;
        }
    }
    (rims, rows)
}

#[test]
fn a_loft_whose_walls_overshoot_their_sections_round_trips() {
    let lofts: [(&str, Vec<(f64, f64, f64)>, usize); 2] = [
        (
            "four sections",
            vec![
                (1.14, 0.57, 0.0),
                (0.54, 0.77, 1.02),
                (1.03, 0.85, 2.17),
                (0.78, 0.83, 3.24),
            ],
            3,
        ),
        (
            "three sections",
            vec![(0.47, 0.98, 0.0), (0.89, 0.66, 0.89), (0.16, 0.7, 1.78)],
            2,
        ),
    ];
    for (what, sections, degree) in lofts {
        let native = crate::common::at_rest(&loft(&sections, degree));
        let back = there_and_back(what, &native);
        assert_eq!(
            crate::common::arena_census(&back),
            crate::common::arena_census(&native),
            "{what}: cells"
        );
        assert_eq!(
            cap_rims(&back),
            (8, 8),
            "{what}: each cap rim is its wall's row"
        );
        let ((was, pad), (is, wide)) = (volume(&native), volume(&back));
        assert!(
            (was - is).abs() <= pad + wide + 1e-12 * was,
            "{what}: {is} ± {wide} is {was} ± {pad}"
        );
    }
}
