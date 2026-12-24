//! **A ball and a spindle it does not meet are two lumps, and one it may
//! meet refuses by its kind.** No section exists of a sphere with a
//! spindle, so where no crossing layer sees an event the containment
//! fallback's sphere extent scan (`boolean::ops`, `sphere_extent_scan`)
//! has one answer to give of the pair: whether the ball's extent can reach
//! the spindle's face.
//!
//! The ball is the unit ball at the origin and the lemon has half-length 1
//! along `y` and reaches `0.4` off its axis, so along `x` they part past a
//! centre distance of `1.4`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::SurfaceKind;
use geom_core::{Point2, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, PairRefusalSite};

use crate::common::differential::outcome;
use crate::common::oracles::ball_volume;

/// How far the lemon's equator stands off its axis: its arc's bulge.
const WAIST: f64 = 0.4;

/// The arc of bulge `b` between `(0, ∓1)` revolved about `y`, at `c`.
fn turned(b: f64, c: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let body = revolved_about_y(
        vec![(Point2::new(0.0, -1.0), b), (Point2::new(0.0, 1.0), 0.0)],
        Revolution::Full,
        tol,
    );
    let body = topo::transform_rigid(&body, &RigidMotion::translation(c).unwrap()).unwrap();
    finished("the operand", body, tol)
}

/// The lemon's volume: the circular segment of sagitta [`WAIST`] over a
/// chord of 2, turned about that chord.
fn lemon_volume() -> f64 {
    let r = (1.0 + WAIST * WAIST) / (2.0 * WAIST);
    2.0 * PI * (r * r - 1.0 / 3.0 - (r - WAIST) * r * r * (1.0 / r).asin())
}

/// **Apart, they unite as two lumps**, the volume and the faces theirs:
/// here so far apart that the lemon's carrier, a tube of radius 1.45, is
/// clear of the ball too.
///
/// *Breaks if* the scan takes no arm for a spindle, or refuses its kind
/// before it asks whether the ball reaches it.
#[test]
fn a_ball_apart_from_a_lemon_unites_with_it() {
    let tol = Tol::witness();
    let ball = turned(1.0, Vec3::zero());
    let x = 3.6;
    let lemon = turned(WAIST, Vec3::new(x, 0.0, 0.0));
    let united = topo::union(&ball, &lemon, tol);
    assert_eq!(
        united
            .as_ref()
            .unwrap_or_else(|e| panic!("at {x}: {e:?}"))
            .body()
            .expect("two lumps")
            .body
            .faces()
            .count(),
        ball.faces().count() + lemon.faces().count(),
        "at {x}"
    );
    let line = outcome(united, ball_volume(1.0) + lemon_volume(), tol);
    assert!(line.starts_with("OK SOUND"), "at {x}: {line}");
}

/// **Every operation reads the pair apart**, in both orders and at more
/// distances: each less the other is itself, and they share nothing.
#[test]
fn a_ball_apart_from_a_lemon_reads_apart_in_every_operation() {
    let tol = Tol::witness();
    let (ball_v, lemon_v) = (ball_volume(1.0), lemon_volume());
    let ball = turned(1.0, Vec3::zero());
    for x in [1.41, 2.0, 3.6, 5.0] {
        let lemon = turned(WAIST, Vec3::new(x, 0.0, 0.0));
        for (what, got, want) in [
            (
                "ball ∪ lemon",
                topo::union(&ball, &lemon, tol),
                ball_v + lemon_v,
            ),
            (
                "lemon ∪ ball",
                topo::union(&lemon, &ball, tol),
                ball_v + lemon_v,
            ),
            ("ball − lemon", topo::subtract(&ball, &lemon, tol), ball_v),
            ("lemon − ball", topo::subtract(&lemon, &ball, tol), lemon_v),
        ] {
            let line = outcome(got, want, tol);
            assert!(line.starts_with("OK SOUND"), "{what} at {x}: {line}");
        }
        for common in [
            topo::intersect(&ball, &lemon, tol),
            topo::intersect(&lemon, &ball, tol),
        ] {
            assert!(
                common.as_ref().is_ok_and(|r| r.body().is_none()),
                "in common at {x}: {common:?}"
            );
        }
    }
}

/// **Where a ball may reach the lemon's face, the pair refuses by the
/// spindle's kind**, in both member orders: at the operand gate where the
/// two faces' covers meet, and at the scan where they do not and the ball
/// the sphere face lies on still may, as here a dome's does through its
/// missing half.
///
/// *Breaks if* the scan passes a spindle its ball reaches, or refuses it as
/// a kind it does not know.
#[test]
fn a_ball_that_may_reach_a_lemon_refuses_by_its_kind() {
    let tol = Tol::witness();
    let pairs =
        |a: &AtRestBody<f64>, b: &AtRestBody<f64>| [topo::union(a, b, tol), topo::union(b, a, tol)];
    let ball = turned(1.0, Vec3::zero());
    let lemon = turned(WAIST, Vec3::new(1.2, 0.0, 0.0));
    for got in pairs(&ball, &lemon) {
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedPairUnsupported {
                    site: PairRefusalSite::OperandGate,
                    kind: SurfaceKind::Spindle,
                    ..
                })
            ),
            "the ball: {got:?}"
        );
    }
    let quarter = (PI / 8.0).tan();
    let dome = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), quarter),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    let dome = finished("the dome", dome, tol);
    let under = turned(WAIST, Vec3::new(0.0, -1.5, 0.0));
    for got in pairs(&dome, &under) {
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedBooleanUnsupported {
                    kind: SurfaceKind::Spindle,
                    ..
                })
            ),
            "the dome: {got:?}"
        );
    }
}
