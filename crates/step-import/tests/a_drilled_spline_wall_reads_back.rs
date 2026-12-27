//! **An edge between a spline wall and a round surface reads back**: a hole in
//! a loft's wall, whose edge is the section of the wall and a cylinder, a
//! cone, a sphere or a torus, and a loft's ring where one of its spans reads
//! as a cone. Each body is exported and comes back with its counts and its
//! volume.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{arena_census, at_rest};

use core::f64::consts::FRAC_PI_2;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, RawLoop, SketchPlane};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A loft of three rectangles, whose wall at `+x` bulges by 0.4.
fn lofted() -> AtRestBody<f64> {
    let sections = [(1.0, 0.8, -1.0), (1.4, 1.12, 0.0), (1.0, 0.8, 1.2)].map(|(x, y, z)| {
        let corners = [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| Point2::new(x, y));
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        Profile::new(plane, vec![RawLoop::polygon(corners)])
            .validate(tol())
            .unwrap()
    });
    let lofted = sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 2, tol()).unwrap();
    at_rest(&lofted.body)
}

/// A tool turned about the `x` axis from `(radius, x)` points, each with the
/// bulge of the side that leaves it, leaned by 0.2 rad about `z`.
fn turned(points: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let points = points
        .iter()
        .map(|&(r, x, bulge)| (Point2::new(r, x), bulge));
    let tool = ts::revolved_about_y(points.collect(), Revolution::Full, tol());
    let lay =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 0.2 - FRAC_PI_2);
    let lay = geom_core::test_support::rigid(&lay, tol());
    at_rest(&topo::transform_rigid(&at_rest(&tool), &lay).unwrap())
}

/// A straight drill of radius 0.2 from near the `z` axis outward, `angle`
/// from `+x`.
fn drill_at(angle: f64) -> AtRestBody<f64> {
    let side = [(0.0, 0.1), (0.2, 0.1), (0.2, 3.0), (0.0, 3.0)];
    let side = side.map(|(r, x)| (Point2::new(r, x), 0.0)).to_vec();
    let drill = ts::revolved_about_y(side, Revolution::Full, tol());
    let lay = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        angle - FRAC_PI_2,
    );
    let lay = geom_core::test_support::rigid(&lay, tol());
    at_rest(&topo::transform_rigid(&at_rest(&drill), &lay).unwrap())
}

fn cut(tool: &AtRestBody<f64>) -> Body<f64> {
    match topo::subtract(&lofted(), tool, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("a hole leaves a body: {other:?}"),
    }
}

/// `native` exports, and the file imports to its counts and its volume.
fn reads_back(native: &Body<f64>) {
    let native = at_rest(native);
    let text = step_export::step_string(&native, &step_export::StepOptions::default(), tol());
    let body = match import_step(text.unwrap(), &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body.into_body(),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => panic!("imports: {}", e.render()),
    };
    assert_eq!(arena_census(&body), arena_census(&native), "census");
    let measured = |b: &AtRestBody<f64>| {
        let step = topo::test_support::pinned_len(tol()).max(1e-6);
        let read = topo::test_support::volume_at("the drilled loft", b, tol(), step);
        (read.volume, read.volume_pad)
    };
    let ((got, pad), (want, about)) = (measured(&at_rest(&body)), measured(&native));
    // What the ε of the run lets move, over the walls' 24 m².
    assert!(
        (got - want).abs() < pad + about + 24.0 * tol().eps(),
        "volume {got} against the native {want}"
    );
}

#[test]
fn a_drilled_wall_reads_back() {
    reads_back(&cut(&turned(&[
        (0.0, 0.3, 0.0),
        (0.25, 0.3, 0.0),
        (0.25, 2.5, 0.0),
        (0.0, 2.5, 0.0),
    ])));
}

