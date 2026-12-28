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
///
/// **Read from the apex.** `h` and the across vector `w − a·h` are each
/// first order in `|p − o|`'s rounding, so a cone whose apex stands far
/// off (half-angle `1e-7`, apex `1e7` away) reads within a few `1e-9` at
/// a point (measured 2026-12-22 at the vertices of
/// `sweep a_thin_frustum_wedge_revolves`, every one cleared at once); no
/// squared term cancels here, as one did in [`arc_forms`]' apex
/// form.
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
///
/// **A cone's two are also read from the axis point level with the circle's
/// centre** ([`rebased`]), and each is what the two readings share
/// ([`meet`]). Only a cone's: a torus's frame origin is its centre, which a
/// circle near it stands within its radii of, so its `ρ²` cancels nothing
/// large.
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
    let (arc, mo) = Arc::about(&frame, circle, (t0, t1));
    match surface {
        Surface::Plane { .. } => Some(vec![arc.height(mo)]),
        Surface::Sphere { radius, .. } => {
            let zero = Interval::from_f64(0.0);
            Some(vec![arc.square(mo).max(zero).sqrt() - radius.get()])
        }
        _ => {
            let meridian = Meridian::of(surface)?;
            let signed = |(rho, h)| meridian.signed(rho, h);
            let (one, other) = signed(arc.read(mo));
            Some(match other {
                Some(other) => {
                    let level = signed(rebased(&arc, mo));
                    vec![meet(one, level.0), meet(other, level.1?)]
                }
                None => vec![one],
            })
        }
    }
}

/// What two readings of one distance share; the one that certifies where the
/// other does not.
fn meet(a: Interval, b: Interval) -> Interval {
    if a.is_certified() && b.is_certified() {
        geom_core::Real::meet_readings(a, || b)
    } else if b.is_certified() {
        b
    } else {
        a
    }
}

/// **A circle's arc about an axis** ([`arc_forms`]): its `r·u`,
/// `r·v`, the axis `a`, and its angle's cosine and sine over the span.
struct Arc {
    ru: Vec3<Interval>,
    rv: Vec3<Interval>,
    a: Vec3<Interval>,
    cos: Interval,
    sin: Interval,
}

impl Arc {
    /// The arc of `circle` over `(t0, t1)` about `frame`'s axis, and its
    /// centre less the frame's origin.
    fn about(
        frame: &crate::Frame<Interval>,
        circle: &crate::Circle<Interval>,
        (t0, t1): (f64, f64),
    ) -> (Self, Vec3<Interval>) {
        use crate::Conic as _;
        let zero = Interval::from_f64(0.0);
        let (p0, d1, d2) = (
            circle.point_at(zero),
            circle.derivative_at(zero),
            circle.second_derivative_at(zero),
        );
        let theta = Interval::from_bounds(t0, t1);
        let arc = Self {
            ru: Vec3::new(zero - d2.x, zero - d2.y, zero - d2.z),
            rv: d1,
            a: frame.axis_unit().get(),
            cos: theta.cos(),
            sin: theta.sin(),
        };
        (arc, p0 + d2 - frame.origin())
    }

    /// `(ρ, h)` of the arc about the axis through a point `q` of it, given
    /// the vector `base` from `q` to the circle's centre: `h` the arc's
    /// height along `a` above `q`, `ρ` its distance from the axis,
    /// `√(|c − q|² − h²)`, each `A + B cos θ + C sin θ` in the angle.
    fn read(&self, base: Vec3<Interval>) -> (Interval, Interval) {
        let zero = Interval::from_f64(0.0);
        let h = self.height(base);
        ((self.square(base) - h.powi(2)).max(zero).sqrt(), h)
    }

    /// The arc's height along `a` above `q` ([`Self::read`]).
    fn height(&self, base: Vec3<Interval>) -> Interval {
        self.a.dot(base) + self.a.dot(self.ru) * self.cos + self.a.dot(self.rv) * self.sin
    }

