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
//! ([`Meridian`], a spheroid's from below by [`off_meridian`]), the cone's two lines with their gradients, and an arc's
//! signed distances read jointly in `(ρ, h)`. Each encloses a distance to
//! the WHOLE carrier, whose low end is a distance to any face on it from
//! below.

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

/// **The signed distance of the point `(ρ, h)` from the line through the
/// origin that climbs at the angle of sine `sin` and cosine `cos` off the
/// axis `ρ = 0`**, positive on the side away from the axis: the one home of
/// the form, for a cone's lines ([`Meridian::Lines`]) and for whatever a
/// region is measured off ([`MeridianLine`](super::MeridianLine)).
pub(super) fn off_meridian_line<T: Real>((sin, cos): (T, T), (rho, h): (T, T)) -> T {
    rho * cos - h * sin
}

/// **The curve in the half-plane of `ρ` and `h` that a surface of
/// revolution's meridian is part of**: `ρ` the distance from the
/// surface's axis, `h` the height along it from its frame's origin. A
/// point's distance to the surface is a function of the two alone, and is
/// at least the distance ([`Self::signed`]) to the whole of this curve.
/// The one home of that distance's closed forms.
#[derive(Clone, Copy, Debug)]
pub enum Meridian<T: Real> {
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
    /// The two lines `(ρ ∓ r) cos = ±h sin` through the apex: a cone's of
    /// radius `r` at `h = 0`, one for each nappe.
    Lines {
        /// The radius at `h = 0`.
        radius: T,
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
    /// ([`Surface::level_over`]). `None` for a spheroid: a point's distance
    /// to an ellipse is a quartic's root, and it is read from below alone
    /// ([`off_meridian`]). An elliptic cylinder is no surface of revolution.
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
            Surface::Cone(cone) => {
                let (sin, cos) = cone.slope().sin_cos();
                let radius = cone.radius();
                Some(Self::Lines { radius, sin, cos })
            }
            Surface::Sphere { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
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
            Self::Lines { radius, sin, cos } => (
                off_meridian_line((sin, cos), (rho - radius, h)),
                Some(off_meridian_line((-sin, cos), (rho + radius, h))),
            ),
        }
    }
}

impl Meridian<Interval> {
    /// The distance from every point of `(rho, h)` to the curve, from
    /// below.
    fn off(self, rho: Interval, h: Interval) -> f64 {
        let (one, other) = self.signed(rho, h);
        let one = least_magnitude(one);
        other.map_or(one, |other| one.min(least_magnitude(other)))
    }
}

/// **The distance from every point of `(rho, h)` to a whole surface of
/// revolution, from below**: `rho` from its axis and `h` along it from its
/// frame's origin. A spheroid's is [`off_spheroid`]; zero for a carrier with
/// no reading in its meridian half-plane ([`Meridian::of`]).
#[must_use]
pub fn off_meridian(surface: &Surface<Interval>, rho: Interval, h: Interval) -> f64 {
    match surface {
        Surface::Spheroid { radii, .. } => low_end(off_spheroid(*radii, rho.powi(2), h)).max(0.0),
        _ => Meridian::of(surface).map_or(0.0, |meridian| meridian.off(rho, h)),
    }
}

/// **The length a point of the surface is rounded at beside its place from
/// the frame's origin**: a sphere's and a cylinder's radius, a torus's outer
/// radius, an elliptic cylinder's and a spheroid's greatest, a cone's at the
/// circle it is held by. Zero for a plane, `None` for a spline, which has no
/// such origin.
pub fn own_size<T: Real>(surface: &Surface<T>) -> Option<T> {
    match surface {
        Surface::Plane { .. } => Some(T::zero()),
        // The radius it is held at.
        Surface::Cone(cone) => Some(cone.radius()),
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => Some(radius.get()),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (major, minor) = surface.revolved_radii();
            Some(major.abs() + minor)
        }
        Surface::EllipticCylinder { section, .. } => Some(section.greatest()),
        Surface::Spheroid { radii, .. } => Some(radii.greatest()),
        Surface::Nurbs(_) | Surface::Approx(_) => None,
    }
}