#[test]
fn a_countersunk_wall_reads_back() {
    reads_back(&cut(&turned(&[
        (0.0, 0.3, 0.0),
        (0.2, 0.3, 0.0),
        (0.2, 1.2, 0.0),
        (1.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ])));
}

/// Two spans of a loft of circles, the lower one leaning and the upper one a
/// cone: their ring is a side of the lower walls, which the cone holds.
#[test]
fn a_loft_with_one_span_a_cone_reads_back() {
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    let sections = [(0.12, 0.47, 0.0), (0.0, 0.39, 0.7), (0.0, 0.3, 1.1)].map(|(x, r, z)| {
        let corners = [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)];
        let corners = corners.map(|(dx, y)| (Point2::new(x + dx, y), quarter));
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        Profile::new(plane, vec![bulge_loop(corners.to_vec())])
            .validate(tol())
            .unwrap()
    });
    let lofted = sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 1, tol()).unwrap();
    reads_back(&lofted.body);
}

#[test]
fn a_ball_cut_from_a_wall_reads_back() {
    let ball = ts::ball_poled(
        0.4,
        Vec3::new(1.45, 0.1, 0.05),
        Vec3::new(1.0, 0.2, 0.1),
        tol(),
    );
    reads_back(&cut(&at_rest(&ball)));
}

/// A mouth rounded by a quarter of a torus, which the wall crosses.
#[test]
fn a_rounded_mouth_in_a_wall_reads_back() {
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    reads_back(&cut(&turned(&[
        (0.0, 0.3, 0.0),
        (0.2, 0.3, 0.0),
        (0.2, 1.1, -quarter),
        (0.6, 1.5, 0.0),
        (0.6, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ])));
}

/// A drill through two walls: its seam line runs from one to the other, and
/// each end of it is fixed by a wall alone.
#[test]
fn a_hole_through_two_walls_reads_back() {
    reads_back(&cut(&turned(&[
        (0.0, -2.5, 0.0),
        (0.25, -2.5, 0.0),
        (0.25, 2.5, 0.0),
        (0.0, 2.5, 0.0),
    ])));
}

/// A drill over the edge between two walls: the loft's own edge meets the
/// drill's cylinder.
#[test]
fn a_hole_over_a_lofts_edge_reads_back() {
    // The edge at `(+x, +y)` runs at 0.67 rad about `z`.
    reads_back(&cut(&drill_at(0.67)));
}

/// A drill over the edge where a side runs smoothly into a rounded corner,
/// in a loft whose sides bulge and in one whose sides are flat. The two walls
/// touch along the edge, so of the three edges at a mouth's vertex there the
/// walls' own is the one that places the vertex.
#[test]
fn a_hole_over_a_smooth_edge_reads_back() {
    // Each section's half width, its corner's radius and its height.
    let bulging = vec![(1.0, 0.4, -1.0), (1.4, 0.56, 0.0), (1.0, 0.4, 1.2)];
    let flat = vec![(1.0, 0.4, -1.0), (1.2, 0.3, 1.2)];
    for (sections, degree) in [(bulging, 2), (flat, 1)] {
        let quarter = core::f64::consts::FRAC_PI_8.tan();
        let half = 0.5 * (sections[0].0 + sections[sections.len() - 1].0);
        let sections: Vec<_> = sections
            .into_iter()
            .map(|(x, round, z)| {
                let y = 0.8 * x;
                let corners = [
                    (-x, -y, 0.0),
                    (x, -y, 0.0),
                    (x, y - round, quarter),
                    (x - round, y, 0.0),
                    (-x, y, 0.0),
                ];
                let corners = corners.map(|(x, y, bulge)| (Point2::new(x, y), bulge));
                let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
                Profile::new(plane, vec![bulge_loop(corners.to_vec())])
                    .validate(tol())
                    .unwrap()
            })
            .collect();
        let matched = sweep::LoftMatch::InOrder;
        let lofted = sweep::loft_profiles(&sections, &matched, degree, tol()).unwrap();
        let drill = drill_at((0.8 * half - 0.38).atan2(half));
        let drilled = topo::subtract(&at_rest(&lofted.body), &drill, tol()).unwrap();
        let BooleanResult::Body(drilled) = drilled else {
            panic!("a hole leaves a body");
        };
        reads_back(&drilled.body);
    }
}
