//! **A loft whose arcs are one wall each comes back through STEP as it was
//! written**: its rims on a wall above degree 2, which the importer reads
//! back as arcs at their own parameter, and a one-arc circle's wall, whose
//! seam the file writes as the wall's own column run back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{RawLoop, Segment};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Section;
use topo::AtRestBody;

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body is measured")
        .enclosure;
    (m.volume, m.volume_pad)
}

/// `(faces, edges carried on a circle)`.
fn census(body: &AtRestBody<f64>) -> (usize, usize) {
    let arcs = body
        .edges()
        .filter(|(_, e)| {
            let curve = body.get_curve_geom(e.curve).and_then(|g| g.certified());
            matches!(curve.map(|c| c.carrier()), Some(geom::Curve3::Circle(_)))
        })
        .count();
    (body.faces().count(), arcs)
}

fn round_trips(what: &str, sections: &[Section], want: (usize, usize)) {
    let tol = Tol::witness();
    let zs: Vec<f64> = (0..3).map(f64::from).collect();
    let body = sweep::loft_body::<f64>(sections, &sweep::test_support::stacked_at(&zs), 2, tol)
        .unwrap_or_else(|e| panic!("{what}: lofts: {e:?}"))
        .body;
    assert_eq!(census(&body), want, "{what}: as built");
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{what}: exports: {e:?}"));
    let back = match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("{what}: one solid"),
        Err(e) => panic!("{what}: imports: {e:?}"),
    };
    assert_eq!(census(&back), want, "{what}: as imported");
    let ((a, pa), (b, pb)) = (volume(&body), volume(&back));
    assert!((a - b).abs() <= pa + pb, "{what}: {a} ± {pa}, {b} ± {pb}");
}

/// The tracker row's fixture: 60°, 170° and 110° on one side of a square.
#[test]
fn a_wall_of_three_angles_comes_back() {
    let sections: Vec<Section> = [60.0f64, 170.0, 110.0]
        .iter()
        .map(|d| {
            let b = (d.to_radians() / 4.0).tan();
            vec![bulge_loop(vec![
                (Point2::new(-1.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), b),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(-1.0, 1.0), 0.0),
            ])]
        })
        .collect();
    round_trips("three angles", &sections, (6, 2));
}

/// A circle of one arc: one wall closed in `u`, its strut the wrap edge.
#[test]
fn a_closed_wall_comes_back() {
    let sections: Vec<Section> = [1.0, 1.3, 0.9]
        .iter()
        .map(|&r| {
            let arc = Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: TAU,
            };
            vec![RawLoop::new([(Point2::new(r, 0.0), Segment::Arc(arc))])]
        })
        .collect();
    round_trips("a closed wall", &sections, (3, 2));
}