    /// The arc's squared distance from `q` ([`Self::read`]).
    fn square(&self, base: Vec3<Interval>) -> Interval {
        base.dot(base)
            + self.ru.dot(self.ru)
            + Interval::from_f64(2.0)
                * (base.dot(self.ru) * self.cos + base.dot(self.rv) * self.sin)
    }
}

/// **The arc's `(ρ, h)` about the apex `o`, read from the axis point
/// level with the circle's centre `m`** (`mo = m − o`): with
/// `k = a·mo`, the point `o + k·a`, and `(ρ, h') = read(mo − k·a)`, the
/// pair is `(ρ, h' + k)`.
///
/// **The same values.** Take any member of the enclosures (the frame's
/// origin `o*` and unit axis `a*`, the circle's centre and axes) for which
/// the apex form reads the carrier's own `(ρ, h)`; a member of `a` that is
/// not a unit vector is no axis of the carrier, for either form. Put
/// `k* = a*·mo*`. The point `o* + k*·a*` lies on the axis line, and `ρ`,
/// a distance from that line, is the same measured from it as from `o*`;
/// the height above `o*` is the height above it plus `k*`. So the real
/// `(ρ, h' + k*)` read from `mo* − k*·a*` is the apex form's real `(ρ, h)`.
/// Each term (`k`, `mo − k·a`, `h' + k`) is read in interval arithmetic
/// over the same enclosures of `mo` and `a` the apex form reads, and each
/// encloses its real at every member, so the result does.
///
/// **Why it is narrower far from the apex.** The apex form reads
/// `ρ² = |c − o|² − h²` as two terms of size `|m − o|²` cancelling, so its
/// width goes as that square's rounding: a cone of half-angle `1e-7`
/// standing a unit off its axis has its apex `1e7` off, and there that is
/// about `ulp(1e14) ≈ 0.016` in `ρ²`. Here `|mo − k·a|` is the circle's
/// offset off the axis, so `ρ²` carries the rounding of `mo − k·a` (about
/// `ulp(|m − o|)` per component, first order) times the circle's size.
/// `k`'s own width enters twice: in `h' + k`, which reaches the distance
/// times `sin α`, and in the base `mo − k·a`, which reaches `ρ²` through
/// `base·(r·u)` and `base·(r·v)`, times `|a·(r·u)|` and `|a·(r·v)|`: zero
/// for a circle about the axis.
fn rebased(arc: &Arc, mo: Vec3<Interval>) -> (Interval, Interval) {
    let k = arc.a.dot(mo);
    let (rho, h) = arc.read(mo - arc.a * k);
    (rho, h + k)
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod rows {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real as _, Size, Vec3};

    use super::{Arc, Meridian, arc_forms, least_magnitude, rebased};
    use crate::{ConeSlope, Curve3, Frame, Surface};

    fn iv(x: f64) -> Interval {
        Interval::from_f64(x)
    }

    /// `x` widened by `w` either side.
    fn wide(x: f64, w: f64) -> Interval {
        Interval::from_bounds(x - w, x + w)
    }

    fn p(x: f64, y: f64, z: f64) -> Point3<Interval> {
        Point3::new(iv(x), iv(y), iv(z))
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<Interval> {
        Vec3::new(iv(x), iv(y), iv(z))
    }

    /// **A cone about `+y` through the unit circle at `y = 0`**, of
    /// half-angle `alpha`, its apex `1/tan α` below, each datum widened on
    /// purpose: the apex's height by `w.0`, the axis's `x` by `w.1`, the
    /// half-angle by `w.2`.
    #[derive(Clone, Copy)]
    struct Cone {
        alpha: f64,
        w: (f64, f64, f64),
    }

    impl Cone {
        fn apex(self) -> f64 {
            -1.0 / self.alpha.tan()
        }

        fn surface(self) -> Surface<Interval> {
            Surface::Cone(crate::Cone::at_apex(
                Frame::new(
                    Point3::new(iv(0.0), wide(self.apex(), self.w.0), iv(0.0)),
                    Vec3::new(wide(0.0, self.w.1), iv(1.0), iv(0.0)),
                    v(1.0, 0.0, 0.0),
                ),
                ConeSlope::fixture_half_angle(wide(self.alpha, self.w.2)),
            ))
        }

        /// The members at the corners of the widened data: apex height,
        /// unit axis, half-angle.
        fn members(self) -> Vec<([f64; 3], [f64; 3], f64)> {
            let mut out = Vec::new();
            for so in [-1.0, 1.0] {
                for sa in [-1.0, 1.0] {
                    for sh in [-1.0, 1.0] {
                        let ax = sa * self.w.1;
                        let n = (ax * ax + 1.0).sqrt();
                        out.push((
                            [0.0, self.apex() + so * self.w.0, 0.0],
                            [ax / n, 1.0 / n, 0.0],
                            self.alpha + sh * self.w.2,
                        ));
                    }
                }
            }
            out
        }
    }

    /// The circle of `radius` about `axis` through `centre`, its first
    /// axis across `axis`.
    fn circle(centre: Point3<Interval>, axis: Vec3<Interval>, radius: f64) -> Curve3<Interval> {
        Curve3::circle(centre, axis, Size::fixture(iv(radius)), v(0.0, 0.0, 1.0))
    }

    /// The cone's two line forms at `(ρ, h)`, [`Meridian::signed`]'s.
    fn both_lines(slope: &ConeSlope<Interval>, (rho, h): (Interval, Interval)) -> [Interval; 2] {
        let (sin, cos) = slope.sin_cos();
        let radius = iv(0.0);
        let (p, q) = Meridian::Lines { radius, sin, cos }.signed(rho, h);
        [p, q.expect("a cone's second line")]
    }

    const SPAN: (f64, f64) = (0.0, 0.3);

    /// The floor [`arc_forms`] gives over [`SPAN`], and the
    /// apex form's and the re-based form's each alone.
    fn floors(surface: &Surface<Interval>, curve: &Curve3<Interval>) -> [f64; 3] {
        let (Surface::Cone(held), Curve3::Circle(c)) = (surface, curve) else {
            panic!("a cone and a circle");
        };
        let (arc, mo) = Arc::about(&held.held_frame(), c, SPAN);
        let slope = &held.slope();
        let forms = arc_forms(surface, curve, SPAN).expect("a cone and a circle");
        [
            forms.try_into().expect("a cone's two forms"),
            both_lines(slope, arc.read(mo)),
            both_lines(slope, rebased(&arc, mo)),
        ]
        .map(|[p, q]: [Interval; 2]| least_magnitude(p).min(least_magnitude(q)))
    }

    /// **The least of the cone's two line forms over the arc, sampled**
    /// (the forms [`Meridian::signed`] and [`super::cone_lines`] read), at the
    /// member `(o, a, α)`: what the floor bounds from below, read in `f64`
    /// at 201 points of the span off the circle's enclosures' midpoints.
    fn least_at(curve: &Curve3<Interval>, (o, a, alpha): ([f64; 3], [f64; 3], f64)) -> f64 {
        let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
        (0..=200)
            .map(|k| {
                let t = SPAN.0 + (SPAN.1 - SPAN.0) * f64::from(k) / 200.0;
                let c = curve.eval(iv(t));
                let w = [mid(c.x) - o[0], mid(c.y) - o[1], mid(c.z) - o[2]];
                let h = w[0] * a[0] + w[1] * a[1] + w[2] * a[2];
                let across = [w[0] - a[0] * h, w[1] - a[1] * h, w[2] - a[2] * h];
                let rho = (across[0].powi(2) + across[1].powi(2) + across[2].powi(2)).sqrt();
                (rho * alpha.cos() - h * alpha.sin())
                    .abs()
                    .min((rho * alpha.cos() + h * alpha.sin()).abs())
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// `floor` is no more than the sampled least at every member of
    /// `cone`'s widened data.
    fn bounds_every_member(floor: f64, cone: Cone, curve: &Curve3<Interval>) {
        for member in cone.members() {
            let least = least_at(curve, member);
            assert!(
                floor <= least * (1.0 + 1e-9) + 1e-15,
                "a floor of what it bounds at {member:?}: {floor:e} against {least:e}"
            );
        }
    }

    /// **A circle about a thin cone's own axis reads its distance off it,
    /// however far the apex.** The cone of half-angle `1e-7` through the
    /// unit circle at `y = 0` has its apex `1e7` below; the unit circle at
    /// `y = 1` lies `tan α · cos α ≈ 1e-7` inside it. Read from the apex,
    /// `ρ² = |c − o|² − h²` is two terms near `1e14` cancelling, and the
    /// floor reads nothing; read from the axis point level with the
    /// circle it reads the distance to within a few percent, at the
    /// cone's data as stated and widened by a few ulps each (its apex's
    /// height `4e-9`, its axis `4e-16`, its half-angle `1e-22`), where it
    /// is checked at each corner member. Red if the arc is read from the
    /// apex alone.
    #[test]
    fn a_coaxial_circle_reads_its_distance_off_a_thin_cone_far_from_its_apex() {
        let curve = circle(p(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), 1.0);
        for w in [(0.0, 0.0, 0.0), (4e-9, 4e-16, 1e-22)] {
            let cone = Cone { alpha: 1e-7, w };
            let [floor, apex, _] = floors(&cone.surface(), &curve);
            let gap = cone.alpha.tan() * cone.alpha.cos();
            assert!(
                apex < 1e-8,
                "read from the apex the floor is lost: {apex:e}"
            );
            assert!(floor > 0.9 * gap, "the distance: {floor:e} of {gap:e}");
            bounds_every_member(floor, cone, &curve);
        }
    }

    /// **Off the axis, tilted, past the apex or level with it, the floor
    /// bounds the distance at every member of its data, and near the apex
    /// the re-based form is no wider than the apex form.** On a short cone
    /// (half-angle `0.5`, its apex about `1.83` below the unit circle) and
    /// on the thin one, circles off the axis, tilted to it, below the apex
    /// on the other nappe (`k < 0`) and level with it (`k ≈ 0`), each cone
    /// read as stated and with its data widened by `1e-12`.
    #[test]
    fn off_the_axis_past_and_at_the_apex_the_floor_bounds_every_member() {
        let short = |w| Cone { alpha: 0.5, w };
        let thin = |w| Cone { alpha: 1e-7, w };
        let apex = short((0.0, 0.0, 0.0)).apex();
        let cases = [
            (
                true,
                short as fn(_) -> Cone,
                circle(p(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), 0.3),
            ),
            (
                true,
                short,
                circle(p(0.2, 0.5, -0.1), v(0.0, 1.0, 0.0), 0.4),
            ),
            (true, short, circle(p(0.1, 0.4, 0.0), v(0.3, 0.9, 0.1), 0.5)),
            (
                true,
                short,
                circle(p(0.0, apex - 1.2, 0.0), v(0.0, 1.0, 0.0), 0.3),
            ),
            (
                true,
                short,
                circle(p(0.0, apex, 0.0), v(0.0, 1.0, 0.0), 0.4),
            ),
            (false, thin, circle(p(0.3, 1.0, 0.0), v(0.0, 1.0, 0.0), 0.5)),
            (false, thin, circle(p(0.0, 1.0, 0.0), v(0.2, 1.0, 0.0), 0.5)),
        ];
        for (near, cone_of, curve) in &cases {
            for w in [(0.0, 0.0, 0.0), (1e-12, 1e-12, 1e-12)] {
                let cone = cone_of(w);
                let [floor, apex, re] = floors(&cone.surface(), curve);
                bounds_every_member(floor, cone, curve);
                if *near {
                    assert!(
                        re >= apex - 1e-12,
                        "near the apex the re-based form is no wider: {re:e} {apex:e}"
                    );
                }
            }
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
