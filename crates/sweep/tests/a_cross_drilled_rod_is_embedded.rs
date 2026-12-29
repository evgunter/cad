//! **A rod with a round hole drilled across it is embedded in a turned
//! pose**, each edge that leaves a face it meets asked its rest
//! (`docs/DESIGN.md` `[topology.tiers]`). The hole's mouth is a section edge,
//! a spline of many spans in two halves that run on from one another across
//! the rod's seam. Each half lies on the carrier of the face the other
//! bounds, so only that face's trim parts them, and the rest is cleared by
//! its distance to the trim alone: one spline run to another.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support::{extruded, finished, sketch_at};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// A cylinder of radius `r` and height `h` standing on `z = 0`.
fn cylinder(r: f64, h: f64) -> Body<f64> {
    let round = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    extruded(sketch_at(0.0), vec![round.into()], h, tol())
}

fn moved(
    body: &Body<f64>,
    about: Point3<f64>,
    axis: Vec3<f64>,
    by: f64,
    to: Vec3<f64>,
) -> Body<f64> {
    let motion = RigidMotion::rotation_about_normalized_axis(about, axis.normalize(), by)
        .and_then(|m| m.translated(to))
        .unwrap();
    topo::transform_rigid(body, &motion).unwrap()
}

/// A rod `size` across and twice as long, a hole `share` of its width
/// drilled through the middle of its side, turned by 0.7 about `(1, 2, 3)`
/// and moved by `to`.
fn drilled(size: f64, share: f64, to: Vec3<f64>) -> AtRestBody<f64> {
    let rod = cylinder(0.5 * size, 2.0 * size);
    let tool = moved(
        &cylinder(0.5 * share * size, 2.0 * size),
        Point3::origin(),
        Vec3::unit_x(),
        FRAC_PI_2,
        Vec3::new(0.0, size, size),
    );
    let cut = topo::subtract(
        &finished("the rod", rod, tol()),
        &finished("the drill", tool, tol()),
        tol(),
    )
    .unwrap();
    let body = cut.body().expect("a body").body.clone().into_body();
    let turned = moved(
        &body,
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(1.0, 2.0, 3.0),
        0.7,
        to,
    );
    finished("the drilled rod, turned", turned, tol())
}

/// Red where a run between two splines loses to rounding as its pieces
/// shrink, which it does the sooner the farther out the body stands: the rest's distance to the trim, 10.94 eps, is then never shown past
/// the band, and the cells beside the trim cannot show it.
#[test]
fn a_small_cross_drilled_rod_is_embedded_turned() {
    for (share, to) in [
        (0.1, Vec3::new(0.0, 0.0, 0.0)),
        (0.4, Vec3::new(0.5, -0.5, 0.5)),
    ] {
        let body = drilled(0.02, share, to);
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        };
        let band = Band::linear(tol()).unwrap();
        let read = embedded(&body.geometric(), faces, band, budgets).verdict;
        assert!(
            matches!(read, Embedding::Embedded),
            "a hole {share} of the rod: {read:?}"
        );
    }
}
