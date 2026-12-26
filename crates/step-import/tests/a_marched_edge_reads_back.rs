//! **A result with a marched section edge reads back from the file we
//! write**: the native body's census, face kinds and volume.
//!
//! The kernel holds such an edge as a part of a marched spline, and the
//! file states that spline whole, past the edge's vertices.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanResult};

use crate::common::{arena_census, at_rest};

fn tol() -> Tol {
    Tol::witness()
}

/// The polygon `(x, y)` turned whole about the y axis.
fn turned(polygon: &[(f64, f64)]) -> AtRestBody<f64> {
    let corners = polygon
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}

/// A rod of radius `r` and half length 1.5 about the y axis, turned a
/// quarter about `about` and moved by `by`.
fn laid_rod(r: f64, about: Vec3<f64>, by: Vec3<f64>) -> AtRestBody<f64> {
    let rod = turned(&[(0.0, -1.5), (r, -1.5), (r, 1.5), (0.0, 1.5)]);
    let quarter =
        Affine3::rotation_about_axis(Point3::origin(), about, core::f64::consts::FRAC_PI_2);
    [quarter, Affine3::translation(by)]
        .iter()
        .fold(rod, |body, step| {
            let step = geom_core::test_support::rigid(step, tol());
            at_rest(&topo::transform_rigid(&body, &step).unwrap())
        })
}

/// How many faces lie on each kind of surface.
fn kinds(body: &AtRestBody<f64>) -> BTreeMap<String, usize> {
    let mut kinds = BTreeMap::new();
    for (_, face) in body.faces() {
        let kind = body.get_surface(face.surface).unwrap().kind();
        *kinds.entry(format!("{kind:?}")).or_default() += 1;
    }
    kinds
}

/// `made`, a Boolean's result, written and read back is the body written.
fn reads_back(what: &str, made: BooleanResult<f64>) {
    let BooleanResult::Body(made) = made else {
        panic!("{what}: a body")
    };
    let native = at_rest(&made.body);
    let text =
        step_export::step_string(&native, &step_export::StepOptions::default(), tol()).unwrap();
    assert!(
        text.contains("B_SPLINE_CURVE_WITH_KNOTS"),
        "{what}: an edge is marched"
    );
    let back = match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    };
    assert_eq!(arena_census(&back), arena_census(&native), "{what}: census");
    assert_eq!(kinds(&back), kinds(&native), "{what}: face kinds");
    let [(want, held), (got, pad)] = [&native, &back].map(|body| {
        let read = topo::test_support::pinned_volume(what, body, tol());
        (read.volume, read.volume_pad)
    });
    assert!(
        (got - want).abs() <= held + pad + 1e-13 * want,
        "{what}: volume {got} within {pad} against the native {want} within {held}"
    );
}

/// Whether the row stands down: at the least ε a march's stations are so
/// close that one of these bodies takes minutes.
fn stands_down() -> bool {
    let least = tol().eps() <= test_utils::least_eps();
    if least {
        test_utils::vacuity::stood_down("the least eps", "a marched body takes minutes there");
    }
    least
}

/// **A ball bored off its centre**, along its poles and clear of both.
#[test]
fn a_ball_bored_off_its_centre_reads_back() {
    if stands_down() {
        return;
    }
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let rod = laid_rod(0.3, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.1, 0.0, 0.0));
    reads_back(
        "the bored ball",
        topo::subtract(&ball, &rod, tol()).unwrap(),
    );
}

/// **A cross hole that parts a shaft's chamfer.** The hole leaves the
/// chamfer's cone as two faces, each bounded by two arcs and two marched
/// edges and winding no turn about the axis. Which side of each the apex
/// lies is read off the edges' own parts of their splines: the whole of
/// one ends 0.22 past its vertex.
#[test]
fn a_cross_hole_through_a_chamfer_reads_back() {
    if stands_down() {
        return;
    }
    let shaft = turned(&[(0.0, -1.0), (0.5, -1.0), (0.5, 0.9), (0.4, 1.0), (0.0, 1.0)]);
    let hole = laid_rod(0.1, Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.92, 0.0));
    reads_back(
        "the bored chamfer",
        topo::subtract(&shaft, &hole, tol()).unwrap(),
    );
}
