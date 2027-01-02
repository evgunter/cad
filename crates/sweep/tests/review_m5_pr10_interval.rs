//! M5 PR 10 — the blinded review's Interval-containment probe,
//! ADOPTED into the PR (charter B): dense-grid containment on every
//! loft wall AND on the walls of a loft along an arc, whose rotated frames
//! exercise every affine component.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_core::Point3;
use geom_core::scalar_map::Included as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Real};
use profile::SketchPlane;
use sweep::skin::{loft_geometry, loft_parameters, segment_curve};
use sweep::test_support::bulge_arc;

use crate::common;
use common::{chain, loft_along_geometry};
use geom_core::Tol;

fn contained(surface: &NurbsSurface<f64>, grid: usize) {
    let lifted = surface.included::<geom_core::Interval>();
    for i in 0..=grid {
        let u = i as f64 / grid as f64;
        for j in 0..=grid {
            let v = j as f64 / grid as f64;
            let a = surface.eval(u, v);
            let b = lifted.eval(Interval::from_f64(u), Interval::from_f64(v));
            for (x, e) in [(a.x, b.x), (a.y, b.y), (a.z, b.z)] {
                assert!(
                    e.lo() <= x && x <= e.hi(),
                    "({u},{v}): {x} escapes [{}, {}]",
                    e.lo(),
                    e.hi()
                );
            }
        }
    }
}

#[test]
fn review_interval_containment_dense_lofts() {
    let places = [0.0, 1.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let sections = [chain(1.0), chain(1.6), chain(1.0)];
    let params = loft_parameters(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("loft parameters");
    let loft = loft_geometry(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        &params,
        Tol::witness(),
    )
    .expect("loft");
    for wall in &loft.walls[0] {
        contained(wall, 96);
    }
    // A curved path: rotated frames exercise every affine component.
    let path =
        segment_curve(bulge_arc(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0), 0.4)).expect("path");
    let along = loft_along_geometry(&chain(1.0), SketchPlane::xy(), &path, 5, 3).expect("lofts");
    for wall in &along.walls[0] {
        contained(wall, 64);
    }
}
