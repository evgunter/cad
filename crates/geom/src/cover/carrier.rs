//! **What main's readings do not hold of a point's or an arc's distance
//! to a carrier**, for the part reading beside two faces' shared cells
//! (`topo::clearance`'s part distance). A point's signed distance and
//! normal off a plane, a sphere, a cylinder or a ring torus, and the
//! carrier's reach, are `geom_brep::curve_face::carrier_distance`'s
//! (`distance`, `reach`); a piece's range off a carrier at a level is
//! its cover's range about the level's sites ([`Surface::level_over`],
//! [`Cover::range_about`](crate::cover::Cover::range_about)); a piece's
//! height off a plane is its support along the normal
//! ([`Cover::range_along`](crate::cover::Cover::range_along)). What is
//! left lives here, in the cover's home (`[one-way.readings]`): the
//! distance to a surface of revolution in its meridian half-plane
//! ([`Meridian`]), the cone's two lines with their gradients, and an arc
//! read in the half-plane. Each bounds the distance to the WHOLE carrier
//! from below, so a distance to any face on it from below.

use geom_core::{CertifiedEnclosure, Interval, Point3, Real, Vec3};

use crate::Surface;

/// **The low end of `x`, where its enclosure certifies**
/// ([`CertifiedEnclosure::certified_bracket`]): `−∞` where it does not, a
/// low end that decides nothing.
///
/// **When a clamped enclosure's ends are a reading.** A clamped (`Trv`)
/// enclosure brackets only the values its computation defined. Of an
/// expression whose true value may lie outside an operation's domain,
/// that is a different expression from the one asked, and its ends are
/// no reading of it: these helpers read none. Of an expression whose
/// true value lies in the domain of every operation that computes it (a
/// distance: a norm, a square root of a sum of squares, an affine form
/// of a point), the clamp says only that the enclosure's overestimate
/// crossed a domain's edge, and the defined values still bracket the
/// true one: a reader of such a value may read the clamped bracket's
/// ends (`structure_bracket`), saying so where it does. A bracket of a
/// place (a parameter, a point to read at), where any point serves, is
/// read off `structure_bracket` too.
pub(crate) fn low_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket().map_or(f64::NEG_INFINITY, |(l, _)| l)
}

/// **The high end of `x`, where its enclosure certifies** ([`low_end`]):
/// `+∞` where it does not, a high end that decides nothing.
pub(crate) fn high_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket().map_or(f64::INFINITY, |(_, h)| h)
}

/// **The least magnitude of `x`, from below** ([`low_end`],
/// [`high_end`]): zero where it straddles zero or does not certify, and
/// always finite, since an enclosure's low end is rounded down.
pub fn least_magnitude<T: CertifiedEnclosure>(x: T) -> f64 {
    let (l, h) = (low_end(x), high_end(x));
    if l > 0.0 {
        l
    } else if h < 0.0 {
        -h
    } else {
        0.0
    }
}

/// **The curve in the half-plane of `ρ` and `h` that a surface of
/// revolution's meridian is part of**: `ρ` the distance from the
/// surface's axis, `h` the height along it from its frame's origin. A
/// point's distance to the surface is a function of the two alone, and is
/// at least the distance ([`Self::signed`]) to the whole of this curve.
/// The one home of that distance's closed forms.
#[derive(Clone, Copy, Debug)]
pub enum Meridian<T> {
    /// A circle of radius `minor` about `(major, 0)`: a ring torus's
    /// meridian, and a spindle sheet's with `major` signed. A sheet's is
    /// the part in `ρ ≥ 0`, and where the circle's nearest point is not on
    /// that part the sheet stands farther than the circle.
    Circle {
        /// The centre's distance from the axis, negative for a lemon.
        major: T,
        /// The circle's radius.
        minor: T,
    },
    /// The line `ρ = radius`: a cylinder's.
    Wall {
        /// The cylinder's radius.
        radius: T,
    },
    /// The two lines `ρ cos = ±h sin` through the apex: a cone's, one for
    /// each nappe.
    Lines {
        /// The half-angle's sine.
        sin: T,
        /// The half-angle's cosine.
        cos: T,
    },
}