/// **A point's distance from a spheroid of `radii`, from below**; `rho_sq`
/// the square of its distance from the axis, `h` its height along it from
/// the centre. The distance itself is a root of a quartic. Never certainly
/// past zero where the point is on the spheroid.
///
/// It meets the distance to first order on both sides, at depths small
/// against the least radius of curvature `R = m²/M`; inside, by a depth of
/// that size, it reads little of it. So it shows a point clear of the
/// spheroid and never on it, which [`to_spheroid`] reads.
///
/// With `σ = √(ρ²/a² + h²/c²)` and `∇ = (ρ/a², h/c²)`, the point is the
/// surface's `s = p/σ` scaled by `σ` about the centre, and the normal at `s`
/// is `n = ∇/|∇|`, on which `s` stands `σ/|∇|` out. `m` and `M` are the
/// lesser and the greater radius. The greatest of three, each a bound:
/// - Outside, the spheroid lies behind its tangent plane at `s`, and `p`
///   stands `(σ − 1)·σ/|∇|` before it, taken without its factor `σ ≥ 1`.
/// - Inside, the spheroid holds the hull of `s` and the ball of radius `m`
///   about the centre, so the ball of radius `(1 − σ)·m` about `p`.
/// - Inside, it holds the ball that touches it at `s` with its least radius
///   of curvature `R = m²/M` (a ball of that radius rolls inside, by
///   Blaschke), and with `w = s − p = (1 − σ)·s` the point stands
///   `R − |R·n − w|` in from that, which is at least `n·w − w²/2R` where
///   that is positive.
///
/// Two quotients have no value at the centre. `|∇|` is taken with
/// `(1 − σ)/m` more, and `|s|²` as `|p|² + M²·(1 − σ²)`, both no less than
/// they are, equal on the surface, and defined everywhere. The first is at
/// least `1/M`, as `|∇| ≥ σ/M`, which is stated so that a box about the
/// centre does not lose it.
pub fn off_spheroid<T: Real>(radii: crate::SpheroidRadii<T>, rho_sq: T, h: T) -> T {
    let (one, two) = (T::one(), T::from_f64(2.0));
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    let (least, greatest) = (radii.least(), radii.greatest());
    // `ρ²/a²` and `h²/c²`.
    let (across, along) = (rho_sq / a.powi(2), (h / c).powi(2));
    let short = one - (across + along);
    let scale = (across + along).sqrt();
    // `1 − σ`, and what of it is inside.
    let inward = short / (one + scale);
    let deep = inward.max(T::zero());
    let slope =
        ((across / a.powi(2) + along / c.powi(2)).sqrt() + deep / least).max(one / greatest);
    let ball = inward * least;
    let radius = radii.least_curvature_radius();
    let reach_sq = rho_sq + h.powi(2) + greatest.powi(2) * short.max(T::zero());
    let rolled = inward * (scale / slope - deep * reach_sq / (two * radius));
    (T::zero() - inward / slope).max(ball).max(rolled)
}

/// **A point's distance from a spheroid of `radii`, from above**: its
/// distance to one of the spheroid's points, by which it is no farther.
///
/// The point read to is a foot by one step. With `G = (ρ²/a² + h²/c² − 1)/2`,
/// the step `p − ∇G·G/|∇G|²` lands within the second order of the foot, and
/// drawn along its ray from the centre it lands on the spheroid: within a
/// thirtieth of the distance at depths to half the least radius of
/// curvature, at any ratio of the radii. The ray from `p` itself would not
/// do: its offset is up to half of `a/c + c/a` times the distance.
///
/// Where `p` or the step is less than a quarter of the way out from the
/// centre to the spheroid, the point read to is the nearer of a pole and an
/// equator's point, so the centre has a reading too. Those depths' points are
/// at least half way out.
pub fn to_spheroid<T: Real>(
    frame: crate::Frame<T>,
    radii: crate::SpheroidRadii<T>,
    p: Point3<T>,
) -> T {
    let (q, axis) = (p - frame.origin(), frame.axis());
    let h = q.dot(axis);
    let rho = (q - axis * h).norm();
    let (one, half, least_out) = (T::one(), T::from_f64(0.5), T::from_f64(0.25));
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    // How far out from the centre, the spheroid at one.
    let out = |rho: T, h: T| ((rho / a).powi(2) + (h / c).powi(2)).sqrt();
    let apart = |rho: T, h: T| (rho.powi(2) + h.powi(2)).sqrt();
    let scale = out(rho, h);
    let (across, along) = (rho / a.powi(2), h / c.powi(2));
    // `|∇G| ≥ σ/M`, so from a quarter of the way out the floor is never the greater.
    let floor = (least_out / radii.greatest()).powi(2);
    let step = (scale.powi(2) - one) * half / (across.powi(2) + along.powi(2)).max(floor);
    let (at_rho, at_h) = (rho - across * step, h - along * step);
    let landed = out(at_rho, at_h);
    let drawn = landed.max(least_out);
    let foot = apart(rho - at_rho / drawn, h - at_h / drawn);
    let coarse = apart(rho - a, h).min(apart(rho, h.abs() - c));
    (least_out - scale.min(landed)).select_le_zero(foot, coarse)
}

