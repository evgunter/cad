//! **A round hole square to a ball's poles builds**, though every path to the
//! middle of the chord that closes its rim is silent: the poles' meridians run
//! along the rim there, and the ball's seam sees it only through the rim's
//! one vertex. The chord is aimed at off its middle then
//! (`chord_join::path_island_winding`). The bodies are the ball bored through,
//! the ball with a blind hole, and the ball with a cone on its flat.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

use crate::common::oracles::ball_volume;

fn t() -> Tol {
    Tol::witness()
}

/// `profile`, `(radius, height)` corners about `y`, revolved.
fn turned(profile: &[(f64, f64)]) -> Body<f64> {
    let corners = profile.iter().map(|&(r, y)| (Point2::new(r, y), 0.0));
    revolved_about_y(corners.collect(), Revolution::Full, t())
}

fn about(body: &Body<f64>, axis: Vec3<f64>, angle: f64) -> Body<f64> {
    let o = Point3::new(0.0, 0.0, 0.0);
    let turn = Affine3::rotation_about_axis(o, axis, angle);
    topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, t())).unwrap()
}

/// The ball of radius `r` about the origin poled on `z`, its seam turned `seam`
/// about it.
fn ball(r: f64, seam: f64) -> AtRestBody<f64> {
    let ball = ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), t());
    finished(
        "the ball",
        about(&ball, Vec3::new(0.0, 0.0, 1.0), seam),
        t(),
    )
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume("the body", body, t()).volume
}

/// `op`'s one body at `want`, tier 3.
fn holds(what: &str, op: Result<BooleanResult<f64>, BooleanError>, want: f64) {
    let Ok(BooleanResult::Body(body)) = op else {
        panic!("{what}: {op:?}");
    };
    let got = volume(&body.body);
    assert!(
        (got - want).abs() < 1e-9 + t().eps(),
        "{what}: {got} against {want}"
    );
    assert_eq!(topo::validate_geometric(&body.body, t()), Ok(()), "{what}");
}

/// Every operation of `a` and `b`, whose meet has the volume `meet`.
fn all_hold(what: &str, (a, b): (&AtRestBody<f64>, &AtRestBody<f64>), meet: f64) {
    let (va, vb) = (volume(a), volume(b));
    holds(
        &format!("{what}: the meet"),
        topo::intersect(a, b, t()),
        meet,
    );
    holds(
        &format!("{what}: the union"),
        topo::union(a, b, t()),
        va + vb - meet,
    );
    holds(
        &format!("{what}: less"),
        topo::subtract(a, b, t()),
        va - meet,
    );
    holds(
        &format!("{what}: under"),
        topo::subtract(b, a, t()),
        vb - meet,
    );
}

/// **A ball bored square to its poles**, the bar about `y`, at the closed form:
/// what is left of a ball of radius `R` bored by `r` is `4π/3 · (R² − r²)^(3/2)`.
#[test]
fn a_ball_bored_square_to_its_poles_builds() {
    let (big, r) = (2f64.sqrt(), 0.1);
    let bar = turned(&[(0.0, -2.0), (r, -2.0), (r, 2.0), (0.0, 2.0)]);
    let meet = ball_volume(big) - 4.0 * PI / 3.0 * (big * big - r * r).powf(1.5);
    for turn in [0.0, 0.3] {
        let bar = finished("the bar", about(&bar, Vec3::new(0.0, 0.0, 1.0), turn), t());
        all_hold(
            &format!("the bar turned {turn}"),
            (&ball(big, 0.0), &bar),
            meet,
        );
    }
}

/// **A blind hole square to a ball's poles**, off its axis, whose rim's vertex
/// and seam stand on the equator. The ball with its seam a quarter turn on is
/// read by the middle of the chord, and gives the volume of the meet.
#[test]
fn a_blind_hole_square_to_a_balls_poles_builds() {
    for r in [0.05, 0.19] {
        let peg = turned(&[(0.0, 0.0), (r, 0.0), (r, 1.0), (0.0, 1.0)]);
        let laid = about(&peg, Vec3::new(0.0, 0.0, 1.0), -FRAC_PI_2);
        let on = RigidMotion::translation(Vec3::new(0.5, 0.2, 0.0)).unwrap();
        let peg = finished("the peg", topo::transform_rigid(&laid, &on).unwrap(), t());
        let Ok(BooleanResult::Body(meet)) = topo::intersect(&ball(1.0, FRAC_PI_2), &peg, t())
        else {
            panic!("the peg {r} meets the ball with its seam turned");
        };
        all_hold(
            &format!("the peg {r}"),
            (&ball(1.0, 0.0), &peg),
            volume(&meet.body),
        );
    }
}

/// **A cone on a ball's flat**, its base's rim on the ball and its apex past it:
/// the union, the meet and the cone less the ball, at the closed form. The
/// ball less the cone touches itself along the base's rim, and refuses by name.
#[test]
fn a_cone_standing_in_a_ball_square_to_its_poles_builds() {
    let (base, apex) = (0.3f64, 1.1);
    let square = (1.0 - base * base) / (apex - base).powi(2);
    let cone = turned(&[(0.0, base), ((1.0 - base * base).sqrt(), base), (0.0, apex)]);
    let cone = finished("the cone", cone, t());
    let ball = ball(1.0, 0.0);
    // The cone leaves the ball where `square·(apex − y)² = 1 − y²` again.
    let leaves = (square * apex * apex - 1.0) / (1.0 + square) / base;
    let past = PI * square * (apex - leaves).powi(3) / 3.0
        - PI * ((1.0 - leaves) - (1.0 - leaves.powi(3)) / 3.0);
    let whole = volume(&cone);
    holds("the meet", topo::intersect(&ball, &cone, t()), whole - past);
    holds(
        "the union",
        topo::union(&ball, &cone, t()),
        ball_volume(1.0) + past,
    );
    holds(
        "the cone less the ball",
        topo::subtract(&cone, &ball, t()),
        past,
    );
    let less = topo::subtract(&ball, &cone, t());
    assert!(
        matches!(less, Err(BooleanError::EdgeInFace { .. })),
        "the ball less the cone: {less:?}"
    );
}
