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
    shown_off_every_tube_circle, tangent_locus, tangent_nowhere,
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

fn rod<T: geom_core::Decide>(frame: Frame<T>, r: f64) -> Surface<T> {
    rod_of(frame, lit(r))
}

fn rod_of<T: geom_core::Decide>(frame: Frame<T>, r: T) -> Surface<T> {
    let radius = Radius::fixture(r, Tol::witness());
    Surface::Cylinder { frame, radius }
}

fn ball<T: geom_core::Decide>(x: T, r: f64) -> Surface<T> {
    ball_of([x, T::zero()], lit(r))
}

/// The ball of radius `r` about `(x, 0, z)`.
fn ball_of<T: geom_core::Decide>([x, z]: [T; 2], r: T) -> Surface<T> {
    let (frame, radius) = (upright(x, z), Radius::fixture(r, Tol::witness()));
    Surface::Sphere { frame, radius }
}

/// The rod of radius `r` down the core's tangent at `(1, 0, 0)`, raised by
/// `up` and leaning out of the core's plane by `lean`.
fn rod_along_tube<T: geom_core::Decide>([up, lean]: [T; 2], r: T) -> Surface<T> {
    let (zero, one) = (T::zero(), T::one());
    let down = Frame::new(
        Point3::new(one, zero, up),
        Vec3::new(zero, lean.cos(), lean.sin()),
        Vec3::new(one, zero, zero),
    );
    rod_of(down, r)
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
    /// That rod upright in the core's plane, and raised.
    RodRaised,
    /// A ball centred on the core, wider than the tube.
    WiderBall,
    /// A rod down the core's tangent, wider than the tube.
    WiderRod,
}

/// The ball or the rod of a pair whose other side is the bend.
fn beside<T: geom_core::Decide>(pair: Pair, x: T) -> Surface<T> {
    let (zero, one, tube) = (T::zero(), T::one(), lit::<T>(0.25));
    match pair {
        Pair::BallInTube => ball_of([x + one, zero], tube),
        Pair::WiderBall => ball_of([one, zero], x + tube),
        Pair::RodAlongTube => rod_along_tube([zero, x], tube),
        Pair::RodRaised => rod_along_tube([x, zero], tube),
        Pair::WiderRod => rod_along_tube([zero, zero], x + tube),
        _ => panic!("{pair:?} is not a ball or a rod by the tube"),
    }
}

/// Whether [`tangent_nowhere`] says so, as a word.
fn by_the_gap<T: geom_core::Decide>(a: &Surface<T>, b: &Surface<T>) -> Said {
    match tangent_nowhere(a, b, band()) {
        Ok(true) => Said::None,
        Ok(false) => Said::Unread,
        Err(_) => Said::Undecided,
    }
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
                Ok(CoaxialRead::OffAxis) => by_the_gap(a, b),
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
            let cone = Surface::Cone {
                frame: upright(zero, lit(-2.0)),
                slope: ConeSlope::fixture_half_angle(T::pi() / lit(6.0)),
            };
            circle(&cone, &ball(x, 1.0))
        }
        Pair::PlaneOnBend => {
            let plane = Surface::Plane {
                frame: upright(zero, x + lit(0.25)),
            };
            circle(&plane, &bend())
        }
        Pair::BallInsideBend => circle(&ball(zero, 0.5), &bend()),
        Pair::BallInTube
        | Pair::RodAlongTube
        | Pair::RodRaised
        | Pair::WiderBall
        | Pair::WiderRod => circle(&beside(pair, x), &bend()),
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

/// **A ball or a rod off a torus's axis touches it along a circle of the tube
/// or along no curve**: with each condition of such a touch moved alone, the
/// touch is not ruled out, past it every member and the box is, and a box that
/// reaches it, or a pose in band, is not. Red where a condition is left out, or
/// answers on a reading it did not decide.
#[test]
fn a_tube_circle_is_ruled_out_by_any_one_condition_that_fails() {
    fn out<T: geom_core::Decide>(pair: Pair, x: T) -> bool {
        let (partner, bend) = (beside(pair, x), bend());
        let read = shown_off_every_tube_circle(&partner, &bend, band());
        let swapped = shown_off_every_tube_circle(&bend, &partner, band());
        assert_eq!(read, swapped, "{pair:?} in either order");
        read
    }
    let over = |pair, lo, hi| out(pair, Interval::from_bounds(lo, hi));
    for pair in [
        Pair::BallInTube,
        Pair::WiderBall,
        Pair::RodAlongTube,
        Pair::RodRaised,
        Pair::WiderRod,
    ] {
        assert!(!out(pair, 0.0), "{pair:?}: the touch");
        assert_ne!(said(pair, 0.0), Said::None, "{pair:?}: the touch");
        for (lo, hi) in [(0.05, 0.1), (-0.1, -0.05)] {
            assert!(over(pair, lo, hi), "{pair:?} over [{lo}, {hi}]");
            for x in [lo, 0.5 * (lo + hi), hi] {
                assert!(out(pair, x), "{pair:?} at {x}");
            }
        }
        for (lo, hi) in [(0.0, 0.1), (-0.1, 0.1)] {
            assert!(!over(pair, lo, hi), "{pair:?} over [{lo}, {hi}]");
        }
        assert!(!out(pair, 2.0 * band().zero()), "{pair:?} in band");
    }
    assert_eq!(said(Pair::BallInsideBend, 0.0), Said::None);
}

