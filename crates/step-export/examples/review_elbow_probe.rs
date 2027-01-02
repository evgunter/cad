//! REVIEW PROBE (not part of the tree's acceptance set): rebuilds the
//! elbow from its own constants, exports it with the fixture-writing
//! options, and compares the bytes with the committed `lofted_elbow.step`.
//!
//! **This copy stays a copy, and that is the probe.** Every other
//! construction of this body now delegates to `sweep::test_support`;
//! this one re-derives the six constants by hand on purpose, because
//! the question it answers is whether an INDEPENDENT construction
//! reaches the committed bytes. Pointing it at the shared home would
//! make it compare the fixture against itself.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use profile::RawLoop;

use geom_core::Tol;
use geom_core::{Affine3, Arc2, Point2, Point3, Vec3};
use step_export::{StepOptions, step_string};
use sweep::{LoftMatch, ProfileLoop, SketchSegment, loft_body, sweep_places};

const R: f64 = 3.0;
const H: f64 = 0.25;
const STATIONS: usize = 9;
const V_DEGREE: usize = 3;

fn duplicate_elbow(tol: Tol) -> topo::AtRestBody<f64> {
    // LIB-U3: the profile vocabulary — same square, loop form.
    let profile = vec![ProfileLoop::polygon(
        [(-H, -H), (H, -H), (H, H), (-H, H)].map(|(x, y)| Point2::new(x, y)),
    )];
    let place = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        -FRAC_PI_2,
    );
    let path = sweep::skin::segment_curve(SketchSegment::Arc {
        a: Point2::new(0.0, 0.0),
        b: Point2::new(R, R),
        arc: Arc2 {
            centre: Point2::new(0.0, R),
            radius: R,
            sweep: FRAC_PI_2,
        },
    })
    .expect("the elbow path is a well-formed quarter arc")
    .map_points(|p| place.transform_point(p));
    let places = sweep_places(profile::SketchPlane::xy(), &path, STATIONS, tol)
        .expect("the arc carries its start frame");
    let sections = vec![profile; STATIONS];
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, V_DEGREE, tol)
        .expect("the elbow lofts")
        .body
}

fn main() {
    let tol = Tol::try_witness().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let options = StepOptions {
        product_name: "lofted_elbow".to_owned(),
        uncertainty_m: Some(1e-9),
        ..StepOptions::default()
    };
    let elbow = duplicate_elbow(tol);
    let text = step_string(&elbow, &options, tol).expect("exports");
    let committed = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lofted_elbow.step"),
    )
    .expect("committed fixture");
    println!(
        "duplicate-construction export vs committed bytes: {}",
        if text == committed {
            "IDENTICAL".to_owned()
        } else {
            format!("DIFFER ({} vs {} bytes)", text.len(), committed.len())
        }
    );
}
