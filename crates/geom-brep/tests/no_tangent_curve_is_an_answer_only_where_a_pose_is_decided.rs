//! **That two carriers touch along no curve is an answer only where a
//! definite reading of their pose says it** (`geom_brep::Crossed`,
//! `geom_brep::CoaxialRead`): over a box that decides the pose every member
//! has the answer, a box that reaches the touch leaves it undecided, and a
//! pair that may touch along a curve nothing reads is unread, wherever it
//! stands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{ConeSlope, Frame, Radius, RingTorus, Surface};
use geom_brep::{
    CoaxialRead, Crossed, ExtentBall, TangentLocus, TangentLocusError, coaxial_tangent,
    tangent_locus,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Interval, Point3, Real, Tol, Vec3};

fn lit<T: Real>(x: f64) -> T {
    T::from_f64(x)
}

/// The frame at `at` whose axis leans from `z` toward `x` by `lean`.
fn frame<T: geom_core::Decide>(at: [T; 3], lean: T) -> Frame<T> {
    let [x, y, z] = at;
    let axis = Vec3::new(lean.sin(), T::zero(), lean.cos());
    let across = Vec3::new(T::zero(), T::one(), T::zero());
    Frame::new(Point3::new(x, y, z), axis, across)
}

fn upright<T: geom_core::Decide>(x: T, z: T) -> Frame<T> {
    frame([x, T::zero(), z], T::zero())
}

fn radius<T: geom_core::Decide>(r: f64) -> Radius<T> {
    Radius::fixture(lit(r), Tol::witness())
}

fn rod<T: geom_core::Decide>(frame: Frame<T>, r: f64) -> Surface<T> {
    let radius = radius(r);
    Surface::Cylinder { frame, radius }
}

fn ball<T: geom_core::Decide>(x: T, r: f64) -> Surface<T> {
    let (frame, radius) = (upright(x, T::zero()), radius(r));
    Surface::Sphere { frame, radius }
}

/// The torus of tube 0.25 about the core of radius 1, upright at the origin.
fn bend<T: geom_core::Decide>() -> Surface<T> {
    Surface::Torus {
        frame: upright(T::zero(), T::zero()),
        ring: RingTorus::fixture(T::one(), lit(0.25), Tol::witness()),
    }
}

/// What a pair's reading says, as a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// Tangent along a curve.
    Along,
    /// Along none.
    None,
    /// Nobody says.
    Unread,
    /// In band, or over a box undecided.
    Undecided,
}

/// A pair by one number: a lean, or how far it is moved.
#[derive(Clone, Copy, Debug)]
enum Pair {
    /// A plane down a rod's side, leaning across its axis.
    PlaneAcrossRod,
    /// Two rods side by side, one leaning.
    SkewRods,
    /// A ball as wide as a rod, moved off its axis.
    BallInRod,
    /// A ball in a cone, moved off its axis.
    BallInCone,
    /// A plane on a bend, raised off it.
    PlaneOnBend,
    /// A ball standing on a bend's axis, too small to reach it.
    BallInsideBend,
    /// A ball as wide as a bend's tube, moved along the core's radius.
    BallInTube,
    /// A rod as wide as a bend's tube, down the core's tangent, leaning.
    RodAlongTube,
}