/// **One condition that fails answers past another in band**, whichever comes
/// first: a radius in band of the tube's, and the ball off the core, the rod
/// raised or leaning. Red where the first undecided condition is the answer.
#[test]
fn a_condition_that_fails_answers_past_one_in_band() {
    let near = 0.25 + 2.0 * band().zero();
    for partner in [
        ball_of([1.1, 0.0], near),
        ball_of([1.0, 0.1], near),
        rod_along_tube([0.1, 0.0], near),
        rod_along_tube([0.0, 0.1], near),
    ] {
        let read = shown_off_every_tube_circle(&partner, &bend(), band());
        assert!(read, "{partner:?}");
    }
}

/// **A ball or a rod that may stand on the ring's axis is not ruled out by
/// its radius**: a rod that fills the hole touches the ring along its inner
/// equator, though it is wider than the tube, and a ball there touches along a
/// parallel. Red where the pair is not asked to be off the axis first.
#[test]
fn a_pair_that_may_be_coaxial_is_not_ruled_out_by_its_radius() {
    let lean = Interval::from_bounds(0.0, 0.1);
    let zero = Interval::from_f64(0.0);
    let boxed = shown_off_every_tube_circle(&rod(frame([zero; 3], lean), 0.75), &bend(), band());
    assert!(!boxed, "over a box of tilts");
    for partner in [
        rod(frame([0.0; 3], 0.0), 0.75),
        rod(frame([2.0 * band().zero(), 0.0, 0.0], 0.0), 0.75),
        ball(0.0, 0.75),
    ] {
        let read = shown_off_every_tube_circle(&partner, &bend(), band());
        assert!(!read, "{partner:?}");
    }
    let along = coaxial_tangent(
        &rod(frame([0.0; 3], 0.0), 0.75),
        &bend(),
        fixture_lever(10.0),
        band(),
    );
    assert!(matches!(along, Ok(CoaxialRead::Along(_))), "{along:?}");
}

/// **A ball that touches the ring at one point touches it along no curve**,
/// which their gap, being closed, does not say: a hole's edge on the outer
/// circle of a fillet's whole torus is such a pair. Red where the pair is asked
/// by its gap alone.
#[test]
fn a_touch_at_a_point_is_told_by_the_radius() {
    let ball = ball_of([1.55, 0.0], 0.3);
    let read = coaxial_tangent(&ball, &bend(), fixture_lever(10.0), band());
    assert!(matches!(read, Ok(CoaxialRead::Unread)), "{read:?}");
    assert!(shown_off_every_tube_circle(&ball, &bend(), band()));
}

/// **A torus and another carrier off one axis are tangent nowhere where
/// their gap is clear**, apart, through one another or crossing, over a box as
/// at each member; and a touch, or a box that reaches one, is no such answer.
/// Red where the gap is not asked, or where a gap that closes answers.
#[test]
fn a_clear_gap_is_no_touch_whatever_the_pair() {
    fn pair<T: geom_core::Decide>(what: &str, x: T) -> (Surface<T>, Surface<T>) {
        let (zero, one) = (T::zero(), T::one());
        let (y, across) = (Vec3::new(zero, one, zero), Vec3::new(one, zero, zero));
        let ring = |x: T| Surface::Torus {
            frame: Frame::new(Point3::new(x, zero, zero), y, across),
            ring: RingTorus::fixture(one, lit(0.25), Tol::witness()),
        };
        let cone = Surface::Cone {
            frame: upright(x, lit(-1.0)),
            slope: ConeSlope::fixture_half_angle(T::pi() / lit(6.0)),
        };
        match what {
            "links" => (bend(), ring(one + x)),
            "rings crossing" => (bend(), ring(lit::<T>(1.95) + x)),
            "a ring that fills a hole" => {
                let large = Surface::Torus {
                    frame: upright(zero, zero),
                    ring: RingTorus::fixture(lit(0.5), lit(0.25), Tol::witness()),
                };
                (ring(one + x), large)
            }
            "a cone off the axis" => (cone, bend()),
            _ => panic!("no pair {what}"),
        }
    }
    fn read<T: geom_core::Decide>(what: &str, x: T) -> Said {
        let (a, b) = pair(what, x);
        let lever = fixture_lever(lit(10.0));
        let both = [(&a, &b), (&b, &a)].map(|(a, b)| {
            let read = coaxial_tangent(a, b, lever, band()).expect("the axes are read");
            assert!(matches!(read, CoaxialRead::OffAxis), "{what}: {read:?}");
            by_the_gap(a, b)
        });
        assert_eq!(both[0], both[1], "{what} in either order");
        both[0]
    }
    for (what, at) in [
        ("links", 0.0),
        ("rings crossing", 0.0),
        ("a cone off the axis", 0.2),
    ] {
        let over = read(what, Interval::from_bounds(at - 1e-3, at + 1e-3));
        assert_eq!(over, Said::None, "{what}");
        for x in [at - 1e-3, at, at + 1e-3] {
            assert_eq!(read(what, x), Said::None, "{what} at {x}");
        }
    }
    assert_ne!(read("a ring that fills a hole", 0.0), Said::None);
}
