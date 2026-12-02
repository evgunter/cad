//! **A sphere, torus or cone face bounded by a spline section's projected
//! image meshes.** A section between two quadrics in a general pose is a
//! fitted spline, and its image on each analytic face is the chart's
//! inverse applied to it. The chord pass sizes such an edge from the
//! image's speed bound (`geom_brep::Pcurve::speed_bound`), read on each
//! knot span's own controls, so a loop that winds round the chart's axis
//! reads on each span the lever that span has.
//!
//! The poses `quadric_pair_sections` and `reach_probes` do not hold: the
//! ball at three more poses against a cylinder, a thin rod by and round a
//! ball's pole, and a cone against a rod and a ball. Each body is built
//! once and read at four δ. Building one takes minutes, so each row
//! stands down off the default ε.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::AtRestBody;

use crate::reach_probes::{Got, got, posed, rod, six, tol};

const DELTAS: [f64; 4] = [2e-2, 5e-3, 1e-3, 2e-4];

/// The ball of radius `r` about the origin, poled along `y`.
fn ball(r: f64) -> topo::Body<f64> {
    revolved_about_y(
        vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
        Revolution::Full,
        tol(),
    )
}

/// Whether this run reads these rows: the default ε. Off it the row
/// says so and asserts nothing.
fn at_the_default_eps(what: &str) -> bool {
    let here = test_utils::kernel_limit::at_row(tol().eps(), &[1e-9]);
    if !here {
        test_utils::vacuity::stood_down(
            what,
            "that its bodies mesh closed, wound and within δ: read at ε 1e-9 only",
        );
    }
    here
}

/// Every op of `a` and `b` builds, and meshes at every δ: closed, every
/// triangle wound outward and resolved, the body's volume enclosed, and
/// every triangle within δ of its surface by sampled distance
/// (`reach_probes::geometry`).
fn every_op_meshes(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    for (op, run) in six(a, b) {
        let built = run.unwrap_or_else(|e| panic!("{what}, {op}: the op builds, got {e:?}"));
        let body = &built
            .body()
            .unwrap_or_else(|| panic!("{what}, {op}: a body"))
            .body;
        for delta in DELTAS {
            assert_eq!(got(body, delta), Got::Meshed, "{what}, {op}, δ = {delta:e}");
        }
    }
}

fn cylinder() -> AtRestBody<f64> {
    finished("the cylinder", rod(0.5, -1.0, 2.0), tol())
}

/// **The ball inside the wall**: centre `(0.35, 0, 0.1)`, radius 0.3.
/// Its section loop stays to one side of the ball's pole axis.
#[test]
fn a_ball_centred_inside_a_cylinder_wall_meshes() {
    if !at_the_default_eps("a ball centred inside a cylinder's wall") {
        return;
    }
    let at = Affine3::translation(Vec3::new(0.35, 0.0, 0.1));
    every_op_meshes(
        "the ball inside",
        &cylinder(),
        &posed("the ball", ball(0.3), at),
    );
}

/// **The ball outside the wall**: centre `(0.7, 0.1, −0.2)`, radius 0.3.
#[test]
fn a_ball_centred_outside_a_cylinder_wall_meshes() {
    if !at_the_default_eps("a ball centred outside a cylinder's wall") {
        return;
    }
    let at = Affine3::translation(Vec3::new(0.7, 0.1, -0.2));
    every_op_meshes(
        "the ball outside",
        &cylinder(),
        &posed("the ball", ball(0.3), at),
    );
}

/// **The ball with its chart turned**: radius 0.25 about
/// `(0.3, −0.35, 0.4)`, turned 0.9 about `(1, 2, 3)`. Every op's section
/// is one whole loop round the ball's pole axis, 0.21 from it at its
/// nearest: the whole net's control box holds the axis, and each span's
/// does not.
#[test]
fn a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis() {
    if !at_the_default_eps("a turned ball against a cylinder") {
        return;
    }
    let pose = Affine3::translation(Vec3::new(0.3, -0.35, 0.4))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.9);
    every_op_meshes(
        "the turned ball",
        &cylinder(),
        &posed("the ball", ball(0.25), pose),
    );
}

/// A rod of radius 0.1 along `z` through the ball of radius 0.3, its
/// wall `gap` short of the ball's pole (negative: the pole inside it).
fn rod_by_the_pole(gap: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    (
        finished("the ball", ball(0.3), tol()),
        posed(
            "the rod",
            rod(0.1, -1.0, 2.0),
            Affine3::translation(Vec3::new(0.0, 0.3 - gap - 0.1, 0.0)),
        ),
    )
}

/// **A thin rod by a ball's pole**: its wall 0.01 short of the pole, the
/// section 0.077 from the pole axis at its nearest.
#[test]
fn a_thin_rod_by_a_balls_pole_meshes() {
    if !at_the_default_eps("a thin rod by a ball's pole") {
        return;
    }
    let (ball, rod) = rod_by_the_pole(1e-2);
    every_op_meshes("the rod by the pole", &ball, &rod);
}

/// **A thin rod round a ball's pole**: the pole 0.05 inside the rod's
/// wall. The intersection's and the ball-less-rod's section is one whole
/// loop round the pole axis, 0.094 from it at its nearest; the rod cuts
/// the pole out of the ball's face or keeps it in the cap.
#[test]
fn a_thin_rod_round_a_balls_pole_meshes() {
    if !at_the_default_eps("a thin rod round a ball's pole") {
        return;
    }
    let (ball, rod) = rod_by_the_pole(-0.05);
    every_op_meshes("the rod round the pole", &ball, &rod);
}

/// **A cone face bounded by a spline section meshes**: the unit cone
/// against a rod of radius 0.15 tilted 1.3 about `x` through its flank.
#[test]
fn a_cone_against_a_tilted_rod_meshes() {
    if !at_the_default_eps("a cone against a tilted rod") {
        return;
    }
    let cone = finished("the cone", crate::common::cone(), tol());
    let pose = Affine3::translation(Vec3::new(0.35, 0.4, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 1.3);
    every_op_meshes(
        "the cone and the rod",
        &cone,
        &posed("the rod", rod(0.15, -2.0, 4.0), pose),
    );
}

/// **A cone against a ball on its flank meshes**: both the cone face and
/// the sphere face are bounded by the section's projected image, and the
/// loop winds round the ball's pole axis.
#[test]
fn a_cone_against_a_ball_on_its_flank_meshes() {
    if !at_the_default_eps("a cone against a ball on its flank") {
        return;
    }
    let cone = finished("the cone", crate::common::cone(), tol());
    let at = Affine3::translation(Vec3::new(0.5, 0.5, 0.1));
    every_op_meshes(
        "the cone and the ball",
        &cone,
        &posed("the ball", ball(0.3), at),
    );
}
