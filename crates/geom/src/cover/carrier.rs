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
//! ([`Meridian`]), the cone's two lines with their gradients, and an arc's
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
    /// ([`Surface::level_over`]). `None` for a spheroid: a point's distance
    /// to an ellipse is a quartic's root, and no lane reads it.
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
            Surface::Cone { slope, .. } => {
                let (sin, cos) = slope.sin_cos();
                Some(Self::Lines { sin, cos })
            }
            Surface::Sphere { .. }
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
            Self::Lines { sin, cos } => (
                off_meridian_line((sin, cos), (rho, h)),
                Some(off_meridian_line((-sin, cos), (rho, h))),
            ),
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

/// **An arc's signed distances to a carrier, enclosed over its span**,
/// read along the circle: a plane's or a sphere's one, and off any other
/// surface of revolution its [`Meridian`]'s, a cone's two in
/// [`cone_lines`]' order. A spindle sheet's is to its whole circle, no
/// farther than the sheet: a distance to the sheet from below, and none
/// from above. `None` for any other carrier or curve.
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
            Surface::Cone {
                frame: Frame::new(
                    Point3::new(iv(0.0), wide(self.apex(), self.w.0), iv(0.0)),
                    Vec3::new(wide(0.0, self.w.1), iv(1.0), iv(0.0)),
                    v(1.0, 0.0, 0.0),
                ),
                slope: ConeSlope::fixture_half_angle(wide(self.alpha, self.w.2)),
            }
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
        let (p, q) = Meridian::Lines { sin, cos }.signed(rho, h);
        [p, q.expect("a cone's second line")]
    }

    const SPAN: (f64, f64) = (0.0, 0.3);

    /// The floor [`arc_forms`] gives over [`SPAN`], and the
    /// apex form's and the re-based form's each alone.
    fn floors(surface: &Surface<Interval>, curve: &Curve3<Interval>) -> [f64; 3] {
        let (Surface::Cone { frame, slope }, Curve3::Circle(c)) = (surface, curve) else {
            panic!("a cone and a circle");
        };
        let (arc, mo) = Arc::about(frame, c, SPAN);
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
