//! **A short piece of an ellipse or a spiric, by its middle and its rate**
//! ([`super::about_its_middle`]): its box holds the piece's points, each taken
//! from the curve's closed form written out here and not from the kernel's
//! evaluator, so an error the two readings share shows; and it is about as wide
//! as the piece is long.

use geom::Curve3;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, RigidMotion, Vec3};

use super::{Stretch, farthest_from_vertex};

/// How far a point of the written-out forms may stand off by its own rounding:
/// no coordinate here is past 10.
const ROUNDING: f64 = 1e-14;

/// The points of a piece at 33 places, `at` each, that its box does not hold.
fn missed(s: &Stretch<'_>, (from, to): (f64, f64), at: impl Fn(f64) -> Point3<f64>) -> usize {
    let holds = |x: f64, held: Interval| held.lo() - ROUNDING <= x && x <= held.hi() + ROUNDING;
    let places = (0..=32).map(|k| from + (to - from) * f64::from(k) / 32.0);
    places
        .map(at)
        .filter(|p| !(holds(p.x, s.enc.x) && holds(p.y, s.enc.y) && holds(p.z, s.enc.z)))
        .count()
}

/// The parameter of [`long_ellipse`]'s tip.
fn tip(a: f64) -> f64 {
    1.0 / a.sqrt()
}

/// The ellipse of half-axes `a` along `z` and 1 along `y`, held at the point
/// [`tip`] before its tip, half a unit under it, over a box that moves it by
/// `wide` either way.
fn long_ellipse(a: f64, wide: f64) -> Curve3<Interval> {
    let iv = |x: f64| Interval::from_bounds(x - wide, x + wide);
    let exact = |x: f64| Interval::from_bounds(x, x);
    let (sin, cos) = (-tip(a)).sin_cos();
    let frame = geom::Frame::new(
        Point3::new(iv(1.0), iv(0.0), iv(0.5)),
        Vec3::new(exact(-1.0), exact(0.0), exact(0.0)),
        Vec3::new(exact(0.0), exact(0.0), exact(1.0)),
    );
    let size = |x: f64| geom_core::Size::fixture(exact(x));
    let held = geom::Ellipse::anchored_at(frame, (size(a), size(1.0)), (exact(cos), exact(sin)));
    Curve3::Ellipse(held)
}

/// [`long_ellipse`]'s point at `t`, moved by `off`: from the point it is held
/// at, by the half-angle forms, in which nothing cancels.
fn on_long_ellipse(a: f64, off: f64, t: f64) -> Point3<f64> {
    let (sin, cos) = (-tip(a)).sin_cos();
    let (dcos, dsin) = (-2.0 * (0.5 * t).sin().powi(2), t.sin());
    let along = a * (cos * dcos - sin * dsin);
    let across = sin * dcos + cos * dsin;
    Point3::new(1.0 + off, across + off, 0.5 + along + off)
}

/// **The first `1e-8` past the tip is held within `1.1e-8` of the tip, and not
/// of a point `2e-9` before it**, at half-axes `1e4`, `1e5` and `1e6`, still and
/// over a box a hundredth of the piece wide: the farthest point of the piece
/// stands `1e-8` from the one and `1.2e-8` from the other. And the box holds the
/// points of the piece, and of the one that ends at the tip, and of each member
/// at the ends of the box.
///
/// Red where the piece is read by its form over the range alone, whose box is
/// `√a` times too tall; or if the rate is read at the middle, or over the first
/// or the last half of the range, since the speed is greatest at the far end of
/// the one piece and at the near end of the other. Over the middle half it would
/// hold still: the size of a sine is concave, so the mean of an outer half is no
/// more than the rate at the middle of that half.
#[test]
fn a_short_piece_of_a_long_ellipse_is_as_near_as_it_is_long() {
    let (long, level) = (1e-8, 1.1e-8);
    for a in [1e4, 1e5, 1e6] {
        for wide in [0.0, 1e-10] {
            let (carrier, tip) = (long_ellipse(a, wide), tip(a));
            let s = Stretch::of(&carrier, (tip, tip + long)).unwrap();
            let at = |t: f64| carrier.eval(Interval::from_bounds(t, t));
            let far = |v: &Point3<Interval>| farthest_from_vertex(v, &s);
            assert!(
                far(&at(tip)) <= level,
                "{a:e}, {wide:e}: {:e}",
                far(&at(tip))
            );
            let before = at(tip - 0.2 * long);
            assert!(far(&before) > level, "{a:e}, {wide:e}: {:e}", far(&before));
            // A longer piece bends by more than the points' rounding.
            for long in [long, 1e-6, 1e-5] {
                for span in [(tip, tip + long), (tip - long, tip)] {
                    let s = Stretch::of(&carrier, span).unwrap();
                    for off in [-wide, wide] {
                        assert_eq!(
                            missed(&s, span, |t| on_long_ellipse(a, off, t)),
                            0,
                            "{a:e}, moved {off:e}, over {span:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **A short piece of a spiric is held with every point of it**: of the ring
/// torus of radii 3 and 1, cut a half and nearly 2 off its axis, where the oval
/// all but pinches at `v = π`; each of its two ovals, at rest and turned. The
/// point at `v` is written out: `offset` along `u`, `√((ρ − offset)(ρ + offset))`
/// across, `ρ = 3 + cos v`, and `sin v` along the axis. The pieces run up to and
/// away from the places the rate is greatest, so its greatest is at the near end
/// of some and at the far end of others.
///
/// Red if the rate is read at the middle, or over the first, the last or the
/// middle half of the range (the last on the pieces a tenth long beside the
/// pinch, where the rate grows ever faster), or if the step is taken from the
/// range's start.
#[test]
fn a_short_piece_of_a_spiric_is_held_with_every_point_of_it() {
    const PI: f64 = core::f64::consts::PI;
    let turned = RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .unwrap();
    for (pose, motion) in [("at rest", RigidMotion::identity()), ("turned", turned)] {
        // The oval across `axis × u` from the axis, either way about.
        for side in [1.0, -1.0] {
            for offset in [0.5, 1.999] {
                let axis = Vec3::unit_z() * side;
                let frame = geom::Frame::new(Point3::origin(), axis, Vec3::unit_x());
                let carrier = Curve3::Spiric {
                    frame: frame.moved(&motion),
                    ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                    offset,
                }
                .fixture_at(geom_core::lift::Certified);
                let at = |v: f64| {
                    // `ρ − offset`, in which nothing cancels at the pinch.
                    let short = (2.0 - offset) + 2.0 * (0.5 * v).cos().powi(2);
                    let across = (short * (3.0 + v.cos() + offset)).sqrt();
                    let p = Point3::new(offset, side * across, side * v.sin());
                    motion.transform_point(p)
                };
                for from in [0.0, 0.7, 1.6, 2.4, PI - 0.05, PI - 0.01, PI, PI + 0.04, 4.0] {
                    for long in [1e-4, 1e-2, 0.1] {
                        let span = (from, from + long);
                        let s = Stretch::of(&carrier, span).unwrap();
                        assert_eq!(
                            missed(&s, span, at),
                            0,
                            "{pose}, side {side}, offset {offset}, over {span:?}"
                        );
                    }
                }
            }
        }
    }
}
