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
//! cone's two lines, and an arc's signed distances read jointly in
//! `(ρ, h)`. Each encloses a distance to the WHOLE carrier, whose low end
//! is a distance to any face on it from below.

use geom_core::{CertifiedEnclosure, Interval, Point3, Real as _, Vec3};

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
/// ends (`unasked_ends`), saying so where it does. A bracket of a
/// place (a parameter, a point to read at), where any point serves, is
/// read off `unasked_ends` too.
pub(crate) fn low_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket()
        .map_or(f64::NEG_INFINITY, geom_core::Ends::lo)
}

/// **The high end of `x`, where its enclosure certifies** ([`low_end`]):
/// `+∞` where it does not, a high end that decides nothing.
pub(crate) fn high_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket()
        .map_or(f64::INFINITY, geom_core::Ends::hi)
}

/// **The least magnitude of `x`, from below** ([`low_end`],
/// [`high_end`]): zero where it straddles zero or does not certify.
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

/// **A cone's two signed forms at `p`, with their gradients**: in the
/// meridian plane through `p` the double cone is two whole lines through
/// the apex, `ρ cos α ∓ h sin α` (`ρ` the distance from the axis, `h`
/// along it from the apex), each a signed distance to its line; a cone
/// face's nappe is part of them, so the lesser magnitude is a distance to
/// the face's carrier from below. `None` for any other carrier.
pub fn cone_lines(
    surface: &Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<[(Interval, Vec3<Interval>); 2]> {
    let Surface::Cone { frame, half_angle } = surface else {
        return None;
    };
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let w = *p - o;
    let h = w.dot(a);
    let across = w - a * h;
    let rho = across.norm();
    let out = across * (Interval::from_f64(1.0) / rho);
    let (sin, cos) = half_angle.sin_cos();
    Some([
        (rho * cos - h * sin, out * cos - a * sin),
        (rho * cos + h * sin, out * cos + a * sin),
    ])
}

/// **An arc's signed distances to a carrier, enclosed over its span**,
/// read along the circle: a plane's, a sphere's, a cylinder's or a ring
/// torus's one, a cone's two in [`cone_lines`]' order. `None` for any other
/// carrier or curve.
///
/// With `o` and `a` the surface's frame origin and axis, the arc's height
/// `h = a·(c − o)` and its squared offset `|c − o|²` are each
/// `A + B cos θ + C sin θ` exactly in the circle's angle, read over the span
/// with the coefficients dotted first; `ρ² = |c − o|² − h²`, and each
/// distance is the carrier's own in `(ρ, h)`. A circle about the surface's
/// own axis so reads its distances to rounding however long the arc is, in
/// any pose, where its box, as thick as it is long, reads neither end. The
/// coefficients are read off the circle at `θ = 0`: its centre is the point
/// there plus its second derivative, `r·u` the second derivative negated,
/// `r·v` the first derivative.
#[must_use]
pub fn arc_forms(
    surface: &Surface<Interval>,
    carrier: &crate::Curve3<Interval>,
    (t0, t1): (f64, f64),
) -> Option<Vec<Interval>> {
    use crate::Conic as _;
    let (crate::Curve3::Circle(circle), Some(frame)) = (carrier, surface.frame()) else {
        return None;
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
    let square = || {
        mo.dot(mo) + ru.dot(ru) + Interval::from_f64(2.0) * (mo.dot(ru) * cos + mo.dot(rv) * sin)
    };
    let rho = || (square() - h.powi(2)).max(zero).sqrt();
    match surface {
        Surface::Plane { .. } => Some(vec![h]),
        Surface::Sphere { radius, .. } => Some(vec![square().max(zero).sqrt() - radius.get()]),
        Surface::Cylinder { radius, .. } => Some(vec![rho() - radius.get()]),
        Surface::Cone { half_angle, .. } => {
            let (s, c) = half_angle.sin_cos();
            let rho = rho();
            Some(vec![rho * c - h * s, rho * c + h * s])
        }
        Surface::Torus { ring, .. } => Some(vec![
            ((rho() - ring.major_radius()).powi(2) + h.powi(2)).sqrt() - ring.minor_radius(),
        ]),
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => None,
    }
}
