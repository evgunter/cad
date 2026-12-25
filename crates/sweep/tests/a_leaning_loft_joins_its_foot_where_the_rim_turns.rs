//! **A Boolean ends a seam where its two faces turn from convex to concave**
//! (DESIGN `[topology.conventions]`): a round loft that leans off the round
//! foot it stands on. Its wall leaves the rim outside the foot's on the side
//! it leans to and inside it on the other, so the rim is a concave crease on
//! one side and a convex one on the other, and the two walls are tangent at
//! the points between. Each is a vertex of the union, whichever points the
//! circles' authors started them at.
//!
//! The foot is turned about `y`, below `y = 0`: a cylinder or a cone's
//! frustum, whose top circle has radius 1. The loft stands on that circle at
//! v-degree 1. Seen along the rim at the angle `θ` from the lean, the loft
//! goes out `lean·cos θ + top − 1` over its height and the foot's wall runs
//! on out by `(1 − foot)·height`, so the walls are tangent where
//! `cos θ = ((1 − foot)·height + 1 − top) / lean`, twice or not at all.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{finished, rigid_places, turn_about};
use sweep::{LoftMatch, Revolution, loft_body, revolve};
use topo::{AtRestBody, BooleanError};

use crate::revolve_common::{axis_y, validated};

#[derive(Clone, Copy, Debug)]
struct Pose {
    /// The foot's radius at its bottom, 1 below the rim.
    foot: f64,
    /// The loft's top radius, how far it stands to the side, and its height.
    top: f64,
    lean: f64,
    height: f64,
    /// Where the loft's circles start, from the lean.
    start: f64,
}

impl Pose {
    /// The cosine of the angle from the lean where the walls are tangent, if
    /// it is one.
    fn tangent(self) -> f64 {
        ((1.0 - self.foot) * self.height + 1.0 - self.top) / self.lean
    }

    /// The angles of the rim's turns.
    fn turns(self) -> Vec<f64> {
        let c = self.tangent();
        if c.abs() < 1.0 {
            vec![c.acos(), TAU - c.acos()]
        } else {
            Vec::new()
        }
    }

    fn volume(self) -> f64 {
        let frustum = |r: f64, h: f64| PI * h * (1.0 + r + r * r) / 3.0;
        frustum(self.foot, 1.0) + frustum(self.top, self.height)
    }

    fn foot_body(self, tol: Tol) -> AtRestBody<f64> {
        let side = ProfileLoop::polygon(
            [(0.0, -1.0), (self.foot, -1.0), (1.0, 0.0), (0.0, 0.0)]
                .map(|(x, y)| Point2::new(x, y)),
        );
        revolve(&validated(vec![side]), axis_y(), Revolution::Full, tol)
            .expect("the foot turns")
            .body
    }

    fn loft(self, tol: Tol) -> AtRestBody<f64> {
        let circle = |r: f64| {
            let half = |k: f64| {
                let a = self.start + PI * k;
                (Point2::new(r * a.cos(), r * a.sin()), 1.0)
            };
            vec![bulge_loop(vec![half(0.0), half(1.0)])]
        };
        // The sketch's normal along `y`, its `x` the lean.
        let flat = turn_about([0.0; 3], [1.0, 0.0, 0.0], -FRAC_PI_2);
        let up = Affine3::translation(Vec3::new(self.lean, self.height, 0.0));
        loft_body::<f64>(
            &[circle(1.0), circle(self.top)],
            &rigid_places(&[flat, up * flat], tol),
            &LoftMatch::InOrder,
            1,
            tol,
        )
        .unwrap_or_else(|e| panic!("{self:?}: the loft builds: {e:?}"))
        .body
    }

    fn union(self, foot_first: bool) -> Result<AtRestBody<f64>, BooleanError> {
        let tol = Tol::witness();
        let (foot, loft) = (self.foot_body(tol), self.loft(tol));
        let joined = if foot_first {
            topo::union(&foot, &loft, tol)?
        } else {
            topo::union(&loft, &foot, tol)?
        };
        Ok(joined.body().expect("they touch").body.clone())
    }