impl<T: Real> Meridian<T> {
    /// `surface`'s; `None` for a carrier that is not a surface of
    /// revolution, and for a sphere, whose distance is a function of the
    /// distance from its centre and is read there, about no axis
    /// ([`Surface::level_over`]).
    #[must_use]
    pub fn of(surface: &Surface<T>) -> Option<Self> {
        match surface {
            Surface::Torus { ring, .. } => Some(Self::Circle {
                major: ring.major_radius(),
                minor: ring.minor_radius(),
            }),
            Surface::Spindle { sheet, .. } => Some(Self::Circle {
                major: sheet.major_radius(),
                minor: sheet.minor_radius(),
            }),
            Surface::Cylinder { radius, .. } => Some(Self::Wall {
                radius: radius.get(),
            }),
            Surface::Cone { half_angle, .. } => {
                let (sin, cos) = half_angle.sin_cos();
                Some(Self::Lines { sin, cos })
            }
            Surface::Sphere { .. }
            | Surface::Plane { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// The signed distance from `(rho, h)` to the curve, positive on the
    /// side away from a circle's centre or the axis; for a cone the
    /// distances to its two lines, whose lesser magnitude is the distance.
    #[must_use]
    pub fn signed(self, rho: T, h: T) -> (T, Option<T>) {
        match self {
            Self::Circle { major, minor } => {
                (((rho - major).powi(2) + h.powi(2)).sqrt() - minor, None)
            }
            Self::Wall { radius } => (rho - radius, None),
            Self::Lines { sin, cos } => (rho * cos - h * sin, Some(rho * cos + h * sin)),
        }
    }
}

impl Meridian<Interval> {
    /// The distance from every point of `(rho, h)` to the curve, from
    /// below.
    #[must_use]
    pub fn off(self, rho: Interval, h: Interval) -> f64 {
        let (one, other) = self.signed(rho, h);
        let one = least_magnitude(one);
        other.map_or(one, |other| one.min(least_magnitude(other)))
    }
}

/// **A cone's two signed forms at `p`, with their gradients**
/// ([`Meridian::Lines`]): a cone face's nappe is part of the two lines, so
/// the lesser magnitude is a distance to the face's carrier from below.
/// `None` for any other carrier.
pub fn cone_lines(
    surface: &Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<[(Interval, Vec3<Interval>); 2]> {
    let (frame, meridian) = (surface.frame()?, Meridian::of(surface)?);
    let Meridian::Lines { sin, cos } = meridian else {
        return None;
    };
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let w = *p - o;
    let h = w.dot(a);
    let across = w - a * h;
    let rho = across.norm();
    let out = across * (Interval::from_f64(1.0) / rho);
    let (one, other) = meridian.signed(rho, h);
    Some([(one, out * cos - a * sin), (other?, out * cos + a * sin)])
}

/// **An arc's distance off a surface of revolution, from below**, read
/// jointly in `(ρ, h)` along the circle: zero for a carrier with no
/// [`Meridian`], and for any other piece ([`circle_off_round`]).
#[must_use]
pub fn arc_off_round(
    surface: &Surface<Interval>,
    carrier: &crate::Curve3<Interval>,
    span: (f64, f64),
) -> f64 {
    match carrier {
        crate::Curve3::Circle(circle) => circle_off_round(surface, circle, span),
        _ => 0.0,
    }
}

/// **An arc of a circle's distance off a surface of revolution, from
/// below, read along the circle**: with `o` and `a` the
/// surface's frame origin and axis, the arc's height `h = a·(c − o)` and
/// its squared offset `|c − o|²` are each `A + B cos θ + C sin θ` exactly
/// in the circle's angle, read over the span with the coefficients dotted
/// first; `ρ² = |c − o|² − h²`, and the distance is read in `(ρ, h)`
/// ([`Meridian::off`]): the arc's range about a torus's core reads
/// it through the axis line and the support apart, which a posed arc
/// over the tube does not clear. A circle about the
/// surface's own axis reads its distance however long the arc is, in any
/// pose, where a box of it reads none. The coefficients are read off the
/// circle at `θ = 0`: its centre is the point there plus its second
/// derivative, `r·u` the second derivative negated, `r·v` the first
/// derivative. Zero for a carrier with no [`Meridian`].
fn circle_off_round(
    surface: &Surface<Interval>,
    circle: &crate::Circle<Interval>,
    (t0, t1): (f64, f64),
) -> f64 {
    use crate::Conic as _;
    let (Some(frame), Some(meridian)) = (surface.frame(), Meridian::of(surface)) else {
        return 0.0;
    };
    let zero = Interval::from_f64(0.0);
    let (p0, d1, d2) = (
        circle.point_at(zero),
        circle.derivative_at(zero),
        circle.second_derivative_at(zero),
    );
    let ru = Vec3::new(zero - d2.x, zero - d2.y, zero - d2.z);
    let rv = d1;
    let m = p0 + d2;
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let mo = m - o;
    let theta = Interval::from_bounds(t0, t1);
    let (cos, sin) = (theta.cos(), theta.sin());
    let h = a.dot(mo) + a.dot(ru) * cos + a.dot(rv) * sin;
    let r2 = ru.dot(ru);
    let w2 = mo.dot(mo) + r2 + Interval::from_f64(2.0) * (mo.dot(ru) * cos + mo.dot(rv) * sin);
    let rho = (w2 - h.powi(2)).max(zero).sqrt();
    meridian.off(rho, h)
}

#[cfg(test)]
mod tests {
    use super::least_magnitude;
    use geom_core::{Interval, Real as _};

    /// **A least magnitude is finite**, on either side of zero, where the
    /// quantity overflows and where it is no number.
    #[test]
    fn a_least_magnitude_is_finite() {
        let big = Interval::from_f64(f64::MAX);
        for x in [big * big, -(big * big), Interval::from_f64(f64::INFINITY)] {
            assert!(least_magnitude(x).is_finite(), "{x:?}");
        }
    }
}