/// **A point beside a spheroid of `radii`**: [`to_spheroid`] signed, out
/// along the normal, and a point of the spheroid with the unit normal there.
/// The spheroid lies behind the plane through that point square to that
/// normal, so `p`'s height over the plane is no more than its signed
/// distance, wherever `p` is.
///
/// The point is the one that the distance reads to, and where the step lands
/// less than a quarter of the way out it is the pole that the axis points
/// to: a point drawn from so deep would not be on the spheroid, and its
/// plane would bound nothing.
pub fn beside_spheroid<T: Real>(
    frame: crate::Frame<T>,
    radii: crate::SpheroidRadii<T>,
    p: Point3<T>,
) -> (T, Point3<T>, Vec3<T>) {
    let (q, axis) = (p - frame.origin(), frame.axis());
    let h = q.dot(axis);
    let across = q - axis * h;
    let (one, half, least_out) = (T::one(), T::from_f64(0.5), T::from_f64(0.25));
    let (a2, c2) = (
        radii.equatorial_radius().powi(2),
        radii.polar_radius().powi(2),
    );
    let rho_sq = across.norm_squared();
    let scale_sq = rho_sq / a2 + h.powi(2) / c2;
    // The step as [`to_spheroid`] takes it, on each part of the offset.
    let floor = (least_out / radii.greatest()).powi(2);
    let slope_sq = rho_sq / a2.powi(2) + h.powi(2) / c2.powi(2);
    let step = (scale_sq - one) * half / slope_sq.max(floor);
    let (by_across, by_along) = (one - step / a2, one - step / c2);
    let landed = (rho_sq * by_across.powi(2) / a2 + (h * by_along).powi(2) / c2).sqrt();
    let drawn = landed.max(least_out);
    let deep = least_out - landed;
    let level = across * deep.select_le_zero(by_across / drawn, T::zero());
    let up = deep.select_le_zero(h * by_along / drawn, radii.polar_radius());
    let off = to_spheroid(frame, radii, p);
    let normal = (level / a2 + axis * (up / c2)).normalize();
    (
        (one - scale_sq).select_le_zero(off, T::zero() - off),
        frame.origin() + level + axis * up,
        normal,
    )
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
    let Meridian::Lines { sin, cos, .. } = meridian else {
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

/// **The distance of a conic's arc from a spheroid, from below, enclosed over
/// its angles `theta`**: the greater of two readings of each point, neither
/// less than zero.
/// - [`off_spheroid`] at the point's `h` and `ρ²`, each a sum of the terms
///   `cos θ`, `sin θ`, `cos 2θ` and `sin 2θ`: one place of the meridian
///   half-plane on a circle about the axis, which so reads its distance
///   however long it is.
/// - `|σ − 1|·m`, `σ` the point's scale about the centre and `m` the lesser
///   radius: a spheroid scaled by `σ` stands that far off it or farther. `σ²`
///   is one such sum too, and near constant on a section of a spheroid that
///   is nearly a scaling of this one, which so reads clear however long it is.
fn off_spheroid_along(
    (frame, radii): (crate::Frame<Interval>, crate::SpheroidRadii<Interval>),
    conic: &dyn crate::Conic<Interval>,
    theta: Interval,
) -> Interval {
    let (zero, one, two) = (Interval::zero(), Interval::one(), Interval::from_f64(2.0));
    let axis = frame.axis_unit().get();
    let (u, v) = conic.semi_diameters();
    let c = conic.point_at(zero) - u - frame.origin();
    let (cos, sin) = (theta.cos(), theta.sin());
    let twice = two * theta;
    let (cos_two, sin_two) = (twice.cos(), twice.sin());
    // `|c + u·cos θ + v·sin θ|²` of the three vectors as they are given.
    let square = |[c, u, v]: [Vec3<Interval>; 3]| {
        let (uu, vv) = (u.norm_squared(), v.norm_squared());
        c.norm_squared()
            + (uu + vv) / two
            + (uu - vv) / two * cos_two
            + u.dot(v) * sin_two
            + two * (c.dot(u) * cos + c.dot(v) * sin)
    };
    let parts = [c, u, v];
    let h = c.dot(axis) + u.dot(axis) * cos + v.dot(axis) * sin;
    let rho_sq = square(parts.map(|w| w - axis * w.dot(axis))).max(zero);
    let (a, polar) = (radii.equatorial_radius(), radii.polar_radius());
    let scale = square(parts.map(|w| {
        let up = w.dot(axis);
        (w - axis * up) / a + axis * (up / polar)
    }))
    .max(zero)
    .sqrt();
    let scaled = (scale - one).abs() * radii.least();
    off_spheroid(radii, rho_sq, h).max(scaled)
}

/// **An arc's signed distances to a carrier, enclosed over its span**,
/// read along the circle: a plane's or a sphere's one, and off any other
/// surface of revolution its [`Meridian`]'s, a cone's two in
/// [`cone_lines`]' order. A spindle sheet's is to its whole circle, no
/// farther than the sheet: a distance to the sheet from below, and none
/// from above. Off a spheroid it is a bound from below
/// ([`off_spheroid_along`]), of an ellipse too. `None` for any other carrier
/// or curve.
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
    if let Surface::Spheroid { frame, radii } = surface {
        let theta = Interval::from_bounds(t0, t1);
        return Some(vec![off_spheroid_along(
            (*frame, *radii),
            carrier.conic()?,
            theta,
        )]);
    }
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
    match surface {
        Surface::Plane { .. } => Some(vec![h]),
        Surface::Sphere { radius, .. } => Some(vec![square().max(zero).sqrt() - radius.get()]),
        _ => {
            let meridian = Meridian::of(surface)?;
            let rho = (square() - h.powi(2)).max(zero).sqrt();
            let (one, other) = meridian.signed(rho, h);
            Some(core::iter::once(one).chain(other).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{arc_forms, least_magnitude, low_end};
    use geom_core::{Interval, Point3, Real as _, Size, Tol, Vec3};

    /// **A least magnitude is finite**, on either side of zero, where the
    /// quantity overflows and where it is no number.
    #[test]
    fn a_least_magnitude_is_finite() {
        let big = Interval::from_f64(f64::MAX);
        for x in [big * big, -(big * big), Interval::from_f64(f64::INFINITY)] {
            assert!(least_magnitude(x).is_finite(), "{x:?}");
        }
    }

    /// **Each of an arc's two readings off a spheroid is needed where the
    /// other is lost**, and the greater holds at least half the arc's own
    /// distance on both: over a parallel's whole turn just outside a flat
    /// spheroid's equator the scale's reading is a tenth of the distance,
    /// and over a quarter turn of a meridian of a spheroid a little larger
    /// the place's reading, whose height and radius are apart, is nothing.
    ///
    /// Mutants: either reading alone.
    #[test]
    fn an_arc_beside_a_spheroid_is_read_off_it_over_its_whole_span() {
        use crate::{Circle, Curve3, Ellipse, Frame, SpheroidRadii, Surface};
        let size = |r: f64| Size::fixture(Interval::from_f64(r));
        let (o, x) = (Point3::origin(), Vec3::unit_x());
        let upright = Frame::new(o, Vec3::unit_z(), x);
        let (a, c) = (10.0, 1.0);
        let flat = Surface::Spheroid {
            frame: upright,
            radii: SpheroidRadii::fixture_at(a, c, Tol::witness()),
        };
        let equator = Circle::new(upright, size(a + 1e-3));
        let meridian = Ellipse::new(
            Frame::new(o, -Vec3::<Interval>::unit_y(), x),
            size(a * 1.001),
            size(c * 1.001),
        );
        for (what, arc, span) in [
            ("equator", Curve3::Circle(equator), core::f64::consts::TAU),
            (
                "meridian",
                Curve3::Ellipse(meridian),
                core::f64::consts::FRAC_PI_2,
            ),
        ] {
            let read = arc_forms(&flat, &arc, (0.0, span)).unwrap_or_default();
            assert_eq!(read.len(), 1, "{what}");
            let least = low_end(read[0]);
            assert!(least > 0.5e-3 && least < 1.001e-3, "{what}: {read:?}");
        }
    }
}
