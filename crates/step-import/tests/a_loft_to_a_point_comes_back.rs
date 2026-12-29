//! **A loft that ends at a point goes out as STEP and comes back** with its
//! edges, its vertices, the one at the point among them, and its volume.
//! Each wall there is a net whose last row is one point.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::stacked_at;
use sweep::{LoftEnd, LoftEnds, LoftMatch, LoftPlaces, loft_body};

fn outline(points: &[(f64, f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        points
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    )
}

#[test]
fn a_loft_to_a_point_comes_back() {
    let tol = Tol::witness();
    let square = outline(&[
        (-1.0, -1.0, 0.0),
        (1.0, -1.0, 0.0),
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, 0.0),
    ]);
    let circle = outline(&[(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)]);
    let after = LoftEnds {
        end: LoftEnd::Point(Point3::new(1.5, 0.5, 2.0)),
        ..LoftEnds::default()
    };
    let both = LoftEnds {
        start: LoftEnd::Point(Point3::new(0.0, 0.0, -1.0)),
        ..after
    };
    for (what, outline, ends, v_degree) in [
        ("a pyramid", &square, after, 1),
        ("a cone off its axis", &circle, after, 1),
        ("two cones", &circle, both, 1),
        ("a spindle", &square, both, 2),
    ] {
        let planes = stacked_at(&[0.0]);
        let places = LoftPlaces {
            planes: &planes,
            ends,
        };
        let sections = [vec![outline.clone()]];
        let built = loft_body::<f64>(&sections, places, &LoftMatch::InOrder, v_degree, tol)
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        let body = topo::test_support::finished(what, built.body.into_body(), tol);
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: it exports, got {e}"));
        let back = match import_step(&text, &ImportOptions::default(), tol) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(_) => panic!("{what}: one solid"),
            Err(e) => panic!("{what}: {}", e.render()),
        };
        assert_eq!(body.edges().count(), back.edges().count(), "{what}");
        assert_eq!(body.vertices().count(), back.vertices().count(), "{what}");
        let volume = |body: &topo::AtRestBody<f64>| {
            let at = topo::test_support::pinned_resolution(tol);
            let m = topo::mass_properties(body, tol, at).unwrap().enclosure;
            (m.volume, m.volume_pad)
        };
        let ((out, out_pad), (home, home_pad)) = (volume(&body), volume(&back));
        assert!(
            (home - out).abs() <= out_pad + home_pad,
            "{what}: {home} ± {home_pad} is {out} ± {out_pad}"
        );
    }
}
