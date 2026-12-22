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
//! cone's two lines, and an arc read jointly in `(ρ, h)` off a cone or a
//! ring torus. Each bounds the distance to the WHOLE carrier from below,
//! so a distance to any face on it from below.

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

/// **An arc's distance off a cone or a ring torus, from below**, read
/// jointly in `(ρ, h)` along the circle: zero for any other carrier or
/// piece ([`circle_off_round`]).
#[must_use]
pub fn arc_off_cone_or_torus(
    surface: &Surface<Interval>,
    carrier: &crate::Curve3<Interval>,
    span: (f64, f64),
) -> f64 {
    match carrier {
        crate::Curve3::Circle(circle) => circle_off_round(surface, circle, span),
        _ => 0.0,
    }
}

/// **An arc of a circle's distance off a cone or a ring torus, from
/// below, read along the circle**: with `o` and `a` the
/// surface's frame origin and axis, the arc's height `h = a·(c − o)` and
/// its squared offset `|c − o|²` are each `A + B cos θ + C sin θ` exactly
/// in the circle's angle, read over the span with the coefficients dotted
/// first; `ρ² = |c − o|² − h²`, and the distance is the carrier's own in
/// `(ρ, h)` (the lesser of `|ρ cos α ∓ h sin α|`, or
/// `|√((ρ − R)² + h²) − r|`): main's arc range about a torus's core reads
/// it through the axis line and the support apart, which a posed arc
/// over the tube does not clear. A circle about the
/// surface's own axis reads its distance however long the arc is, in any
/// pose, where a box of it reads none. The coefficients are read off the
/// circle at `θ = 0`: its centre is the point there plus its second
/// derivative, `r·u` the second derivative negated, `r·v` the first
/// derivative. Zero for any other carrier.
///
/// **A cone is also read from the axis point level with the circle's
/// centre** ([`rebased`]), and the greater of the two floors kept: each is
/// a distance from below, so the greater is one.
fn circle_off_round(
    surface: &Surface<Interval>,
    circle: &crate::Circle<Interval>,
    (t0, t1): (f64, f64),
) -> f64 {
    let frame = match surface {
        Surface::Cone { frame, .. } | Surface::Torus { frame, .. } => frame,
        _ => return 0.0,
    };
    let (arc, mo) = Arc::about(frame, circle, (t0, t1));
    let (rho, h) = arc.read(mo);
    let d = match surface {
        Surface::Cone { half_angle, .. } => {
            return off_cone(half_angle, (rho, h)).max(off_cone(half_angle, rebased(&arc, mo)));
        }
        Surface::Torus { ring, .. } => {
            ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt() - ring.minor_radius()
        }
        _ => return 0.0,
    };
    least_magnitude(d)
}

/// **A circle's arc about an axis** ([`circle_off_round`]): its `r·u`,
/// `r·v`, the axis `a`, and its angle's cosine and sine over the span.
struct Arc {
    ru: Vec3<Interval>,
    rv: Vec3<Interval>,
    a: Vec3<Interval>,
    cos: Interval,
    sin: Interval,
}

/// The cone's distance at `(ρ, h)` from below, the lesser of
/// `|ρ cos α ∓ h sin α|`.
fn off_cone(half_angle: &crate::HalfAngle<Interval>, (rho, h): (Interval, Interval)) -> f64 {
    let (s, c) = half_angle.sin_cos();
    least_magnitude(rho * c - h * s).min(least_magnitude(rho * c + h * s))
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

    /// `(ρ, h)` of the arc about the axis through a point `base` short of
    /// the circle's centre (`base` the centre less that point): `h` the
    /// arc's height along `a` above it, `ρ` its distance from the axis,
    /// `√(|c − p|² − h²)`, each `A + B cos θ + C sin θ` in the angle.
    fn read(&self, base: Vec3<Interval>) -> (Interval, Interval) {
        let zero = Interval::from_f64(0.0);
        let h = self.a.dot(base) + self.a.dot(self.ru) * self.cos + self.a.dot(self.rv) * self.sin;
        let w2 = base.dot(base)
            + self.ru.dot(self.ru)
            + Interval::from_f64(2.0)
                * (base.dot(self.ru) * self.cos + base.dot(self.rv) * self.sin);
        ((w2 - h.powi(2)).max(zero).sqrt(), h)
    }
}

