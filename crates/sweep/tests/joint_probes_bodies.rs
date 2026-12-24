//! PROBE (joint-probes lane), not for merging: bodies whose joints are read
//! as two values on `main`. Asked through `JP_GATE` (`topo`'s
//! `clearance::probe_gate`), which logs the question of every `f64` finish.

use crate::common::quad;
use geom_core::{Point2, Point3, Tol};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;

/// The loft of degree 1 from a square of side `z` to a circle of radius
/// `0.4 z` at height `z`, cut level at `0.6 z`
/// (`work/embedsmooth/a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph.md`).
fn cut_loft(z: f64, off: f64, at: f64) {
    let t = Tol::witness();
    let (h, r) = (0.5 * z, 0.4 * z * core::f64::consts::FRAC_1_SQRT_2);
    let b = (core::f64::consts::PI / 8.0).tan();
    let square = quad([(off - h, -h), (off + h, -h), (off + h, h), (off - h, h)]);
    let circle = vec![bulge_loop(vec![
        (Point2::new(off - r, -r), b),
        (Point2::new(off + r, -r), b),
        (Point2::new(off + r, r), b),
        (Point2::new(off - r, r), b),
    ])];
    let up = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let loft = sweep::loft_body::<f64>(&[square, circle], &[SketchPlane::xy(), up], 1, t)
        .expect("the loft builds")
        .body;
    let tool = finished(
        "the tool",
        sweep::test_support::brick::<f64>(
            (off - 2.0 * z, off + 2.0 * z),
            (-2.0 * z, 2.0 * z),
            (at * z, 2.0 * z),
            t,
        ),
        t,
    );
    topo::subtract(&loft, &tool, t).expect("the loft is cut");
}

#[test]
fn a_cut_loft_as_built() {
    cut_loft(0.02, 0.0, 0.6);
}

#[test]
fn a_cut_loft_half_a_metre_off() {
    cut_loft(0.02, 0.5, 0.6);
}

#[test]
fn a_cut_loft_on_a_dyadic_height() {
    cut_loft(0.02, 0.0, 0.5);
}
