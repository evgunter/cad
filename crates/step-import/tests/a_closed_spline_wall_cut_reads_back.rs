//! **An edge that leaves a loop at its own end reads back**: on a round spline
//! wall, the upright edge of a pocket, where the plane that cuts it holds two
//! of the wall's rows, and a level edge that ends on the wall's seam; and the
//! mouth of a bore whose vertex stands just beside one of its curve's knots.
//! Each body is exported and comes back with its counts and its volume.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{arena_census, at_rest};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support as ts;
use topo::test_support::{barrel_solid, brick, straight_barrel};
use topo::{Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The one body of a Boolean's answer.
fn one(of: Result<BooleanResult<f64>, topo::BooleanError>) -> Body<f64> {
    match of.unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("one body: {other:?}"),
    }
}

fn moved(body: &Body<f64>, by: &Affine3<f64>) -> Body<f64> {
    let by = geom_core::test_support::rigid(by, tol());
    topo::transform_rigid(&at_rest(body), &by).unwrap()
}

/// A round wall about `z` between two caps, one spline net closed about it,
/// whose seam stands at `(1, 0)`.
fn round_wall() -> Body<f64> {
    barrel_solid(&straight_barrel(), (0.2, 0.7), tol())
}

/// `native` exports, and the file imports to its counts and its volume.
fn reads_back(what: &str, native: &Body<f64>) {
    let native = at_rest(native);
    let text = step_export::step_string(&native, &step_export::StepOptions::default(), tol());
    let back = match import_step(text.unwrap(), &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => at_rest(&body.into_body()),
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: {}", e.render()),
    };
    assert_eq!(arena_census(&back), arena_census(&native), "{what}");
    let step = topo::test_support::pinned_len(tol()).max(1e-6);
    let [a, b] =
        [&native, &back].map(|body| topo::test_support::volume_at(what, body, tol(), step));
    // What the run's ε lets move, over no more than 4 m² of face.
    let pad = a.volume_pad + b.volume_pad + 4.0 * tol().eps();
    assert!(
        (a.volume - b.volume).abs() < pad,
        "{what}: volume {} against the native {}",
        b.volume,
        a.volume
    );
}

/// The round wall cut by a brick over `x`, whose two sides leave an upright edge
/// each, reads back.
fn upright_cut(x: (f64, f64)) {
    let b = brick(x, (-0.13, 0.17), (0.3, 0.6), tol());
    let cut = one(topo::intersect(
        &at_rest(&round_wall()),
        &at_rest(&b),
        tol(),
    ));
    reads_back("cut upright", &cut);
}

/// **A plane along the axis of a round spline wall holds two of its rows, and
/// the edge is the one it is printed on**: here on the side away from the seam.
#[test]
fn an_upright_cut_of_a_round_spline_wall_reads_back() {
    upright_cut((-1.5, -0.5));
}

/// The same across the wall's seam.
#[test]
fn an_upright_cut_across_a_round_spline_walls_seam_reads_back() {
    upright_cut((0.5, 1.5));
}

/// **A level edge ends on a round spline wall's seam from the side that it
/// comes to it**: a turned brick across the seam, cut level, has an edge on
/// either side of it.
#[test]
fn a_level_edge_that_ends_on_a_seam_reads_back() {
    let b = brick((0.5, 1.5), (-0.1, 0.1), (-0.1, 0.1), tol());
    let turn = Affine3::translation(Vec3::new(0.0, 0.0, 0.45))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.5);
    let b = moved(&b, &turn);
    let cut = one(topo::intersect(
        &at_rest(&round_wall()),
        &at_rest(&b),
        tol(),
    ));
    let above = brick((-3.0, 3.0), (-3.0, 3.0), (0.42, 3.0), tol());
    let cut = one(topo::intersect(&at_rest(&cut), &at_rest(&above), tol()));
    reads_back("cut level", &cut);
}

/// **An arc of a loop is cut at the knot beside its vertex**: a ball bored half
/// a micron off its centre, whose mouths' vertices stand some 1e-13 m from a
/// knot of the curve that the import fits.
#[test]
fn a_ball_bored_beside_its_centre_reads_back() {
    let (r, bore, off) = (0.1, 0.0065, 5e-7);
    let ball = ts::ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), tol());
    let round = [off - bore, off + bore].map(|x| (Point2::new(x, 0.0), 1.0));
    let rod = ts::prism_at(round.to_vec(), -2.0 * r, 4.0 * r, tol());
    let cut = one(topo::subtract(&at_rest(&ball), &at_rest(&rod), tol()));
    reads_back("bored", &cut);
}