fn said<T: geom::StoresFoot>(pair: Pair, x: T) -> Said {
    let (zero, one) = (T::zero(), T::one());
    let line = |a: &Surface<T>, b: &Surface<T>| {
        let reach = ExtentBall::fixture(Point3::origin(), lit(2.0));
        match tangent_locus(a, b, reach, band()) {
            Ok(TangentLocus::Line { .. }) => Said::Along,
            Err(TangentLocusError::Unsupported {
                crossed: Some(Crossed::Tilted(_) | Crossed::Skew),
                ..
            })
            | Err(TangentLocusError::NotTangent { .. } | TangentLocusError::NoMeeting) => {
                Said::None
            }
            Err(
                TangentLocusError::Unsupported { crossed: None, .. }
                | TangentLocusError::Unread { .. },
            ) => Said::Unread,
            Err(TangentLocusError::Escalated(_)) => Said::Undecided,
        }
    };
    let circle = |a: &Surface<T>, b: &Surface<T>| {
        let both = [(a, b), (b, a)].map(|(a, b)| {
            match coaxial_tangent(a, b, fixture_lever(lit(10.0)), band()) {
                Ok(CoaxialRead::Along(_)) => Said::Along,
                Ok(CoaxialRead::NoCurve) => Said::None,
                Ok(CoaxialRead::Unread) => Said::Unread,
                Err(_) => Said::Undecided,
            }
        });
        assert_eq!(both[0], both[1], "{pair:?} in either order");
        both[0]
    };
    match pair {
        Pair::PlaneAcrossRod => {
            // Its normal along x where it does not lean.
            let lean = x + T::pi() * lit(0.5);
            let plane = Surface::Plane {
                frame: frame([one, zero, zero], lean),
            };
            line(&plane, &rod(upright(zero, zero), 1.0))
        }
        Pair::SkewRods => {
            let beside = frame([zero, lit(1.5), zero], x);
            line(&rod(upright(zero, zero), 1.0), &rod(beside, 0.5))
        }
        Pair::BallInRod => circle(&rod(upright(zero, zero), 1.0), &ball(x, 1.0)),
        Pair::BallInCone => {
            let cone = Surface::Cone(geom::Cone::at_apex(
                upright(zero, lit(-2.0)),
                ConeSlope::fixture_half_angle(T::pi() / lit(6.0)),
            ));
            circle(&cone, &ball(x, 1.0))
        }
        Pair::PlaneOnBend => {
            let plane = Surface::Plane {
                frame: upright(zero, x + lit(0.25)),
            };
            circle(&plane, &bend())
        }
        Pair::BallInsideBend => circle(&ball(zero, 0.5), &bend()),
        Pair::BallInTube => circle(&ball(x + one, 0.25), &bend()),
        Pair::RodAlongTube => {
            // Down y, which is the core's tangent at (1, 0, 0).
            let down = Frame::new(
                Point3::new(one, zero, zero),
                Vec3::new(zero, x.cos(), x.sin()),
                Vec3::new(one, zero, zero),
            );
            circle(&rod(down, 0.25), &bend())
        }
    }
}

/// **A decided pose answers over its box as at every member, and a box that
/// reaches the touch does not answer that there is none.** Red where an arm
/// answers `None` for a pair it did not decide.
#[test]
fn no_curve_is_answered_over_a_box_only_where_every_member_has_none() {
    // The pose moved past the touch, and how the pose at the touch reads.
    for pair in [
        Pair::PlaneAcrossRod,
        Pair::SkewRods,
        Pair::BallInRod,
        Pair::BallInCone,
        Pair::PlaneOnBend,
    ] {
        assert_eq!(said(pair, 0.0), Said::Along, "{pair:?}: the touch");
        for (lo, hi) in [(0.1, 0.2), (-0.2, -0.1)] {
            let over = said(pair, Interval::from_bounds(lo, hi));
            assert_eq!(over, Said::None, "{pair:?} over [{lo}, {hi}]");
            for k in 0..=8 {
                let x = lo + (hi - lo) * f64::from(k) / 8.0;
                assert_eq!(said(pair, x), Said::None, "{pair:?} at {x}");
            }
        }
        for (lo, hi) in [(0.0, 0.1), (-0.1, 0.1)] {
            let over = said(pair, Interval::from_bounds(lo, hi));
            assert_eq!(over, Said::Undecided, "{pair:?} over [{lo}, {hi}]");
        }
        // In band at any reach of one to five metres that a lean is levered
        // over.
        let in_band = 2.0 * band().zero();
        assert_ne!(said(pair, in_band), Said::None, "{pair:?} in band");
    }
}

/// **A torus and a carrier off its axis are unread, touch or not**: a ball
/// or a rod as wide as the tube touches it along a circle of the tube, which
/// no reading gives. On one axis the reading answers for every curve. Red
/// where a pose off the axis is read as no touch.
#[test]
fn a_torus_off_a_common_axis_is_unread() {
    for pair in [Pair::BallInTube, Pair::RodAlongTube] {
        for x in [0.0, 0.1] {
            assert_eq!(said(pair, x), Said::Unread, "{pair:?} at {x}");
        }
        let over = said(pair, Interval::from_bounds(0.05, 0.1));
        assert_eq!(over, Said::Unread, "{pair:?} over a box");
    }
    assert_eq!(said(Pair::BallInsideBend, 0.0), Said::None);
}