/// **The arc's `(ρ, h)` about the apex `o`, read from the axis point
/// level with the circle's centre `m`** (`mo = m − o`): with
/// `k = a·mo`, the point `o + k·a`, and `(ρ, h') = read(mo − k·a)`, the
/// pair is `(ρ, h' + k)`.
///
/// **The same values.** For each member of the enclosures (the frame's
/// origin and axis, the circle's centre and axes), at the member where the
/// apex form is the carrier's own, the axis a unit vector `a*`: `ρ` is the
/// distance from the axis line, which no point of that line changes, so
/// it is the same from `o* + k*·a*` as from `o*`; and the height above
/// `o*` is the height above `o* + k*·a*` plus `k* = a*·mo*`. Every term
/// (`k`, `mo − k·a`, `h' + k`) is read in interval arithmetic over the
/// same enclosures of `mo` and `a` the apex form reads, so the enclosures
/// hold those values at that member. A member of `a` that is not a unit
/// vector is no axis of the carrier, for either form.
///
/// **Why it is narrower far from the apex.** The apex form reads
/// `ρ² = |c − o|² − h²` as two terms of size `|m − o|²` cancelling, so its
/// width goes as that square's rounding: a cone of half-angle `1e-7`
/// standing a unit off its axis has its apex `1e7` off, and there that is
/// about `ulp(1e14) ≈ 0.016` in `ρ²`. Here `|mo − k·a|` is the circle's
/// offset off the axis, so `ρ²` carries the rounding of `mo − k·a` (about
/// `ulp(|m − o|)` per component, first order) times the circle's size,
/// and `k`'s own width enters the distance only times `sin α`.
fn rebased(arc: &Arc, mo: Vec3<Interval>) -> (Interval, Interval) {
    let k = arc.a.dot(mo);
    let (rho, h) = arc.read(mo - arc.a * k);
    (rho, h + k)
}

#[cfg(test)]
#[allow(clippy::panic)]
mod rows {
    use geom_core::{Bounds as _, Interval, Point3, Real as _, Size, Vec3};

    use super::{Arc, arc_off_cone_or_torus, off_cone, rebased};
    use crate::{Curve3, Frame, HalfAngle, Surface};

    fn iv(x: f64) -> Interval {
        Interval::from_f64(x)
    }

