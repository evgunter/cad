//! **A sphere, torus or cone face bounded by a spline section's projected
//! image meshes.** A section between two quadrics in a general pose is a
//! fitted spline, and its image on each analytic face is the chart's
//! inverse applied to it. The chord pass sizes such an edge from the
//! image's speed bound (`geom_brep::Pcurve::speed_bound`), read on the
//! net restricted to each part of the edge, so a loop that winds round
//! the chart's axis reads on each part the lever that part has.
//!
//! The poses `quadric_pair_sections` and `reach_probes` do not hold: the
//! ball at three more poses against a cylinder, a thin rod by and round a
//! ball's pole, and a cone against a rod and a ball. Each body is built
//! once and read at four δ. Every row runs at ε 1e-9 and 1e-6; at ε 1e-12
//! three do, and four stand down saying so ([`not_at_the_tightest_eps`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3, Vec3};
use sweep::test_support::finished;
use topo::AtRestBody;

use crate::reach_probes::{Got, SECTION_DELTAS, ball, got, posed, rod, six, tol};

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
        for delta in SECTION_DELTAS {
            assert_eq!(got(body, delta), Got::Meshed, "{what}, {op}, δ = {delta:e}");
        }
    }
}

/// Whether this run is at ε 1e-12, where the row named `what` is not
/// read: it says so, with what it cost there (`took`) when it last
/// passed, and the caller returns asserting nothing. Four rows ask; the
/// turned ball, the ball outside the wall and the cone against a ball
/// run at every ε. The schedule is
/// `work/tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12.md`;
/// deleting a row's call runs it again.
fn not_at_the_tightest_eps(what: &str, took: &str) -> bool {
    let tightest = test_utils::kernel_limit::at_row(tol().eps(), &[1e-12]);
    if tightest {
        test_utils::vacuity::stood_down(
            what,
            &format!(
                "that every op meshes closed, wound and within δ at ε 1e-12: not read at this \
                 ε, where the row took {took} when it last passed (2026-12-05); it is read at \
                 ε 1e-9 and 1e-6"
            ),
        );
    }
    tightest
}

fn cylinder() -> AtRestBody<f64> {
    finished("the cylinder", rod(0.5, -1.0, 2.0), tol())
}

/// **The ball inside the wall**: centre `(0.35, 0, 0.1)`, radius 0.3.
/// Its section loop stays to one side of the ball's pole axis.
#[test]
fn a_ball_centred_inside_a_cylinder_wall_meshes() {
    if not_at_the_tightest_eps("the ball inside", "849 s (640 s of it the checks)") {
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
/// nearest: the whole net's control box holds the axis, and each part's
/// lever is read on the net restricted to that part.
#[test]
fn a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis() {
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
    if not_at_the_tightest_eps("the rod by the pole", "1,482 s (1,012 s of it the checks)") {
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
    if not_at_the_tightest_eps("the rod round the pole", "607 s (429 s of it the checks)") {
        return;
    }
    let (ball, rod) = rod_by_the_pole(-0.05);
    every_op_meshes("the rod round the pole", &ball, &rod);
}

/// **A rod a millionth short of a ball's pole, unioned, meshes at a
/// coarse δ.** At δ `10⁻¹` the face beside the pole folds over the chord
/// beside it, and the fold cure's splits walk the fold toward the pole,
/// two fewer folds a round, until none is left: eight rounds, past the
/// six the fold budget once was (`trimmed::MAX_FOLD_ROUNDS`). The mesh
/// is closed, wound outward and within δ ([`got`]).
#[test]
fn a_rod_a_millionth_short_of_a_balls_pole_meshes_at_a_coarse_delta() {
    let (ball, rod) = rod_by_the_pole(1e-6);
    let union = topo::union(&ball, &rod, tol()).expect("the ball and the rod union");
    let body = &union.body().expect("a body").body;
    assert_eq!(got(body, 1e-1), Got::Meshed);
}

/// **A cone face bounded by a spline section meshes**: the unit cone
/// against a rod of radius 0.15 tilted 1.3 about `x` through its flank.
#[test]
fn a_cone_against_a_tilted_rod_meshes() {
    if not_at_the_tightest_eps("the cone and the rod", "1,543 s (1,128 s of it the checks)") {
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
    let cone = finished("the cone", crate::common::cone(), tol());
    let at = Affine3::translation(Vec3::new(0.5, 0.5, 0.1));
    every_op_meshes(
        "the cone and the ball",
        &cone,
        &posed("the ball", ball(0.3), at),
    );
}
