//! **The circle two cones on one axis cross in**: where two sides of a
//! section meet, a revolve or a bend sweeps a cone from each, about one
//! axis, and their corner sweeps the circle.
//!
//! The section value ([`crate::pair_section()`]) marches such a pair of two
//! apertures, and classifies none of one aperture. The circle is closed
//! form in both.

use geom::{Circle, Curve3, Frame, HalfAngle, Surface};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Size};

use crate::dihedral::decide;
use crate::extent::ExtentBall;

geom_core::decisions! {
    /// Where two cones about one axis cross.
    pub enum CoaxialConesRead {
        /// The two axes are one line.
        Axes,
        /// The two meridian lines part.
        MeridiansPart,
        /// The circle has a radius.
        Radius,
    }
}

fn cone<T: Real>(s: &Surface<T>) -> Option<(Frame<T>, HalfAngle<T>)> {
    match *s {
        Surface::Cone { frame, half_angle } => Some((frame, half_angle)),
        _ => None,
    }
}

/// **The circle two cones on one axis cross in, on the nappes `at`
/// stands beside**, on the first cone's own frame; `Ok(None)` for cones on
/// two axes or whose meridians on those nappes do not meet, and for any
/// other pair. Two such cones cross in up to two circles, and the point
/// chooses the nappes and is read for nothing else.
///
/// The axes are read across `reach` as one sum: how far they stand apart
/// there and what their lean adds.
///
/// # Errors
///
/// A reading in the band.
pub fn coaxial_cones_circle<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    at: Point3<T>,
    reach: ExtentBall<T>,
    band: Band,
) -> Result<Option<Curve3<T>>, Indeterminate> {
    let (Some((frame, half_angle)), Some((next, next_angle))) = (cone(a), cone(b)) else {
        return Ok(None);
    };
    let read =
        |name: CoaxialConesRead, x: T| decide(name, Margin::of(x), band).map_err(|e| e.erased());
    let (axis, apex) = (frame.axis(), frame.origin());
    let foot = reach.foot_on(frame.axis_line());
    let miss = next.axis_line().distance(foot)
        + axis.cross(next.axis()).norm() * reach.lever_from(foot).length();
    if read(CoaxialConesRead::Axes, miss)? != Sign::Zero {
        return Ok(None);
    }
    let tan = |(sin, cos): (T, T)| sin / cos;
    // Each cone's radius grows along the axis by its own slope, signed by
    // the nappe: `h·m₁ = (h − c)·m₂` at the circle.
    let one = T::one();
    let slope = |along: T, t: T| along.select_le_zero(-one, one) * t;
    let (h, c) = ((at - apex).dot(axis), (next.origin() - apex).dot(axis));
    let (m1, m2) = (
        slope(h, tan(half_angle.sin_cos())),
        slope(h - c, tan(next_angle.sin_cos())),
    );
    let parting = (m2 - m1).abs() * reach.lever_from(apex).length();
    if read(CoaxialConesRead::MeridiansPart, parting)? != Sign::Positive {
        return Ok(None);
    }
    let h = c * m2 / (m2 - m1);
    let radius = h * m1;
    if read(CoaxialConesRead::Radius, radius)? != Sign::Positive {
        return Ok(None);
    }
    Ok(Size::new(radius)
        .ok()
        .map(|radius| Curve3::Circle(Circle::new(frame.with_origin(apex + axis * h), radius))))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{RigidMotion, Tol, UnitVec3, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// The cone of slope `slope` with its apex at `apex`, along `axis`.
    fn cone(apex: (f64, f64, f64), axis: Vec3<f64>, slope: f64) -> Surface<f64> {
        let axis = UnitVec3::squared(axis);
        Surface::Cone {
            frame: Frame::of_motion(&RigidMotion::squared_about_stated(
                Point3::new(apex.0, apex.1, apex.2),
                axis,
                axis.orthonormal_basis().0,
            )),
            half_angle: HalfAngle::fixture(slope.atan()),
        }
    }

    fn circle(
        a: &Surface<f64>,
        b: &Surface<f64>,
        at: (f64, f64),
    ) -> [Result<Option<Curve3<f64>>, Indeterminate>; 2] {
        let at = Point3::new(at.0, 0.0, at.1);
        let half = Vec3::new(0.3, 0.3, 0.3);
        let reach = ExtentBall::of_box(at - half, at + half);
        [
            coaxial_cones_circle(a, b, at, reach, band()),
            coaxial_cones_circle(b, a, at, reach, band()),
        ]
    }

    /// The circle on the nappes the point stands beside, of one aperture
    /// and of two, however each cone's axis runs.
    #[test]
    fn two_cones_on_one_axis_cross_where_their_meridians_meet() {
        let up = Vec3::unit_z();
        let one = cone((0.0, 0.0, 0.0), up, 0.5);
        for (name, other, beside, want) in [
            // `0.5·h = 0.5·(4 − h)`.
            (
                "one aperture",
                cone((0.0, 0.0, 4.0), up, 0.5),
                (1.1, 1.9),
                (1.0, 2.0),
            ),
            (
                "run back",
                cone((0.0, 0.0, 4.0), -up, 0.5),
                (1.1, 1.9),
                (1.0, 2.0),
            ),
            // `0.5·h = 1·(3 − h)`, and `0.5·h = h − 3` past its apex.
            (
                "between the apexes",
                cone((0.0, 0.0, 3.0), up, 1.0),
                (0.9, 2.1),
                (1.0, 2.0),
            ),
            (
                "past both",
                cone((0.0, 0.0, 3.0), up, 1.0),
                (3.1, 5.9),
                (3.0, 6.0),
            ),
        ] {
            for circle in circle(&one, &other, beside) {
                let Ok(Some(Curve3::Circle(circle))) = circle else {
                    panic!("{name}: {circle:?}");
                };
                assert!((circle.radius() - want.0).abs() < 1e-13, "{name}");
                let miss = circle.frame().origin() - Point3::new(0.0, 0.0, want.1);
                assert!(miss.norm() < 1e-13, "{name}: {miss:?}");
            }
        }
    }

    /// Cones on two axes, cones whose meridians do not meet on those
    /// nappes, and cones of one apex cross in no circle there; axes three ε
    /// apart are undecided.
    #[test]
    fn other_cones_cross_in_no_circle() {
        let up = Vec3::unit_z();
        let one = cone((0.0, 0.0, 0.0), up, 0.5);
        for (name, other) in [
            ("beside it", cone((0.1, 0.0, 4.0), up, 0.5)),
            (
                "leaned",
                cone((0.0, 0.0, 4.0), Vec3::new(0.0, 0.1, 1.0), 0.5),
            ),
            ("along it", cone((0.0, 0.0, 1.0), up, 0.5)),
            ("one apex", cone((0.0, 0.0, 0.0), up, 1.0)),
        ] {
            for circle in circle(&one, &other, (1.0, 2.0)) {
                assert!(matches!(circle, Ok(None)), "{name}: {circle:?}");
            }
        }
        let off = cone((3.0 * band().zero(), 0.0, 4.0), up, 0.5);
        for circle in circle(&one, &off, (1.0, 2.0)) {
            let predicate = circle.err().and_then(|e| e.predicate);
            assert_eq!(predicate, Some(CoaxialConesRead::Axes.erased()));
        }
    }
}
