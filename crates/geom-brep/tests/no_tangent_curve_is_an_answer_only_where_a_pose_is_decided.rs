//! **That two carriers touch along no curve is an answer only where a
//! definite reading of their pose says it** (`geom_brep::Crossed`,
//! `geom_brep::CoaxialRead`): over a box that decides the pose every member
//! has the answer, a box that reaches the touch leaves it undecided, and a
//! pair that may touch along a curve nothing reads is unread, wherever it
//! stands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Cone, ConeSlope, Frame, Radius, RingTorus, Surface};
use geom_brep::{
    CoaxialRead, Crossed, ExtentBall, TangentLocus, TangentLocusError, TorusTorusPose,
    coaxial_tangent, shown_off_every_tube_circle, tangent_curve, tangent_locus,
};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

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
/// `up` and leaning out of the core's plane by `lean`. Its frame stands two
/// along it, so that nothing but its line says where it passes the ring.
fn rod_along_tube<T: geom_core::Decide>([up, lean]: [T; 2], r: T) -> Surface<T> {
    let (zero, one) = (T::zero(), T::one());
    let along = Vec3::new(zero, lean.cos(), lean.sin());
    let from = Point3::new(one, zero, up) + along * lit(2.0);
    let down = Frame::new(from, along, Vec3::new(one, zero, zero));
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

/// What [`tangent_curve`] says, as a word, in either order.
fn by_the_door<T: geom_core::Decide>(a: &Surface<T>, b: &Surface<T>) -> Said {
    let both = [(a, b), (b, a)].map(|(a, b)| {
        match tangent_curve(a, b, fixture_lever(lit(10.0)), band()) {
            Ok(CoaxialRead::Along(_)) => Said::Along,
            Ok(CoaxialRead::NoCurve) => Said::None,
            Ok(CoaxialRead::Unread) => Said::Unread,
            Err(_) => Said::Undecided,
        }
    });
    assert_eq!(both[0], both[1], "in either order: {a:?}, {b:?}");
    both[0]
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
    let circle = by_the_door::<T>;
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
        let cone = Surface::Cone(Cone::at_apex(
            upright(x, lit(-1.0)),
            ConeSlope::fixture_half_angle(T::pi() / lit(6.0)),
        ));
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
            "rings on one circle of the tube" => {
                let frame = upright(x + lit(2.0), zero);
                let ring = RingTorus::fixture(one, lit(0.25), Tol::witness());
                (bend(), Surface::Torus { frame, ring })
            }
            "a cone's apex on the ring" => {
                let (frame, slope) = (upright(one, lit(0.25)), T::pi() / lit(6.0));
                let slope = ConeSlope::fixture_half_angle(slope);
                (Surface::Cone(Cone::at_apex(frame, slope)), bend())
            }
            "a cone off the axis" => (cone, bend()),
            _ => panic!("no pair {what}"),
        }
    }
    fn read<T: geom_core::Decide>(what: &str, x: T) -> Said {
        let (a, b) = pair(what, x);
        let coaxial = coaxial_tangent(&a, &b, fixture_lever(lit(10.0)), band());
        assert!(
            matches!(coaxial, Ok(CoaxialRead::Unread)),
            "{what}: {coaxial:?}"
        );
        by_the_door(&a, &b)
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
    for what in [
        "a ring that fills a hole",
        "rings on one circle of the tube",
        "a cone's apex on the ring",
    ] {
        assert_eq!(read(what, 0.0), Said::Unread, "{what}");
    }
}

/// **A clear gap leaves its answer alone on the record**, over a box as at its
/// members, whichever way it is shown: two rings some 11 nm off a tangency,
/// where one core's sweep ends on a cell that the box does not decide and the
/// other core's is clear, and two rings on one axis, whose box of tilts leaves
/// open whether they are. The door says one word for each. The first stands
/// that far off by its digits, so the band is the row's own and not the run's.
/// Red where the core that did not answer, or the open
/// tilt, stays beside the answer, or where a shared axis is told on the record.
#[test]
fn a_clear_gap_leaves_its_answer_alone() {
    fn ring<T: geom_core::Decide>(frame: Frame<T>, [big, tube]: [f64; 2]) -> Surface<T> {
        let ring = RingTorus::fixture(lit(big), lit(tube), Tol::witness());
        Surface::Torus { frame, ring }
    }
    fn row_band() -> Band {
        Band::linear_at(Tol::witness(), 1e-9).unwrap()
    }
    fn beside<T: geom_core::Decide>(x: T) -> [Surface<T>; 2] {
        let (zero, half) = (T::zero(), T::pi() * lit(0.5));
        [
            ring(upright(zero, zero), [40.0, 38.0]),
            ring(
                frame([lit::<T>(22.1748795) + x, lit(-21.87928999), zero], half),
                [46.74417104, 34.68511005],
            ),
        ]
    }
    fn turned<T: geom_core::Decide>([a, b]: [Surface<T>; 2]) -> [Surface<T>; 2] {
        [b, a]
    }
    fn above<T: geom_core::Decide>(lean: T) -> [Surface<T>; 2] {
        let zero = T::zero();
        [
            bend(),
            ring(frame([zero, zero, lit(1.0)], lean), [1.0, 0.25]),
        ]
    }
    fn left<R>(work: impl FnOnce() -> R) -> (R, Recorded) {
        let bracket = Bracket::open();
        let out = work();
        (out, bracket.finish())
    }
    fn door<T: geom_core::Decide>([a, b]: [&Surface<T>; 2]) -> Recorded {
        let lever = fixture_lever(lit(10.0));
        let (read, record) = left(|| tangent_curve(a, b, lever, row_band()));
        assert!(matches!(read, Ok(CoaxialRead::NoCurve)), "{read:?}");
        record
    }
    fn pose<T: geom_core::Decide>([a, b]: [&Surface<T>; 2]) -> Recorded {
        let (read, record) = left(|| TorusTorusPose::decide(a, b, row_band()));
        assert!(matches!(read, Some(Ok(_))), "{read:?}");
        record
    }
    let said = door(beside(0.0).each_ref());
    assert_eq!((said.verdicts.len(), said.escalations.len()), (1, 0));
    let w = 1e-9;
    let over = Interval::from_bounds(-w, w);
    for order in [false, true] {
        let boxed = if order {
            beside(over)
        } else {
            turned(beside(over))
        };
        let whole = pose(boxed.each_ref());
        assert_eq!(whole.escalations, [], "the pose, {order}");
        assert_eq!(door(boxed.each_ref()), said, "{order}");
        for x in [-w, 0.0, w] {
            let member = if order { beside(x) } else { turned(beside(x)) };
            assert_eq!(pose(member.each_ref()), whole, "{order} at {x:e}");
            assert_eq!(door(member.each_ref()), said, "{order} at {x:e}");
        }
    }
    let leans = Interval::from_bounds(0.0, 0.1);
    assert_eq!(door(above(leans).each_ref()), said, "over a box of tilts");
    for lean in [0.0, 0.05, 0.1] {
        assert_eq!(door(above(lean).each_ref()), said, "leaning {lean}");
    }
}
