//! **The circle two cones on one axis cross in**: where two sides of a
//! section meet, a revolve or a bend sweeps a cone from each, about one
//! axis, and their corner sweeps the circle.
//!
//! The section value ([`crate::pair_section()`]) marches such a pair of two
//! apertures, and classifies none of one aperture. The circle is closed
//! form in both.

use geom::{Circle, Curve3, Surface};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, Size};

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
    let (
        &Surface::Cone { frame, half_angle },
        &Surface::Cone {
            frame: next,
            half_angle: next_angle,
        },
    ) = (a, b)
    else {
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