    fn p(x: f64, y: f64, z: f64) -> Point3<Interval> {
        Point3::new(iv(x), iv(y), iv(z))
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<Interval> {
        Vec3::new(iv(x), iv(y), iv(z))
    }

    /// The cone of half-angle `alpha` about `+y` through the unit circle
    /// at `y = 0`: its apex `1/tan α` below.
    fn cone(alpha: f64) -> Surface<Interval> {
        Surface::Cone {
            frame: Frame::new(
                p(0.0, -1.0 / alpha.tan(), 0.0),
                v(0.0, 1.0, 0.0),
                v(1.0, 0.0, 0.0),
            ),
            half_angle: HalfAngle::fixture(iv(alpha)),
        }
    }

    /// The circle of `radius` about `axis` through `centre`, its first
    /// axis across `axis`.
    fn circle(centre: Point3<Interval>, axis: Vec3<Interval>, radius: f64) -> Curve3<Interval> {
        Curve3::circle(centre, axis, Size::fixture(iv(radius)), v(0.0, 0.0, 1.0))
    }

    /// The floor [`arc_off_cone_or_torus`] reads over `span`, and the apex
    /// form's and the re-based form's each alone.
    fn floors(surface: &Surface<Interval>, curve: &Curve3<Interval>, span: (f64, f64)) -> [f64; 3] {
        let (Surface::Cone { frame, half_angle }, Curve3::Circle(c)) = (surface, curve) else {
            panic!("a cone and a circle");
        };
        let (arc, mo) = Arc::about(frame, c, span);
        [
            arc_off_cone_or_torus(surface, curve, span),
            off_cone(half_angle, arc.read(mo)),
            off_cone(half_angle, rebased(&arc, mo)),
        ]
    }

    /// **A circle about a thin cone's own axis reads its distance off it,
    /// however far the apex.** The cone of half-angle `1e-7` through the
    /// unit circle at `y = 0` has its apex `1e7` below; the unit circle at
    /// `y = 1` lies `tan α · cos α ≈ 1e-7` inside it. Read from the apex,
    /// `ρ² = |c − o|² − h²` is two terms near `1e14` cancelling, and the
    /// floor reads nothing; read from the axis point level with the
    /// circle it reads the distance to within a few percent. Red if the
    /// arc is read from the apex alone.
    #[test]
    fn a_coaxial_circle_reads_its_distance_off_a_thin_cone_far_from_its_apex() {
        let alpha = 1e-7;
        let curve = circle(p(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), 1.0);
        let [floor, apex, re] = floors(&cone(alpha), &curve, (0.0, 0.3));
        let gap = alpha.tan() * alpha.cos();
        assert!(
            apex < 1e-8,
            "read from the apex the floor is lost: {apex:e}"
        );
        assert!(
            floor > 0.9 * gap && floor <= gap * (1.0 + 1e-6),
            "the distance: {floor:e} of {gap:e}"
        );
        assert_eq!(floor, apex.max(re), "the greater of the two");
    }

    /// **Off the axis, tilted, or near the apex, the floor is never below
    /// the apex form's.** On a short cone (half-angle `0.5`, its apex
    /// about `1.8` below the unit circle) and on the thin one, circles off
    /// the axis and tilted to it: the floor kept is at least the apex
    /// form's. On the short cone the re-based form alone reads as the apex
    /// form does, to rounding.
    #[test]
    fn off_the_axis_and_near_the_apex_the_floor_is_never_below_the_apex_forms() {
        let short = cone(0.5);
        let thin = cone(1e-7);
        let cases = [
            (
                true,
                &short,
                circle(p(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), 0.3),
            ),
            (
                true,
                &short,
                circle(p(0.2, 0.5, -0.1), v(0.0, 1.0, 0.0), 0.4),
            ),
            (
                true,
                &short,
                circle(p(0.1, 0.4, 0.0), v(0.3, 0.9, 0.1), 0.5),
            ),
            (
                false,
                &thin,
                circle(p(0.3, 1.0, 0.0), v(0.0, 1.0, 0.0), 0.5),
            ),
            (
                false,
                &thin,
                circle(p(0.0, 1.0, 0.0), v(0.2, 1.0, 0.0), 0.5),
            ),
        ];
        for (near, surface, curve) in &cases {
            let [floor, apex, re] = floors(surface, curve, (0.0, 0.3));
            assert!(
                floor >= apex,
                "never below the apex form: {floor:e} {apex:e}"
            );
            assert_eq!(floor, apex.max(re));
            if *near {
                assert!(
                    re >= apex - 1e-12,
                    "near the apex the re-based form is no wider: {re:e} {apex:e}"
                );
            }
            let least = least_over(surface, curve, (0.0, 0.3));
            assert!(
                floor <= least * (1.0 + 1e-9) + 1e-15,
                "a floor of what it bounds: {floor:e} against {least:e} sampled"
            );
        }
    }

    /// **The least of the cone's two line forms over the arc, sampled**:
    /// what the floor bounds from below, read in `f64` at 2001 points of
    /// the span off the enclosures' midpoints.
    fn least_over(
        surface: &Surface<Interval>,
        curve: &Curve3<Interval>,
        (t0, t1): (f64, f64),
    ) -> f64 {
        let Surface::Cone { frame, half_angle } = surface else {
            panic!("a cone");
        };
        let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let (o, a) = (
            [mid(o.x), mid(o.y), mid(o.z)],
            [mid(a.x), mid(a.y), mid(a.z)],
        );
        let alpha = mid(half_angle.get());
        (0..=2000)
            .map(|k| {
                let t = t0 + (t1 - t0) * f64::from(k) / 2000.0;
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
}