    /// The union's volume, its rest, and the vertices on its rim: one at each
    /// turn, and no other but those an operand has there.
    fn holds(self, body: &AtRestBody<f64>) {
        let tol = Tol::witness();
        topo::validate_geometric(body, tol).unwrap_or_else(|e| panic!("{self:?}: {e:?}"));
        let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap_or_else(|e| panic!("{self:?}: {e:?}"))
            .enclosure;
        assert!(
            (read.volume - self.volume()).abs() <= read.volume_pad + 1e-9,
            "{self:?}: {read:?} against {}",
            self.volume()
        );
        let on_rim = |p: &&Point3<f64>| p.y.abs() < 1e-7 && (p.x.hypot(p.z) - 1.0).abs() < 1e-7;
        let at: Vec<f64> = body
            .points()
            .map(|(_, p)| p)
            .filter(on_rim)
            .map(|p| p.z.atan2(p.x).rem_euclid(TAU))
            .collect();
        let near = |a: f64, b: f64| {
            let gap = (a - b).rem_euclid(TAU);
            gap.min(TAU - gap)
        };
        let turns = self.turns();
        // A tangent angle read off a cosine is as much looser as the rim
        // crosses it at a slant.
        let slack = 1e4 * tol.eps() / self.lean;
        for &turn in &turns {
            let found = at.iter().filter(|&&a| near(a, turn) < slack).count();
            assert_eq!(found, 1, "{self:?}: a vertex at {turn} of {at:?}");
        }
        let own = [self.start, self.start + PI, 0.0, PI];
        for &a in &at {
            assert!(
                own.iter()
                    // The sketch's angle runs against the world's.
                    .flat_map(|&o| [o, -o])
                    .chain(turns.iter().copied())
                    .any(|b| near(a, b) < slack),
                "{self:?}: a vertex at {a} that nothing asks for"
            );
        }
    }
}

/// `pose`, joined with the foot first or second, holds.
fn joins(pose: Pose, foot_first: bool) {
    let body = pose
        .union(foot_first)
        .unwrap_or_else(|e| panic!("{pose:?}: {e:?}"));
    pose.holds(&body);
}

/// The common pose: a loft as wide as the cylinder it stands on, leaning. Its
/// walls are tangent to the cylinder a quarter turn from the lean.
const LEANING: Pose = Pose {
    foot: 1.0,
    top: 1.0,
    lean: 0.3,
    height: 1.0,
    start: 0.0,
};

/// **A circle that starts on the lean turns inside each half**, so each of
/// the rim's edges is cut.
#[test]
fn a_loft_whose_circles_start_on_the_lean_turns_inside_an_edge() {
    joins(LEANING, true);
}

/// **A circle that starts where the walls are tangent has its vertices
/// there**, and gains no second one.
#[test]
fn a_loft_whose_circles_start_on_the_turn_gains_no_vertex() {
    let start = FRAC_PI_2;
    joins(Pose { start, ..LEANING }, false);
}

/// **A circle that starts between the two** is cut at each turn, and keeps
/// its own ends.
#[test]
fn a_loft_whose_circles_start_between_is_cut_at_each_turn() {
    let start = PI / 4.0;
    joins(Pose { start, ..LEANING }, true);
}

/// **On a cone, the turns are where the two slopes agree**, not a quarter
/// turn from the lean.
#[test]
fn a_loft_leaning_over_a_cone_turns_where_the_slopes_agree() {
    let pose = Pose {
        foot: 1.25,
        top: 0.9,
        lean: 0.4,
        height: 0.8,
        start: 0.7,
    };
    assert!((pose.tangent() + 0.25).abs() < 1e-12, "{}", pose.tangent());
    joins(pose, true);
}

/// **A rim that keeps one sign is left as it is**: the loft narrows by more
/// than it leans.
#[test]
fn a_loft_that_narrows_all_round_turns_nowhere() {
    let pose = Pose {
        top: 0.6,
        start: 0.7,
        ..LEANING
    };
    assert_eq!(pose.turns(), Vec::<f64>::new());
    joins(pose, true);
}
