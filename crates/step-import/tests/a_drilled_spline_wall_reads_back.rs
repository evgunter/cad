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
    let text = step_export::step_string(
        &at_rest(native),
        &step_export::StepOptions::default(),
        tol(),
    );
    comes_back(native, &text.unwrap(), 0.0);
}

/// `text`, a file of `native` stated to `uncertainty`, imports to its counts
/// and its volume.
fn comes_back(native: &Body<f64>, text: &str, uncertainty: f64) {
    let native = at_rest(native);
    let body = match import_step(text, &ImportOptions::default(), tol()) {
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
    // What the ε of the run and the file's own let move, over the walls' 24 m².
    let moved = 24.0 * (tol().eps() + uncertainty);
    assert!(
        (got - want).abs() < pad + about + moved,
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

/// `text` with its real numbers cut to `digits` significant digits, stating
/// `uncertainty` as its own.
fn cut_to(text: &str, digits: usize, uncertainty: f64) -> String {
    let (head, data) = text.split_at(text.find("DATA;").unwrap());
    let mut out = String::from(head);
    let mut rest = data;
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit()) {
        let number = |c: char| c.is_ascii_digit() || matches!(c, '.' | 'E' | 'e' | '-' | '+');
        let end = rest[at..]
            .find(|c| !number(c))
            .map_or(rest.len(), |n| at + n);
        let (before, token) = (&rest[..at], &rest[at..end]);
        out.push_str(before);
        match token.parse::<f64>() {
            Ok(_) if token.contains('.') && before.ends_with("LENGTH_MEASURE(") => {
                out.push_str(&format!("{uncertainty:?}").replace('e', "E"));
            }
            Ok(x) if token.contains('.') => {
                let cut: f64 = format!("{x:.*e}", digits - 1).parse().unwrap();
                out.push_str(&format!("{cut:?}").replace('e', "E"));
            }
            _ => out.push_str(token),
        }
        rest = &rest[end..];
    }
    out + rest
}

/// A loft of four plates, one corner of each rounded, countersunk through its
/// wall at `+y` by a tool of radius `r`: the mouth is one loop in that wall.
fn countersunk(r: f64) -> Body<f64> {
    let sections = [
        (0.319, 0.256, -0.026, -0.022, -0.256),
        (0.21, 0.166, 0.02, -0.015, -0.068),
        (0.21, 0.168, 0.017, 0.022, 0.12),
        (0.256, 0.197, -0.024, 0.023, 0.307),
    ];
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    let sections = sections.map(|(x, y, dx, dy, z)| {
        let c = 0.077;
        let corners = [
            (-x, -y, 0.0),
            (x, -y, 0.0),
            (x, y - c, quarter),
            (x - c, y, 0.0),
            (-x, y, 0.0),
        ];
        let corners = corners.map(|(x, y, bulge)| (Point2::new(x + dx, y + dy), bulge));
        Profile::new(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, z)),
            vec![bulge_loop(corners.to_vec())],
        )
        .validate(tol())
        .unwrap()
    });
    let lofted = sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 2, tol()).unwrap();
    let side = [
        (0.0, 0.026),
        (r, 0.026),
        (r, 0.154),
        (r + 0.231, 0.384),
        (0.0, 0.384),
    ];
    let side = side.map(|(r, x)| (Point2::new(r, x), 0.0)).to_vec();
    let tool = at_rest(&ts::revolved_about_y(side, Revolution::Full, tol()));
    let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.194);
    let lean = geom_core::test_support::rigid(&lean, tol());
    let tool = at_rest(&topo::transform_rigid(&tool, &lean).unwrap());
    let to = geom_core::RigidMotion::translation(Vec3::new(0.029, -0.037, -0.02)).unwrap();
    let tool = at_rest(&topo::transform_rigid(&tool, &to).unwrap());
    match topo::subtract(&at_rest(&lofted.body), &tool, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("a hole leaves a body: {other:?}"),
    }
}

/// **A mouth that is one loop in a wall reads back from a file of few
/// digits**: its printed curve is within the file's uncertainty of the wall and
/// of the countersink, and stands past it from the import's own section of the
/// two.
#[test]
fn a_countersunk_wall_printed_to_nine_digits_reads_back() {
    let native = countersunk(0.036);
    let text = step_export::step_string(
        &at_rest(&native),
        &step_export::StepOptions::default(),
        tol(),
    );
    comes_back(&native, &cut_to(&text.unwrap(), 9, 1e-9), 1e-9);
}

/// A loft of two rectangles, whose wall at `+x` is a flat spline leaning by
/// 0.18 rad, drilled by a rod of radius `r` that leans past it by `lean`.
fn drilled_along(r: f64, lean: f64) -> Body<f64> {
    let sections = [(1.0, 0.8, -1.0), (1.4, 1.12, 1.2)].map(|(x, y, z)| {
        let corners = [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| Point2::new(x, y));
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        Profile::new(plane, vec![RawLoop::polygon(corners)])
            .validate(tol())
            .unwrap()
    });
    let lofted = sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 1, tol()).unwrap();
    let side = [(0.0, -0.1), (r, -0.1), (r, 3.0), (0.0, 3.0)];
    let side = side.map(|(r, x)| (Point2::new(r, x), 0.0)).to_vec();
    let rod = at_rest(&ts::revolved_about_y(side, Revolution::Full, tol()));
    let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let up = geom_core::test_support::rigid(&up, tol());
    let rod = at_rest(&topo::transform_rigid(&rod, &up).unwrap());
    let by = (0.4_f64 / 2.2).atan() + lean;
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), by);
    let turn = geom_core::test_support::rigid(&turn, tol());
    let rod = at_rest(&topo::transform_rigid(&rod, &turn).unwrap());
    let to = geom_core::RigidMotion::translation(Vec3::new(0.95, 0.05, -0.5)).unwrap();
    let rod = at_rest(&topo::transform_rigid(&rod, &to).unwrap());
    match topo::subtract(&at_rest(&lofted.body), &rod, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("a hole leaves a body: {other:?}"),
    }
}

/// **An edge of a flat spline wall drilled at a small angle reads back from a
/// file of few digits**: the wall reads as a plane and its section with the
/// drill as an ellipse, which the printed curve stands past the file's
/// uncertainty from, though it is within it of the wall and of the drill.
#[test]
fn a_flat_wall_drilled_at_a_small_angle_reads_back() {
    let native = drilled_along(0.05, 0.3);
    let text = step_export::step_string(
        &at_rest(&native),
        &step_export::StepOptions::default(),
        tol(),
    );
    comes_back(&native, &cut_to(&text.unwrap(), 9, 1e-8), 1e-8);
}
